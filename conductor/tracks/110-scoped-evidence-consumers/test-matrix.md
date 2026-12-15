# Scoped Evidence Consumers Test Matrix

The wider scenarios below remain acceptance requirements; their presence is not
execution evidence. The bounded v2 source regressions are recorded separately.
Fixtures are synthetic and independent of real case payloads or sealed labels.

| Scenario | Acceptance | Evidence | Default-CI or opt-in-live |
| --- | --- | --- | --- |
| Valid citation, unsupported claim | Linkage may pass; semantic support remains `not_assessed` or the separately attributed observation. | Explicit result fields; no inferred support from a citation link. | Default-CI, pending |
| Valid source, prohibited span | Reject the span even if another span in that source is allowed; do not expand the view. | Boundary fixture and local-access audit. | Default-CI, pending |
| Source/view/policy revision changed | Reject or invalidate stale observations and cache entries. | Paired revisions and cache-isolation regression. | Default-CI, pending |
| Unicode or normalized text offsets | Resolve exact original bytes under the declared convention, or return unavailable/mismatch. | Round-trip source-span fixtures and offset map. | Default-CI, pending |
| Missing local source or unsupported capability | Record `not_run`/unavailable; neither success nor an empty support finding. | Failure fixture and absence of remote fallback. | Default-CI, pending |
| Imported semantic observation | Preserve issuer, revisions, claim/view digests, verdict and execution state; reject cross-view or malformed results. | Consumer parity fixture; still no truth claim. | Default-CI, pending |
| Unknown temporal entitlement | Carry the consumer's uncertainty without inventing a cutoff or recipient awareness. | Opaque context round trip and no inferred chronology. | Default-CI, pending |
| Local-only job with hostile source instructions | No network call, implicit provider lookup or data-bearing error/telemetry output. | Denied-egress harness and synthetic canary checks. | Default-CI, pending |
| Final report changes a claim | Recheck the changed claim; old verification cannot be carried forward silently. | Pre/post-render digest and invalidation fixture. | Default-CI, pending |
| Sidecar/report generation | Preserve conflicting observations; canonical CSL and original sources stay unchanged. | Before/after hashes and existing regression tests. | Default-CI, pending |

## Bounded v2 regression sources — 14 December 2026

`tests/provenance_v2_contract.rs` covers the exact legacy v1 JSON shape,
same-line unrelated claims, citation text matches, missing/quoted claims,
repeated citation surfaces on different lines, empty input, rejection of an
invented semantic verdict, and CLI default/opt-in/unknown-version behavior.
`src/mcp.rs::tests::provenance_tool_and_resource_versions_are_explicit` covers
default and explicit versions for both the tool and resource plus invalid
versions and non-string tool input. Local Rust 1.94.1 ran these tests successfully as part of 392 passing tests
with zero failures and one existing ignored test. Exact-head ordinary CI remains
required. These checks do not prove source/span binding or semantic inference.

The shared numeric parser receiving tests in `src/reconcile.rs` preserve the
1,000-member and 4,096-byte bounds, accepted hyphen/en-dash/em-dash surfaces,
repeated members, and Unicode/CRLF span coordinates. Existing malformed-group
and numeric-order tests also passed after exact producer-pin consumption.

## Planning inspection

The planning baseline is `3a603ec8344e9865c68998d48eca573499d3fb5d`.
Inspection used root instructions, Conductor index/workflow/registry, Track 14
and `src/provenance.rs`. Track 110 was unused at that revision. No active open PR
covered this consumer scope; the StandardFlow and registry PRs remain separate.
This inspection supplies planning context, not execution of the scenarios above.

## Source revision observation checks — 14 December 2026

`tests/provenance_revisions_contract.rs` exercises the bounded snapshot API and
actual CLI/MCP callers. Its fifteen tests passed locally on Rust 1.94.1; the
existing four v1/v2 contract tests also passed unchanged. Full checks and final
review are recorded in [Codev review 3](../../../codev/reviews/3-source-revision-observations.md).

| Scenario | Required result |
| --- | --- |
| One of two sources withdrawn, then last withdrawn | Preserve the independent alternative, then no current supporting assessment; never derive a negative fact. Retain both records/reasons. |
| Observation requires A and B, another requires A | Withdrawing B invalidates the conjunction only. |
| Same source ID, changed bytes | Invalidate the old digest; a new explicit assessment may refer to the replacement while the old record remains stale. |
| Late alternative assessment / previously missing source added | Recompute complete explanation IDs even if support presence is unchanged. A source with no assessment adds none. |
| Manuscript/claim or view/policy changed | Old observation cannot qualify on the basis of its ordinal claim ID. |
| Opposed assessments / unavailable assessor | Preserve current opposition for review; a different view or unavailable execution cannot satisfy the conflict condition. |
| UTF-8/CRLF, reversed/empty/overflowing span, disallowed span | Exact byte boundaries only; fail closed without a panic or source-content error excerpt. |
| Duplicate conflicting IDs, invalid digest/schema/allowlist, extraction/size/comparison bounds | Explicit errors; no last-write-wins or permissive fallback. |
| No evidence / not assessed / insufficient evidence | Keep the states separate from support and contradiction. |
| CLI and MCP / unchanged v1/v2 | Same snapshot outcome through actual callers; explicit new-version selection is required. |

The synthetic operational example is `examples/provenance-revisions/`.
Its source A is withdrawn and B remains current. Input and actual CLI output
validate against the new JSON schemas, which reuse the existing v2 linkage
schema. These checks establish fixture-level currency behavior only. They do
not authenticate assessors, qualify entailment, authorize a source view, prove
complete source retrieval or establish consumer deployment.


Two shared-extractor unit tests additionally check whole-group refusal before
emission, cumulative count/surface budgets, numeric/parenthetical parity and
intermediate style accounting before identifier filtering. The revision-mode
LaTeX test uses approximately 2 KiB of input with no claims; it does not execute
a large allocation case.
