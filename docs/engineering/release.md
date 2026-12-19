# Release readiness

The workspace is unpublished. Keep publish disabled until maintainers confirm project licensing, crate ownership, signing identities and release approval. Repository access alone cannot establish those decisions.

## Dependency inventory

Run `python3.11 scripts/release/inventory.py > target/sbom.json` after creating target. Use Python 3.11 or newer. The CycloneDX 1.5 JSON includes the workspace dependency graph with all features, development packages, registry checksums from Cargo.lock and declared license strings. It excludes external verifier installations, container packages and standalone workspaces. Regenerate per release and review the distribution separately.

On 2026-12-19 the inventory contained 62 registry packages with declared licenses and 12 workspace packages without one. No project LICENSE was present. The crates.io API returned HTTP 404 for both verilemma and cargo-verilemma. This observation reserves neither name. Confirm all crate owners and review dependency licensing before publication. No signing or publication occurred.

## Proposed ownership rules pending maintainer approval

| Change | Review responsibility | Required evidence |
| --- | --- | --- |
| Policy, contracts, assumptions, bounds and exclusions | Designated verification maintainer independent of the author | Semantic diff, affected properties and reruns including negative controls |
| Tool inventory, workers, isolation and CI workflows | Designated infrastructure maintainer independent of the author | Provenance, digest changes, clean smoke run and failure cases |
| Crate publishing and release signing | Named release owner and independent reviewer | Approved revision, supported targets, SBOM, signed checksums and verification record |

Record the approving identities, reviewed revision, scope, date and review links in the journal. Reopen review when a protected input changes. Neither a green job nor a generated suggestion establishes ownership. No reviewers have been assigned and these proposed rules are not enforced by repository settings.
