# Source revision observation currency plan

1. Freshly inspect archived flags, heads, AGENTS, Track 110 and open PR paths.
   Use Sourceright main `50116ffbdcb3e4f6ee461714932176afc2be62f1`.
   PR #162 owns Track 112 and Conductor indexes; PR #105 owns the separate
   StandardFlow contract. Neither changes the selected runtime paths.
   CiteLattice PR #37 owns event replay; do not duplicate or edit that work.
2. Add one domain module using stdlib maps and existing sha2/serde. Wire the
   existing provenance CLI and MCP tool explicitly; keep v1/v2 and resources
   unchanged. Add input/report schemas and synchronized MCP discovery metadata.
3. Test alternative and conjunctive premises, last-source withdrawal, revision
   replacement, late support, newly available sources, manuscript/claim/view
   changes, conflicts, malformed/duplicate input and byte boundaries. Exercise
   the actual CLI and MCP callers, legacy contracts and error redaction.
4. Run Rust 1.94.1 formatting, Clippy, focused/full locked tests and locked check.
   Validate schema examples and documentation/card parity. Root provides
   independent review and ordinary hosted qualification; no remote mutations
   or automatic commit from this checkout.

The initial baseline v1/v2 integration suite passed all four tests on Rust
1.100.1 before source edits. The declared Rust 1.94.1 toolchain was then
installed with normal verified rustup for final qualification. Cargo manifests,
lockfile and provider pins stay unchanged.
