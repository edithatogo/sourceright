# Acceptance matrix

Use the producer's existing `migration/sourceright/parity-cases.json` and
`scripts/check_sourceright_migration.py` as inputs, then run the actual consumer.
Do not substitute a fresh duplicate fixture format or generic framework.

| Gate | Required evidence | Disposition at planning |
| --- | --- | --- |
| Source/rights | Exact producer and consumer revisions, licence/notices, credentials/content terms | Code boundary inspected; particular migration unqualified |
| Producer | `python scripts/check_sourceright_migration.py` and `cargo test -p searchright-sourceright-compat --locked` on selected source | Existing commands; no new execution claim |
| Consumer | Existing locked Cargo fmt/check/clippy/test gates plus old/new provider comparisons | Not run for this documentation candidate |
| Request behavior | Query escaping, paging, timeouts, retries, cancellation, rate limits and empty/error results | Per-provider cases required |
| Response/evidence | CSL/sidecar conservation, rights, provenance, receipts and conflict/unknown states | No promotion of evidence to truth |
| Cache/replay | Existing behavior versus staged core capability and explicit unsupported cases | Must not be inferred from the ADR |
| GUI/CLI | Every exposed action has documented command/configuration; same fixture and permission boundary | Full host inventory and acceptance open |
| Installed package | Build/install outside producer and consumer source trees, actual entrypoints and outputs | Open |
| CI/release | Producer release, consumer lock pin, required contexts and current receiving checks | Separate owners and evidence |
| Rollback | Restore old adapter/default, pin and configuration; retain receipts and data | Open |

For GUI/CLI comparison include inspect/navigation, select/filter, settings/theme
where owned, run, cancel, retry, preview/apply, accept/reject, export, history and
undo/recovery. Compare stdout/stderr, structured output, exit status and lasting
state. Unavailable external-host functionality is an explicit gap. Retain the
old integration until affected consumers have accepted a supported replacement.
