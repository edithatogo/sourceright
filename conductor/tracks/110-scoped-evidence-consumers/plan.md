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

- [ ] Add the smallest local identity/span/binding adapter, reusing existing
  hashes, serializers and validation mechanisms. Prove prior unscoped behaviour
  and canonical CSL are unchanged before deleting any duplicated consumer helper.
- [ ] If justified, add transport for typed, version-bound support observations.
  rcagent CAW09 owns semantic support, CAW10 temporal entitlement, and CAW21
  combined quality/coverage evaluation. Contradictory-evidence retrieval remains
  a consumer verification requirement; it is not the CAW10 deliverable.
  A `not_assessed` response remains useful.
- [ ] Run the matrix with network disabled and synthetic canaries. Verify there
  is no network fallback, exception/log leak, out-of-view cache reuse, silent
  observation promotion or post-render stale acceptance. Record actual commands,
  failures and exact input/output revisions.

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

Owned runtime paths: `src/provenance.rs`, `src/main.rs`,
`src/mcp.rs`, relevant exports/manifests, provenance schemas, focused tests and
the corresponding public documentation. This is a partial Track 110 candidate,
not completion of the broader evidence-view or consumer-admission requirements.

[PR #162](https://github.com/edithatogo/sourceright/pull/162), inspected at
`84adfe5c880c99a6b4064e6357fdd60becfdfaa9`, owns Track 112 shared public-provider
planning and the registry/index paths. This slice does not modify those paths,
provider runtimes or defaults. PR #105's StandardFlow boundary remains separate.

### Numeric reuse qualification blocker

CiteWeft [PR #42](https://github.com/edithatogo/citeweft/pull/42), inspected at
`8eca252866de1b16ef9671309c84391ac0732309`, exposes the reusable grammar with
explicit member and dash policies. Its base includes sha2 0.11; this consumer
still uses sha2 0.10 and its ordinary dependency gate rejects duplicates.
[PR #166](https://github.com/edithatogo/sourceright/pull/166) owns the sha2 upgrade.
Consuming the new API requires that dependency work, a genuine generated lock,
and receiving grammar/span regressions at an exact producer SHA. It is not
qualified by source comparison or producer tests alone.

Accordingly this slice leaves `Cargo.toml`, `Cargo.lock` and `src/reconcile.rs`
unchanged, retaining `fb48944c89c00d365745a3610225d3a0ebcb0103` as the consumer
pin. No lockfile is synthesized and no dependency/required-check gate is changed.
Local Rust execution is unavailable; ordinary repository Actions will provide
the execution evidence for the independent v2 contract candidate.

