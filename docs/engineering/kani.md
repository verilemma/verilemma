# Kani feasibility and sandbox checks

The Linux worker is an experimental test runner for the trusted arithmetic fixture. It is separate from the local CLI. It mounts only the source directory read-only and writes temporary files inside the container. The host collects output. The probe checks user identity, mount flags, an attempted input write, scratch writes, interfaces and route availability. See [Docker network isolation](https://docs.docker.com/engine/network/drivers/none/).

A unit test of Docker arguments is not evidence of isolation. Record a successful probe on the actual worker before relying on its restrictions. Docker Desktop and GitHub Actions are separate environments. Do not run untrusted code or supply credentials to this experiment.
