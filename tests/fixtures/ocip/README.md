# OCIP test fixture

This directory is reserved for synthetic protocol regression cases. OCIP is a test suite only. It is outside the shipped CLI, backend, policy and workspace libraries. No production decoder, network service or customer payload belongs here.

The planned tests exercise framing boundaries, sequence and offset updates, pending byte limits and terminal transitions. Keep any reference implementation under this directory. Passing this suite cannot certify an external OCIP implementation. The first Kani and sandbox checks use the independent arithmetic fixture and do not depend on this suite.
