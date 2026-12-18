# Evidence and policy

## Local source identity

The fingerprint command reads a stable local directory. Version 1 hashes length-prefixed fields using SHA-256, including the exact manifest bytes, profile, sorted relative paths, directory entries, file contents and Unix executable bits. It includes untracked and ignored files. Only the root entries .git, .local-history and target are reserved and skipped. Keep source inputs outside those entries.

Symbolic links, non-UTF-8 paths and special files outside the exclusions fail the scan. The digest does not cover external dependencies or concurrent changes. A trusted run still requires an isolated immutable snapshot. Matching hashes alone cannot establish that a verifier ran.

## Reviewed inputs

Inputs::capture binds the source fingerprint to policy bytes, specification bytes and a map from tool roles to binary digests. Supply actual regular files for every required role, including the compiler, translator and solver. The coordinator must obtain its expected inventory independently. Comparison rejects a missing or extra role and identifies a changed binary. A tool name or version string cannot replace its byte digest.
