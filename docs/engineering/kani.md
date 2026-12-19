# Kani feasibility and sandbox checks

The Linux worker is an experimental test runner for the trusted arithmetic fixture. It is separate from the local CLI. It mounts only the source directory read-only and writes temporary files inside the container. The host collects output. The probe checks user identity, mount flags, an attempted input write, scratch writes, interfaces and route availability. See [Docker network isolation](https://docs.docker.com/engine/network/drivers/none/).

A unit test of Docker arguments is not evidence of isolation. Record a successful probe on the actual worker before relying on its restrictions. Docker Desktop and GitHub Actions are separate environments. Do not run untrusted code or supply credentials to this experiment.

The worker requests two CPUs, 4 GiB of memory without extra swap, 256 processes and a 1 GiB scratch filesystem. A cgroup v2 probe checks CPU, memory and PID limits. The host treats Docker's OOMKilled flag as resource failure, separately from a subprocess timeout. Exit 137 on its own does not establish an out-of-memory kill.
