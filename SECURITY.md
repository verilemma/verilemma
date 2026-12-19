# Security and platform status

Verilemma is a development preview. No version has a security maintenance commitment.

| Tested environment | Observed scope |
| --- | --- |
| Linux x86-64 with Docker | Workspace checks, sandbox probes, arithmetic and feature workspace examples |
| macOS arm64 | Source installation, native Kani examples and optional research fixtures |

Only use trusted source, toolchains and workers. Native verification executes build code without a sandbox. The experimental PR collector records untrusted diagnostics. It cannot approve a merge. See the [trust boundaries](docs/engineering/architecture.md) and [run records](docs/engineering/ci.md).

## Reporting

A private reporting channel has not yet been designated. Please keep vulnerability details, reproductions, credentials and affected private code out of public issues. To request a private contact, open an issue asking only for a security contact without disclosing the finding. Release readiness requires a confirmed private reporting route.
