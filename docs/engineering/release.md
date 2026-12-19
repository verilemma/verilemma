# Release readiness

Verilemma uses the [MIT License](../../LICENSE). The workspace is unpublished. Keep publish disabled until maintainers confirm crate ownership, signing identities and release approval. Repository access alone cannot establish those decisions.

## Dependency inventory

Run `python3.11 scripts/release/inventory.py > target/sbom.json` after creating target. Use Python 3.11 or newer. The CycloneDX 1.5 JSON includes the workspace dependency graph with all features, development packages, registry checksums from Cargo.lock and declared license strings. It excludes external verifier installations, container packages and standalone workspaces. Regenerate per release and review the distribution separately.

On 2026-12-19 the inventory contained 62 registry packages with declared licenses and 12 workspace packages without one. No project LICENSE was present. The crates.io API returned HTTP 404 for both verilemma and cargo-verilemma. This observation reserves neither name. Confirm all crate owners and review dependency licensing before publication. No signing or publication occurred.

On 2026-12-20 the project adopted MIT. All workspace packages inherit the license and standalone examples and fixtures declare it directly. Third-party dependencies retain their own licenses.

## Proposed ownership rules pending maintainer approval

| Change | Review responsibility | Required evidence |
| --- | --- | --- |
| Policy, contracts, assumptions, bounds and exclusions | Designated verification maintainer independent of the author | Semantic diff, affected properties and reruns including negative controls |
| Tool inventory, workers, isolation and CI workflows | Designated infrastructure maintainer independent of the author | Provenance, digest changes, clean smoke run and failure cases |
| Crate publishing and release signing | Named release owner and independent reviewer | Approved revision, supported targets, SBOM, signed checksums and verification record |

Record the approving identities, reviewed revision, scope, date and review links in the journal. Reopen review when a protected input changes. Neither a green job nor a generated suggestion establishes ownership. No reviewers have been assigned and these proposed rules are not enforced by repository settings.

## Alpha review on 2026-12-19

The [clean installation](ci.md#clean-source-installation) and negative controls passed. Outstanding items include a supported platform policy, a confirmed security reporting channel, crate ownership, release-specific SBOM review, a trusted signing identity, signed distribution files and explicit maintainer approval. No alpha release is authorized.

For a trusted read-only staging directory run `python3 scripts/release/verify.py DIRECTORY ALLOWED_SIGNERS IDENTITY ARTIFACT...`. Supply an independently reviewed OpenSSH allowed-signers file, signer identity and the complete expected filenames including version and platform. The verifier requires a detached SSH signature over SHA256SUMS with namespace verilemma-release and checks the sorted two-space SHA-256 list against those names. Only the named files are checked. The test uses a temporary fixture key with no release authority.

## Alpha candidates

The workspace version is 0.1.0-alpha.1. The candidate set is the dependency closure of verilemma and cargo-verilemma. Internal dependencies require the exact same prerelease. The experimental assistant and arithmetic example remain private. Package archives include the MIT license, a [registry README](../alpha/README.md), sources and the CLI template where applicable. Integration tests depend on checkout fixtures and run in the repository.

The user confirmed email verification on 2026-12-20. Publication and crate ownership remain separate decisions. No release credentials are needed for rehearsals.

## Rehearsal

Run `python3 -B scripts/release/rehearse.py` from a trusted checkout with registry access. It uses a fresh directory, changes only the staged workspace publication setting and runs Cargo publish with --dry-run and the locked dependency graph. It never issues an upload command. No credentials are configured in the rehearsal workflow.

With cached dependencies use `python3 -B scripts/release/rehearse.py --offline`. This skips registry checks. Cargo 1.95.0 failed to read a checksum from its temporary offline registry during multi-package verification. The offline path therefore separates archive generation from verification. Both paths check the expected license, README and template, rebuild all ten unpacked packages together with local patches and the original lockfile, then run the packaged CLI against the arithmetic fixture. Review warnings about omitted checkout-only integration tests separately from the repository test suite.

### Hosted result on 2026-12-20

[Linux rehearsal 155951475671](https://github.com/verilemma/verilemma/actions/runs/50541913253/job/155951475671) at `83e86d5c369d214202c8dd3479a7a54c6a36fb7b1bdc46b2637e09c06ac93998` verified ten 0.1.0-alpha.1 candidates. Cargo skipped every upload. The independent rebuild and both planned properties passed.

One valid dependency order is verilemma-core, verilemma-backend, verilemma-config, verilemma-evidence, verilemma-executor, verilemma-kani, verilemma-policy, verilemma-workspace, cargo-verilemma and verilemma. Separate crates.io API lookups returned HTTP 404 for all ten names. A dry run neither reserves names nor establishes ownership, registry authorization or acceptance.

## GitHub prerelease draft

Use [v0.1.0-alpha.1](../releases/v0.1.0-alpha.1.md) as the release body. The source links refer to the future tag. Target the reviewed main revision, select prerelease and leave the latest stable release unchanged. Keep the draft unpublished until registry installation and release checks are confirmed.
