# Security and platform status

Verilemma is a public alpha. No version has a security maintenance commitment.

| Tested environment | Observed scope |
| --- | --- |
| Linux x86-64 with Docker | Workspace checks, sandbox probes, arithmetic and feature workspace examples |
| macOS arm64 | Source installation, native Kani examples and optional research fixtures |

Only use trusted source, toolchains and workers. Native verification executes build code without a sandbox. The experimental PR collector records untrusted diagnostics. It cannot approve a merge. See the [trust boundaries](docs/engineering/architecture.md) and [run records](docs/engineering/ci.md).

## Reporting

Use [GitHub private vulnerability reporting](https://github.com/verilemma/verilemma/security/advisories/new) to contact the maintainers. Include the affected version, target, steps to reproduce and expected impact. Redact tokens, private keys, personal data and unrelated project code.

Keep vulnerability details out of public issues. If the private form is unavailable, open an issue requesting a private contact without describing the finding.
