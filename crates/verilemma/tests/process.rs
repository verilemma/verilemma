#![cfg(all(unix, feature = "execution"))]
use std::{
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};
use verilemma::backend::{Executor, Invocation, ProcessStatus::*};
use verilemma::executor::LocalExecutor;

fn shell(script: &str) -> Invocation {
    Invocation {
        executable: "/bin/sh".into(),
        args: vec!["-c".into(), script.into()],
    }
}

#[test]
fn preserves_both_streams_and_exit_status_at_exact_limit() {
    let run = LocalExecutor::new(Duration::from_secs(2), 6)
        .execute(&shell("printf abc; printf xyz >&2; exit 7"));
    assert_eq!(run.status, Exited(7));
    assert_eq!(run.stdout, b"abc");
    assert_eq!(run.stderr, b"xyz");
}

#[test]
fn caps_combined_output_even_when_one_stream_floods() {
    for script in [
        "printf abc; printf def >&2",
        "while :; do printf flood >&2; done",
    ] {
        let run = LocalExecutor::new(Duration::from_secs(2), 5).execute(&shell(script));
        assert_eq!(run.status, ResourceLimit);
        assert_eq!(run.stdout.len() + run.stderr.len(), 5);
    }
}

#[test]
fn timeout_stops_descendant_after_leader_exits() {
    let marker = std::env::temp_dir().join(format!("verilemma-child-{}", std::process::id()));
    assert!(!marker.exists());
    let mut invocation = shell(r#"(sleep 1; printf escaped > "$1") & printf started; exit 0"#);
    invocation
        .args
        .extend(["sh".into(), marker.clone().into_os_string()]);
    let run = LocalExecutor::new(Duration::from_millis(300), 128).execute(&invocation);
    assert_eq!(run.stdout, b"started");
    assert_eq!(run.status, TimedOut);
    thread::sleep(Duration::from_secs(1));
    assert!(
        !marker.exists(),
        "descendant survived process group termination"
    );
}

#[test]
fn cancellation_interrupts_running_child_and_prevents_next_spawn() {
    let runner = LocalExecutor::new(Duration::from_secs(5), 128);
    let start = Instant::now();
    thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(200));
            runner.cancelled.store(true, Ordering::Relaxed);
        });
        let run = runner.execute(&shell("printf started; sleep 4"));
        assert_eq!(run.status, Cancelled);
        assert_eq!(run.stdout, b"started");
    });
    assert!(start.elapsed() < Duration::from_secs(3));
    assert_eq!(runner.execute(&shell("exit 0")).status, Cancelled);
}

#[test]
fn spawn_failure_and_zero_deadline_are_distinct() {
    let missing = Invocation {
        executable: "/missing/verilemma-test".into(),
        args: vec![],
    };
    let run = LocalExecutor::new(Duration::from_secs(1), 12).execute(&missing);
    assert_eq!(run.status, SpawnFailed);
    assert!(run.stderr.len() <= 12);
    assert_eq!(
        LocalExecutor::new(Duration::ZERO, 12)
            .execute(&missing)
            .status,
        TimedOut
    );
}
