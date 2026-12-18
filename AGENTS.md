# Working on Verilemma

- Write all new code, comments, diagnostics, documentation and task records in English.
- Read docs/engineering/README.md and docs/tasks/README.md before choosing work.
- Preserve existing task IDs. Split broad work before implementation and mark the selected task Active.
- Keep core independent of filesystem, process, backend SDK and AI dependencies.
- Add regression tests for behavior changes. Run sh scripts/check.sh from the root.
- For each completed or blocked task, update the ledger and append a dated record to docs/tasks/journal.md in the same change. Include implementation notes, exact test commands, observed results and limitations. Never invent missing results.
- Update the knowledge base when behavior changes. Record architectural decisions in docs/adr/.
- Keep ordinary tests, plans and actual backend evidence distinct. Never silently downgrade required verification.
