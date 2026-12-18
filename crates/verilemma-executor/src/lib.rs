//! Bounded execution for trusted local tools. This is not a sandbox.
#![cfg(unix)]

use nix::{
    fcntl::{FcntlArg, OFlag, fcntl},
    sys::signal::{Signal, killpg},
    unistd::Pid,
};
use std::{
    io::{ErrorKind, Read},
    os::{fd::AsFd, unix::process::CommandExt},
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
use verilemma_backend::{Execution, Executor, Invocation, ProcessStatus};

pub struct LocalExecutor {
    pub timeout: Duration,
    /// Shared byte budget for stdout and stderr.
    pub output_bytes: usize,
    pub cancelled: AtomicBool,
}

impl LocalExecutor {
    pub fn new(timeout: Duration, output_bytes: usize) -> Self {
        Self {
            timeout,
            output_bytes,
            cancelled: AtomicBool::new(false),
        }
    }

    fn interrupted(&self, start: Instant) -> Option<ProcessStatus> {
        if self.cancelled.load(Ordering::Relaxed) {
            Some(ProcessStatus::Cancelled)
        } else if start.elapsed() >= self.timeout {
            Some(ProcessStatus::TimedOut)
        } else {
            None
        }
    }

    fn monitor(
        &self,
        child: &mut Child,
        result: &mut Execution,
        start: Instant,
    ) -> Result<ProcessStatus, ProcessStatus> {
        let mut out = child.stdout.take();
        let mut err = child.stderr.take();
        nonblocking(out.as_ref().unwrap())?;
        nonblocking(err.as_ref().unwrap())?;
        let mut remaining = self.output_bytes;
        loop {
            if let Some(status) = self.interrupted(start) {
                return Err(status);
            }
            let read_out = pump(&mut out, &mut result.stdout, &mut remaining)?;
            let read_err = pump(&mut err, &mut result.stderr, &mut remaining)?;
            // Keep the leader unreaped until both pipes close. Descendants may
            // inherit them, and the group ID must remain valid for cancellation.
            if out.is_none()
                && err.is_none()
                && let Some(exit) = child.try_wait().map_err(|_| ProcessStatus::StreamError)?
            {
                return Ok(exit
                    .code()
                    .map_or(ProcessStatus::Terminated, ProcessStatus::Exited));
            }
            if !read_out && !read_err {
                thread::sleep(
                    Duration::from_millis(5).min(self.timeout.saturating_sub(start.elapsed())),
                );
            }
        }
    }
}

fn nonblocking(pipe: &impl AsFd) -> Result<(), ProcessStatus> {
    let flags = fcntl(pipe, FcntlArg::F_GETFL).map_err(|_| ProcessStatus::StreamError)?;
    fcntl(
        pipe,
        FcntlArg::F_SETFL(OFlag::from_bits_retain(flags) | OFlag::O_NONBLOCK),
    )
    .map_err(|_| ProcessStatus::StreamError)?;
    Ok(())
}

// Read at most one chunk per stream so continuous output cannot starve the deadline.
fn pump<R: Read>(
    pipe: &mut Option<R>,
    dest: &mut Vec<u8>,
    remaining: &mut usize,
) -> Result<bool, ProcessStatus> {
    let Some(reader) = pipe else { return Ok(false) };
    let mut buf = [0; 8192];
    match reader.read(&mut buf) {
        Ok(0) => {
            *pipe = None;
            Ok(false)
        }
        Ok(n) => {
            let keep = n.min(*remaining);
            dest.extend_from_slice(&buf[..keep]);
            *remaining -= keep;
            if n > keep {
                Err(ProcessStatus::ResourceLimit)
            } else {
                Ok(true)
            }
        }
        Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => Ok(false),
        Err(_) => Err(ProcessStatus::StreamError),
    }
}

impl Executor for LocalExecutor {
    fn execute(&self, invocation: &Invocation) -> Execution {
        let start = Instant::now();
        let mut result = Execution {
            status: ProcessStatus::SpawnFailed,
            stdout: vec![],
            stderr: vec![],
        };
        if let Some(status) = self.interrupted(start) {
            result.status = status;
            return result;
        }
        let mut child = match Command::new(&invocation.executable)
            .args(&invocation.args)
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(child) => child,
            Err(e) => {
                result.stderr = e.to_string().into_bytes();
                result.stderr.truncate(self.output_bytes);
                return result;
            }
        };
        result.status = match self.monitor(&mut child, &mut result, start) {
            Ok(status) => status,
            Err(reason) => {
                let group = Pid::from_raw(child.id() as i32);
                let killed = killpg(group, Signal::SIGKILL);
                // The whole group may have exited before we read the last buffered bytes.
                let cleanup_failed = !matches!(killed, Ok(()) | Err(nix::errno::Errno::ESRCH));
                if cleanup_failed {
                    let _ = child.kill();
                }
                // On macOS an exited, unreaped leader can produce EPERM.
                // After reaping, probe for existence without sending another signal.
                if child.wait().is_err()
                    || (cleanup_failed && killpg(group, None) != Err(nix::errno::Errno::ESRCH))
                {
                    ProcessStatus::CleanupFailed
                } else {
                    reason
                }
            }
        };
        result
    }
}
