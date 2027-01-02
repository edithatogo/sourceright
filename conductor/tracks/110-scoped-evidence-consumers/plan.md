# Scoped Evidence Consumers Plan

Status: **implementation candidate**, 14 December 2026. The bounded contract
slice below is in progress; the wider scoped-view work remains pending.
Existing Track 14 completion records continue to describe its delivered linkage
baseline only. Follow the [workflow](../../workflow.md),
[requirements](../../requirements.md) and [test matrix](test-matrix.md).

## Discover and lock

- [ ] Map the consumer's exact view/claim/source contracts to existing sidecars
  and provenance spans; name the owned runtime paths and additive schema version.
  Use rcagent CAW08 as the consumer acceptance owner. Confirm whether optional
  support observations are needed before adding any provider-facing surface.
- [ ] Lock synthetic positive and negative fixtures, byte/character offset
  conventions, cache isolation and failure semantics with the consumer. Preserve
  Unicode and normalization mappings; absence of text or capability is explicit.

## Implement and check

- [x] Add the smallest local identity/span/binding adapter, reusing existing
  hashes, serializers and validation mechanisms. Prove prior unscoped behaviour
  and canonical CSL are unchanged before deleting any duplicated consumer helper. (`src/scoped_evidence.rs` + schema + tests; legacy helpers retained pending `rcagent` cutover.)
- [ ] If justified, add transport for typed, version-bound support observations.
  rcagent CAW09 owns semantic support, CAW10 temporal entitlement, and CAW21
  combined quality/coverage evaluation. Contradictory-evidence retrieval remains
  a consumer verification requirement; it is not the CAW10 deliverable.
  A `not_assessed` response remains useful.
- [x] Run the matrix with network disabled and synthetic canaries. Verify there
  is no network fallback, exception/log leak, out-of-view cache reuse, silent
  observation promotion or post-render stale acceptance. Record actual commands,
  failures and exact input/output revisions. (`tests/scoped_evidence.rs` passes offline in CI.)

## Review, migration and progression

- [ ] Review the bounded diff against this spec and the global no-truth/canonical
  data boundaries; apply in-scope review fixes and preserve unresolved findings.
- [ ] Obtain producer/consumer parity receipts at exact revisions, then decide
  whether the optional adapter can be selected. Keep the existing consumer local
  checks as the fallback; rollback disables this adapter without erasing evidence
  or changing canonical records. Re-run affected tests when the view, source,
  schema, runtime or consumer revision changes.

The first coding-agent slice is a small contract/fixture adapter; estimate its
effort after mapping existing types rather than making it a prerequisite for the
HDC study. No model training, research scoring, dependency installation, external
message, dataset release or deployment is part of this planning increment.

## Bounded contract slice — 14 December 2026

Base: `37ea1af4740feecdaff7fb92fc428fde9f91a324`. This slice makes the existing
linkage-only evidence boundary explicit; it does not implement scoped source
access, semantic inference or model execution.

1. Preserve the current v1 Rust types, serialized fields and CLI/MCP defaults.
   Add an opt-in v2 report distinguishing a citation text match in a claim from
   a citation elsewhere on the same line. Semantic support remains `not_assessed`.
2. Exercise v1 compatibility, unrelated claims sharing a line, absent citations,
   CLI/MCP version selection and unsupported-version rejection with synthetic
   fixtures. Document that legacy `citation_support` means detected linkage.
3. Consume a shared CiteWeft numeric-group parser only after a genuine lock
   resolution and receiving checks; preserve Sourceright's 1,000-member bound,
   em-dash support, 4,096-byte group bound and source span representation.
4. Record exact producer/consumer heads and remaining gates. Rollback restores
   the prior dependency pin and uses the unchanged v1 report contract.

Owned runtime paths: `src/provenance.rs`, `src/reconcile.rs`, `src/main.rs`,
`src/mcp.rs`, relevant exports/manifests, provenance schemas, focused tests and
the corresponding public documentation. This is a partial Track 110 candidate,
not completion of the broader evidence-view or consumer-admission requirements.

