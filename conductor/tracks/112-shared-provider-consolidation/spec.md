# Shared provider consolidation specification

## Goal and owning contracts

Reduce duplicate public-provider maintenance by consuming the existing neutral
Searchright core where measured parity permits it. Preserve Sourceright's CSL,
citation verification, legal model, sidecar and editorial-consumer contracts.
Follow [requirements](../../requirements.md), [design](../../design.md) and the
[deprecation policy](../../deprecation-policy.md). This is a consumer follow-up
to the completed provider implementation tracks, not a reopening of their
historical completion records.

## Current evidence — 29 November 2026

| Repository | Source revision | Distinct responsibility |
| --- | --- | --- |
| [sourceright](https://github.com/edithatogo/sourceright) | `37ea1af4740feecdaff7fb92fc428fde9f91a324` | Citation integrity, canonical CSL, verification sidecars and journal/editor consumers |
| [searchright](https://github.com/edithatogo/searchright) | `444c5199c0887c0259fe47c3d2545b5c6b877d6d` | Evidence search, review/screening/PRISMA and the neutral provider/query/receipt core |
| [citeweft](https://github.com/edithatogo/citeweft) | `ab42daf5a68de93565d2ca2313e5cf4589ba4c50` | Document/reference extraction, retained as a distinct dependency |

The [accepted producer ADR](https://github.com/edithatogo/searchright/blob/444c5199c0887c0259fe47c3d2545b5c6b877d6d/docs/adrs/0001-shared-evidence-search-core.md)
places query ASTs, dialect compilation, provider execution, rate/retry policy,
receipts and audit primitives in `evidence-search-core`. Response caching and
replay are staged capabilities. The
[migration packet](https://github.com/edithatogo/searchright/tree/444c5199c0887c0259fe47c3d2545b5c6b877d6d/migration/sourceright)
and [integration passport](https://github.com/edithatogo/searchright/blob/444c5199c0887c0259fe47c3d2545b5c6b877d6d/integration/passports/sourceright-shared-search-core.json)
already define fixture parity and rollback. The passport's Sourceright revision
is older than the current source above and must be reconciled before execution.

Sourceright's current Cargo manifest does not declare `evidence-search-core`.
A producer fixture proof therefore does not establish downstream adoption.
CiteWeft extraction has already occurred; its accepted consumer pins differ
between these products. Do not combine unrelated repins with this migration.

## Options

| Option | Savings and cost | Decision |
| --- | --- | --- |
| Full product merge | May centralize CI, but couples review tooling, citation/export schemas and independent releases | Keep products separate |
| Shared neutral dependency | Removes repeated provider fixes while retaining consumer models | Preferred, producer first and one provider at a time |
| Keep all provider implementations | Lowest initial change; continuing maintenance drift | Temporary fallback while parity is unknown |
| Retire only a duplicated adapter | Smallest cutover after actual consumer parity and rollback | Eligible per provider; never blanket deletion |

The three repositories are public. Source/Search manifests use MIT OR Apache-2.0;
CiteWeft's LICENSE contains MIT while its Cargo manifest declares MIT OR
Apache-2.0 at the inspected revision. Resolve that file/manifest discrepancy
before changing package or redistribution claims; this track does not relicense
it. Retain notices, origin commits and the existing licence of each component. Provider credentials, response
content, datasets and entitlement terms remain separate from code licensing.
No new repository, shared database, runtime service or umbrella package is needed.

## Acceptance and GUI/CLI parity

For each provider compare normalized request/response fields, receipt provenance,
timeouts, cancellation, retries, rate limits, pagination, caching, empty results,
malformed/error responses and classification of unknown or conflicting evidence.
Keep academic CSL, legal citations, uncertainty, rights and sidecar-only writes
intact. Preview/apply authorization and idempotency must not change.

Every owned GUI action must have a supported CLI operation with matching inputs,
selection/configuration, output, state transitions, permissions and errors.
Inventory editor/host commands, views, filters, preferences, diagnostics, export,
approval/rejection, cancellation, history and recovery. Record exact invocations
and actual host-version evidence. An MCP API, library method, test script or
help output alone does not establish CLI parity. External host limitations remain
explicit unresolved actions rather than implied completion.

## Ownership and boundaries

This increment owns the new track and its registry/index links only. No Cargo
dependency, schema, provider implementation, workflow, release or accepted
consumer is changed. Searchright PRs #810, #829, #830 and #843 have existing
owners; recheck their current state and coordinate before touching their paths.
Do not take over producer implementation from this consumer documentation lane.
CiteWeft stays an independent producer. `archive-govt-nz` and donor lanes are
excluded from this work.

CI and release ownership remains in each repository. Producer green checks do
not qualify Sourceright. A later cutover must have exact producer/consumer refs,
current required checks and independent review, with a compatibility switch and
the prior exact dependency/configuration recorded for rollback.
