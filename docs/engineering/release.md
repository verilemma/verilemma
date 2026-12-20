# Release readiness

Verilemma uses the [MIT License](../../LICENSE). Both alpha packages are on crates.io. Keep publication disabled in the development workspace.

## Registry verification

On 2026-12-20, the crates.io API listed `ogunkirikci` as publisher and sole owner of both 0.1.0-alpha.1 packages. Neither version was yanked. The downloaded archives matched the API checksums and the staged files from [main at 3ac9bdf](https://github.com/verilemma/verilemma/commit/3ac9bdf0a8fd5dff32f06ece9ac41050b84a9911d0338b7c18dc92b3188bd53b).

| Package | SHA-256 |
| --- | --- |
| [verilemma](https://crates.io/crates/verilemma/0.1.0-alpha.1) | `64bce11fd996a7d25a830fb6bd832d65d365d4dc71faba66025d1cb0749b4df4` |
| [cargo-verilemma](https://crates.io/crates/cargo-verilemma/0.1.0-alpha.1) | `ec31942d8395a978e8f84cc5abae53607f61ab665ffa431656fefaae3eabbd1a` |

An isolated Cargo home used the downloaded archives, cached registry index and dependencies. Offline installation and a standalone consumer resolved the registry versions without path overrides. Both planned ADD-01 and ADD-02. This check did not run a solver.

## Dependency inventory

Run `python3.11 scripts/release/inventory.py > target/sbom.json` after creating target. Use Python 3.11 or newer. The CycloneDX 1.5 JSON includes the workspace dependency graph with all features, development packages, registry checksums from Cargo.lock and declared license strings. It excludes external verifier installations, container packages and standalone workspaces. Regenerate per release and review the distribution separately.

On 2026-12-19 the inventory contained 62 registry packages with declared licenses and 12 workspace packages without one. No project LICENSE was present. The crates.io API returned HTTP 404 for both verilemma and cargo-verilemma. This observation reserves neither name. Confirm all crate owners and review dependency licensing before publication. No signing or publication occurred.

On 2026-12-20 the project adopted MIT. All workspace packages inherit the license and standalone examples and fixtures declare it directly. Third-party dependencies retain their own licenses.

### Alpha distribution review on 2026-12-20

The source archive at `3ac9bdf` contains four MIT workspace members and references 62 registry packages. Both published archives include the project MIT license. The library lockfile references 45 registry dependencies. The CLI lockfile references 62 plus the published library. All dependency digests matched the reviewed CycloneDX inventory or the library digest above. The archives contain no vendored dependency tree or compiled verifier.

Every registry license expression offers MIT, including the legacy slash expression in `version_check`. The `unicode-ident` expression also requires Unicode-3.0. Preserve its Unicode notice alongside applicable dependency notices if distributing compiled code or vendored sources. The current release distributes source only. Review binary distributions separately.

Reproduce the archive and lockfile review with Python 3.11 or newer. Supply the directory containing the alpha SBOM, the downloaded pair of crates and the Cargo cache directory containing the dependency archives.

```sh
python3.11 -B scripts/release/audit_alpha.py "$assets" "$packages" "$cache"
```

The audit pins this release's digests. It checks declared licenses and package integrity. It does not scan for vulnerabilities or cover external toolchains.

## Maintainer responsibilities

On 2026-12-20, Ogün Kırıkçı ([@ogunkirikci](https://github.com/ogunkirikci)) approved the single-maintainer model for the public alpha. He owns release decisions, verification policy and infrastructure review. Contributors propose changes against `dev`. Promote reviewed milestones to `main` through a pull request.

| Area | What the maintainer checks |
| --- | --- |
| Policy, contracts, assumptions, bounds and exclusions | Review the semantic diff, list affected properties and rerun the relevant checks including negative controls. |
| Tool inventory, workers, isolation and CI | Check provenance and digest changes, run the sandbox smoke tests and examine failure cases. |
| Publication and signing | Match the reviewed revision to the release, check platform scope, owners, licenses, SBOM and artifact signatures. |

Record scope, revision, evidence and the decision in the pull request or dated journal. Reopen review if protected inputs change. Identify self-review explicitly when the maintainer authors a change. Seek independent review for changes to trust boundaries when another reviewer is available. A contributor, automation or passing CI cannot grant release approval. Review this assignment before adding another publisher or signer.

These are project procedures. They do not change GitHub permissions or branch protections.

## Alpha review on 2026-12-19

The [clean installation](ci.md#clean-source-installation) and negative controls passed. Outstanding items include a supported platform policy, a confirmed security reporting channel, crate ownership, release-specific SBOM review, a trusted signing identity, signed distribution files and explicit maintainer approval. No alpha release is authorized.

For a trusted read-only staging directory run `python3 scripts/release/verify.py DIRECTORY ALLOWED_SIGNERS IDENTITY ARTIFACT...`. Supply an independently reviewed OpenSSH allowed-signers file, signer identity and the complete expected filenames including version and platform. The verifier requires a detached SSH signature over SHA256SUMS with namespace verilemma-release and checks the sorted two-space SHA-256 list against those names. Only the named files are checked. The test uses a temporary fixture key with no release authority.

## Alpha review on 2026-12-20

Ogün Kırıkçı approved the GitHub prerelease for the two crates at [3ac9bdf](https://github.com/verilemma/verilemma/commit/3ac9bdf0a8fd5dff32f06ece9ac41050b84a9911d0338b7c18dc92b3188bd53b). [Workspace checks](https://github.com/verilemma/verilemma/actions/runs/50544701867), [Kani sandbox smoke](https://github.com/verilemma/verilemma/actions/runs/50544701957) and [packaging rehearsal](https://github.com/verilemma/verilemma/actions/runs/50544701750) passed on that revision. The [private reporting form](https://github.com/verilemma/verilemma/security/advisories/new) is enabled. See [tested platforms](../../SECURITY.md) for the scope of this alpha.

## Alpha candidates

The workspace version is 0.1.0-alpha.1. Publish only `verilemma` followed by `cargo-verilemma`. The CLI requires the exact library prerelease with the `execution` feature. The experimental assistant and arithmetic example remain private. Package archives include the MIT license, a [registry README](../alpha/README.md), sources and the CLI template where applicable. Integration tests depend on checkout fixtures and run in the repository.

The user confirmed email verification on 2026-12-20. Publication and crate ownership remain separate decisions. No release credentials are needed for rehearsals.

## Rehearsal

Run `python3 -B scripts/release/rehearse.py` from a trusted checkout with registry access. It uses a fresh directory, changes only the staged workspace publication setting and runs Cargo publish with --dry-run and the locked dependency graph. It never issues an upload command. No credentials are configured in the rehearsal workflow.

With cached dependencies use `python3 -B scripts/release/rehearse.py --offline`. This skips registry checks. Cargo 1.95.0 failed to read a checksum from its temporary offline registry during multi-package verification. The offline path therefore separates archive generation from verification. Both paths check the expected license, README and template, check the normalized library and binary targets, rebuild both archives with a local patch and the original lockfile, install the CLI into a temporary directory and run the arithmetic plan. A standalone application also consumes the unpacked library with default features. Review warnings about omitted checkout-only integration tests separately from the repository test suite.

### Historical rehearsal and partial upload on 2026-12-20

[Linux rehearsal 155951475671](https://github.com/verilemma/verilemma/actions/runs/50541913253/job/155951475671) at `83e86d5c369d214202c8dd3479a7a54c6a36fb7b1bdc46b2637e09c06ac93998` verified ten 0.1.0-alpha.1 candidates. Cargo skipped every upload. The independent rebuild and both planned properties passed.

The initial upload published `verilemma-core`, `verilemma-backend`, `verilemma-config`, `verilemma-evidence` and `verilemma-executor` before a registry rate limit stopped publication. The five component packages were subsequently removed. The [new layout](../adr/004-public-packages.md) has no dependency on those packages. Do not resume the old batch or reuse its staged files. Rebuild from the reviewed two-package revision. The earlier hosted rehearsal only covers the previous layout.

## Signed GitHub prerelease

The [v0.1.0-alpha.1 prerelease](https://github.com/verilemma/verilemma/releases/tag/v0.1.0-alpha.1) was published on 2026-12-20. The tag points to the reviewed source revision `3ac9bdf`. The maintainer authorized an OpenSSH Ed25519 signature over `SHA256SUMS` for this release. The signature covers the source tarball, CycloneDX inventory, release notes and revision through their checksums. GitHub's automatically generated archives are outside this set.

Download the six named assets into a clean directory. Confirm the signing key fingerprint against an independently trusted copy before using the [release-specific signer file](../releases/v0.1.0-alpha.1.allowed_signers). The approved fingerprint is `SHA256:u6iWEJjz5f2Kc/QFhs0HO4lcS8hZU9nYcfJWxuTUdBM`. Run from a checkout containing that file with `dir` set to the download directory.

```sh
python3 -B scripts/release/verify.py "$dir" docs/releases/v0.1.0-alpha.1.allowed_signers ogunkirikci \
  RELEASE.md REVISION verilemma-0.1.0-alpha.1.cdx.json verilemma-0.1.0-alpha.1.tar.gz
```

The six files downloaded after publication matched the reviewed local copies byte for byte. The public key file contains no private key material.

## First publication checklist

1. Review the main revision, all required CI jobs, the dependency inventory, expected initial owner, distribution terms, reporting channel and signing identity. The first publisher becomes the initial owner. Record explicit release approval separately from the rehearsal.
2. In a clean trusted checkout with the locked dependencies cached and a patched Python 3.11 or newer, run the following commands. The output directory must be new. The script rebuilds the packages from the tracked source archive without registry access.

```sh
revision=$(git rev-parse HEAD)
python3.11 -B scripts/release/prepare.py "$revision" "target/alpha/$revision"
(cd "target/alpha/$revision" && shasum -a 256 -c SHA256SUMS)
```

3. Review the unsigned source archive, workspace SBOM, RELEASE.md and REVISION. Every revision needs a new bundle. The approved signer signs SHA256SUMS using the verilemma-release namespace. Independently verify the signature and the four filenames using verify.py before attaching any assets. A successful checksum comparison alone provides no proof of signer identity.
4. Confirm both names immediately before publication. Use the approved publisher's local Cargo credential store. Keep tokens out of chat, Git, logs and shell arguments. Use only the permissions required for first publication and revoke the temporary token afterward.
5. After approval, use the reviewed source archive in a fresh directory and the same staging function as the rehearsal. The following commands only stage the packages and run a final dry run. Run them from the extracted source root.

```sh
stage_dir=$(mktemp -d)
python3.11 -B - "$stage_dir" <<'PY'
from pathlib import Path
import sys
sys.path.insert(0, "scripts/release")
from rehearse import stage
stage(Path(sys.argv[1]))
PY
cd "$stage_dir"
cargo publish --dry-run --registry crates-io --locked -p verilemma -p cargo-verilemma
```

6. Only after the final approval, the publisher can run that command without the dry-run flag. A multi-package upload can partially succeed. On interruption, inspect the registry versions and ownership for every package before retrying only missing packages in dependency order. Stop on any conflicting package identity.
7. Confirm each owner, install the exact prerelease CLI and build a fresh consumer of the library using crates.io. Confirm the tag points to REVISION before publishing the GitHub prerelease. Do not mark the alpha as latest stable.
