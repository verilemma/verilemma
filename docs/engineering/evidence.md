# Evidence and policy

## Local source identity

The fingerprint command reads a stable local directory. Version 1 hashes length-prefixed fields using SHA-256, including the exact manifest bytes, profile, sorted relative paths, directory entries, file contents and Unix executable bits. It includes untracked and ignored files. Only the root entries .git, .local-history and target are reserved and skipped. Keep source inputs outside those entries.

Symbolic links, non-UTF-8 paths and special files outside the exclusions fail the scan. The digest does not cover external dependencies or concurrent changes. A trusted run still requires an isolated immutable snapshot. Matching hashes alone cannot establish that a verifier ran.

## Reviewed inputs

Inputs::capture binds the source fingerprint to policy bytes, specification bytes and a map from tool roles to binary digests. Supply actual regular files for every required role, including the compiler, translator and solver. The coordinator must obtain its expected inventory independently. Comparison rejects a missing or extra role and identifies a changed binary. A tool name or version string cannot replace its byte digest.

## Local evidence store

Store::put saves exact bytes under a SHA-256 filename using exclusive creation. Existing files are verified before reuse. Store::save serializes a versioned run envelope only after checking both raw streams of every observation. Store::load takes a separately trusted digest, checks the envelope and checks every referenced stream again. A partial write or a corrupt object fails closed and requires operator recovery. A trusted directory and independent expected digest are essential. These files are not signed or protected from the filesystem owner.

Only recorded findings can be stored in this initial format. A missing finding must block reconciliation. Storage integrity does not establish that a report came from an authorized backend.

## Obligation reconciliation

The policy crate selects expected properties from a caller-supplied profile. It matches each property ID and exact harness entry once and returns pairs in stable ID order. Unknown profiles and incomplete, duplicated, extra or substituted observations are errors. Matching the set is only a structural check. Negative findings are retained for evaluation.
