# Evidence and policy

## Local source identity

The fingerprint command reads a stable local directory. Version 1 hashes length-prefixed fields using SHA-256, including the exact manifest bytes, profile, sorted relative paths, directory entries, file contents and Unix executable bits. It includes untracked and ignored files. Only the root entries .git, .local-history and target are reserved and skipped. Keep source inputs outside those entries.

Symbolic links, non-UTF-8 paths and special files outside the exclusions fail the scan. The digest does not cover external dependencies or concurrent changes. A trusted run still requires an isolated immutable snapshot. Matching hashes alone cannot establish that a verifier ran.