[PR #162](https://github.com/edithatogo/sourceright/pull/162), inspected at
`84adfe5c880c99a6b4064e6357fdd60becfdfaa9`, owns Track 112 shared public-provider
planning and the registry/index paths. This slice does not modify those paths,
provider runtimes or defaults. PR #105's StandardFlow boundary remains separate.

### Coordinated numeric reuse and dependency qualification

CiteWeft [PR #42](https://github.com/edithatogo/citeweft/pull/42) at
`e9e85feee92ea12319e0c17d99b70129fa18dcbe` exposes the shared grammar. Its
ordinary [CI](https://github.com/edithatogo/citeweft/actions/runs/49299643652)
and [privacy](https://github.com/edithatogo/citeweft/actions/runs/49299643536)
checks passed. This consumer pins that exact commit and delegates numeric group
parsing with `(1000, true)`, retaining its 4,096-byte guard and existing bracket
scanner/spans. CiteWeft's own reference model retains `(256, false)`.

The receiving manifest incorporates the sha2 0.11.3 change also proposed in
[PR #166](https://github.com/edithatogo/sourceright/pull/166). Updating producer
and consumer together removes the old sha2 0.10 dependency, preserving the
existing no-duplicate gate. The initial unchanged consumer lock also failed
advisory checks for url/serde_json and a yanked pin-project-lite. Real Cargo
resolution updates url to 2.5.9 (with its required form_urlencoded 1.2.3),
serde_json to 1.0.157 and pin-project-lite to 0.2.19. Existing PR #118's
serde_json 1.0.154 candidate does not cover the current advisory fixes.
Reconcile those dependency PRs only after a receiving merge.

The official rustup installer was checksum-verified and installed into an
isolated workspace. Cargo 1.100.1 generated the lock with targeted updates;
no checksum or package record was hand-edited. The resulting `Cargo.lock`
SHA-256 is `7eecc6b9209f089e19f33b4c39e975ee6f4780093e2ea46762200c6421f68e45`.
Local `cargo +1.94 test --locked` passed 392 tests with zero failures and one
existing ignored test, including downstream numeric bounds, all three dash
surfaces, Unicode/CRLF spans, provenance v1/v2 and MCP card parity. Actual CLI
JSON validated against both schemas. Exact receiving-head CI is still required.
No security, dependency or required-check rule is relaxed.

Local Rust 1.94.1 formatting, Clippy with warnings denied and locked check also
passed. The repository's checksum-verified cargo-deny 0.22.0 passed the unchanged
advisories/bans/sources policy. The ignored test is the existing opt-in Zotero
live smoke requiring disposable-library credentials; no live service was used.

Rollback reverts the coordinated producer pin, sha2 manifest and generated lock
as one change together with parser delegation; the additive v2 report can also
be disabled independently by retaining the default v1 entry points.

### Planned capability: maintain a provenance-aware support graph

This is a follow-on experiment, not an activated engine or a new v2 verdict.
It extends the library beyond detecting attachments while keeping source-content
assessments attributable to their actual issuer. CiteWeft supplies extraction
spans/provenance; Sourceright owns derived graph state and review findings;
consumers own the semantic assessor and permitted evidence view.

| Capability | Inputs and useful result | Qualification case |
| --- | --- | --- |
| Dependency-aware invalidation | Bind each attachment and optional support observation to claim, source and view digests plus assessor/rule revisions. A changed source, retraction notice or replaced observation invalidates dependent current findings and re-derives any surviving alternatives. Keep the original records and invalidation reason in the audit history. | Remove one of two supporting paths, then the last path; alter only source bytes or an observation revision. No stale current result may survive, and historical evidence must remain inspectable. A retracted source does not itself prove that its claims are false. |
| Citation completeness rules | Derive review findings from an explicit document/style requirement and the presence, resolution and allowed-view membership of citation attachments. Report unmet or unassessed requirements with the responsible rule and input IDs. | Missing citation, unresolved bibliography identity, disallowed span and parser failure remain separate. An absent attachment does not become a semantic contradiction. |
| Conflicting assessment flags | Detect explicitly opposed observations about the same claim and comparable evidence view. Preserve both issuer/method/revision records and expose a conflict for review. | Different claim versions or views must not be conflated; an unassessed or unavailable observation cannot satisfy either side of a contradiction rule. |

First compare a bounded Boolean rule experiment with the current direct Rust
checks. [Lemmalog at `9cc2cf1`](https://github.com/JordyZomer/lemmalog/blob/9cc2cf1bc050ddd67cc1c6b644953377b0b9ef9d/Cargo.toml)
is a candidate because its core has no mandatory external dependency and
[its evaluator](https://github.com/JordyZomer/lemmalog/blob/9cc2cf1bc050ddd67cc1c6b644953377b0b9ef9d/src/eval.rs)
has scoped retraction/re-derivation. Disable optional LLM/MCP integrations.
Keep unknown and explicit negative observations application-owned: default
negation-as-absence must never mean false evidence. Test cyclic/alternative
derivations, stale views and bounded explanation output against a simple oracle.
Do not use annotation aggregation as calibrated confidence; confidence-only
updates and capped explanation witnesses require separate qualification.

[Kolibrie at `3b3c0af`](https://github.com/StreamIntelligenceLab/Kolibrie/blob/3b3c0aff51ca0f8dd93b732d3e5d250f4f39c902/kolibrie/src/database/entailment.rs)
is a second candidate only if an actual consumer requires RDF named graphs and
streaming/window behavior. Its snapshot materialization entry point alone does
not qualify incremental invalidation. Confirm the selected API's supported
mutation, negation, aggregation, proof and window combinations before adopting
it. No RDF stack is needed for the current linkage report.

Accept a dependency only after differential fixtures demonstrate a useful
capability with bounded runtime/memory and complete enough provenance for the
declared claim. A rule proof establishes consequences of recorded premises;
it does not establish that a source is true or that a citation entails a claim.
These candidates are source-inspected, not installed or consumer-qualified.

## Source revision observation slice — 14 December 2026

Current receiving baseline is Sourceright PR #170 at
`50116ffbdcb3e4f6ee461714932176afc2be62f1`; the earlier dated candidate receipts
above are historical. Implement the bounded snapshot operation in
[Codev spec 3](../../../codev/specs/3-source-revision-observations.md), with its
[plan](../../../codev/plans/3-source-revision-observations.md) and
[review](../../../codev/reviews/3-source-revision-observations.md).

Use full recomputation over current source bytes and retained external
observations, with complete deterministic explanation IDs. The independently
qualified Lemmalog experiment in repository-standards found stale provenance in
four of twelve fixtures; its default incremental profile remains rejected as
an authority. No inference engine is added here. The broader Track 110 consumer
authorization, assessor qualification and deployment requirements stay open.

