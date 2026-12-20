# Scoped Evidence Consumers Spec

## Goal

Allow a consumer to bind a provenance result to its exact permitted evidence
view while distinguishing source identity, citation linkage, exact-span fidelity
and optional semantic-support observations. Full evidence-view binding remains
planned. The bounded linkage-contract candidate below is not a semantic verifier.

## User outcome

An investigator can see what was actually checked, against which source bytes
and view, and which questions remain unassessed. The first consumer is the
[rcagent cognitive-autopsy programme](https://github.com/edithatogo/rcagent/pull/117),
whose CAW08–10 and CAW21 own exact source verification, local support assessment,
temporal entitlement and combined evaluation. Contradictory-evidence retrieval
remains a separate consumer verification requirement. Its initial studies can
continue with existing local checks while this optional integration is pending.

## Scope

- Reuse the [Track 14](../14-claim-source-provenance/spec.md) graph and existing
  verification sidecar; keep canonical CSL and legal citations unchanged.
- Define a versioned, neutral binding from a consumer's trusted local policy to
  the allowed source revisions and spans. Carry an opaque view ID, content
  digest, consumer context/recipient-scope reference and the immutable policy
  revision. Temporal cutoffs are consumer-supplied context; Sourceright does not
  infer who knew what or assign clinical meanings to clocks.
- Check source identity, revision/hash and exact span within that binding. A
  valid citation to an out-of-view span must not pass this scoped check.
- Carry optional consumer/provider support observations without converting them
  into Sourceright findings of truth. Results retain the assessor, method/model
  and configuration revisions, source/claim/view digests and execution state.
- Recheck the binding after report transformations. A changed claim or evidence
  view invalidates the earlier result instead of silently reusing it.

## Out of scope

Clinical labels, decision quality, causal attribution, patient preferences,
eligibility policy and release decisions remain with the consumer. This track
does not build a general LLM/NLI subsystem, fetch case data from remote services,
alter the provider-runtime ownership boundary, or claim that multiple models
provide independent truth. StandardFlow PR #105 remains a separate integration.

## Data contracts

The wider binding/observation requirements below include consumer-owned policy
and admission work. The received opt-in linkage v2 contract is the baseline.
The source-revision operation at the end of this spec implements a bounded
local currency check, with ordinary CI still required for that new revision.

### Received linkage v2 baseline

`sourceright.provenance_report.v2` distinguishes `citation_text_match` from
`line_proximity`, with `semantic_support: not_assessed` on every link and the
whole report. Citations are matched only on their detected line. Claim extraction
retains its existing period/line heuristic and coarse spans; neither relation
asserts exact attachment, bibliography identity or source-content support.

The existing Rust entry point, JSON v1 shape and CLI/MCP defaults are preserved.
Legacy `citation_support` and `unsupported_claim` labels mean detected and
missing linkage only. V2 is selected explicitly by the new Rust entry point,
CLI `--v2`, or MCP `schema_version: v2`. Unknown MCP versions fail explicitly.
V2 does not import semantic observations or implement any of the
source/view bindings in the following table.

| Record | Required distinctions |
| --- | --- |
| Consumer evidence binding | Exact source revisions/hashes, allowed spans and coordinate convention; immutable view/policy digests; opaque context and recipient-scope references; any declared cutoff and uncertainty supplied by the consumer. Model output cannot expand the allowlist. |
| Deterministic result | Identity, citation linkage and span fidelity are separate checks with `passed`, `failed` or `not_run` and explicit reason/evidence. Missing local bytes do not pass. |
| Optional support observation | `supported`, `contradicted`, `insufficient_evidence` or `not_assessed`, separate from execution states such as completed, unavailable or error. Record issuer, method/configuration, exact claim digest, permitted view and evidence spans. These are scoped observations, not canonical truth. |
| Derived report | Preserve unresolved/conflicting observations, reference the same binding and invalidate stale results after edits; never write support verdicts into canonical CSL. |

For a local-only consumer operation, no case-derived query, identifier, span,
exception payload or result may fall back to a remote provider. Keep existing
explicit public-bibliography operations separate. Cache keys and derived reports
must include the binding identity so a broader view cannot contaminate a narrower
one. Generic code validates identity and declared membership; the consumer owns
whether the selected evidence is substantively appropriate.

## Claim boundary

The current [provenance implementation](../../../src/provenance.rs) establishes
linkage diagnostics, not semantic support. A supported observation is bounded by
its assessor and evidence; a faithfully represented account can remain disputed.
The absence of a citation, absence of evidence and contradiction are different
states. Hash/span validation does not establish clinical or factual truth.

## Evidence level target

First target: deterministic, synthetic-fixture consumer parity at pinned producer
and consumer revisions. Require failure-path and network-boundary evidence before
claiming a scoped local adapter. Keep benchmark quality, model qualification,
downstream compatibility and operational authorisation separate. No source/model
data are admitted or published by this planning change.

## Parallelization plan

Sourceright owns neutral provenance/binding and observation transport. rcagent
owns local semantic checking, temporal interpretation, clinical materiality and
patient-centred evaluation. Searchright owns shared public provider/query/receipt
primitives. Reuse maintained hashing, serialization and schema tooling after
existing contract tests pass; do not copy consumer inference code into this crate.
Confirm owned runtime paths before implementation and review shared schemas
serially. See the [plan](plan.md) and [test matrix](test-matrix.md).

## Bounded source-revision operation

The next additive slice is specified in
[Codev spec 3](../../../codev/specs/3-source-revision-observations.md).
It checks exact local source bytes, source/claim revision currency and declared
allowed UTF-8 spans for externally supplied observations. The existing CLI and
MCP tool select its separate input/report contracts explicitly; v1/v2 defaults
and wire shapes stay unchanged. Full snapshot recomputation retains all current
alternative observations and explicit stale-record reasons, even when the
presence of support did not change. A conflict flag preserves opposed current
observations for review, without resolving which assessor is correct.

This is a declared-membership/currency adapter, not a consumer authorization
system, semantic assessor, durable event log or inference backend. The caller
owns source identity, immutable view/policy references, assessor authenticity and
retention of historical snapshots. Exact digest matches do not grant authority.
The broader source-view and downstream admission requirements above remain open.

