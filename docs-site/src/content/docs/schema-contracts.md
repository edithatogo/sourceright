---
title: Schema contracts
description: Validation rules for the public JSON documents and reports.
---

Schema contracts define the stable JSON surfaces for references, reports, and
workflow artifacts.

- Validate inputs before they are accepted.
- Keep exported JSON deterministic and documented.
- Keep canonical CSL separate from verification, provenance, policy, and
  operational review metadata.

## Current Schemas

- `sourceright.verification.schema.json`: `references.verification.json`
  sidecar records keyed by CSL `id`.
- `sourceright.review-queue.schema.json`: JSONL review queue entries derived
  from the verification sidecar.
- `sourceright.reference-report.schema.json`: `sourceright.reference_report.v1`
  report JSON and MCP resource payloads.
- `sourceright.journal-screening.schema.json`:
  `sourceright.journal_screening.v1` editorial screening output.
- `sourceright.arxiv-submission-fixture.schema.json`: synthetic current and
  legacy arXiv submission-platform fixtures for the journal screening contract.
- `sourceright.submission-requirements.schema.json`: machine-readable
  submission-readiness inventory, evidence gates, blockers, and health target.
- `sourceright.submission-packets.schema.json`: machine-readable submission
  packet index for packet paths, local validation, blockers, and approval gates.
- `sourceright.legal-citation-report.schema.json`: legal citation reports that
  stay separate from CSL JSON.
- `sourceright.provenance-report.schema.json`: legacy v1 linkage graphs.
  `citation_support` and `unsupported_claim` describe detected/missing linkage,
  not assessed semantic support.
- `sourceright.provenance-report.v2.schema.json`: opt-in
  `sourceright.provenance_report.v2` with citation text matches, line proximity
  and explicit `not_assessed` semantic support.
- `sourceright.provenance-revision-input.v1.schema.json`: opt-in local source snapshots and externally attributed observations.
- `sourceright.provenance-revision-report.v1.schema.json`: recomputed observation currency, invalidation reasons and unchanged nested v2 linkage; no entailment or assessor-authenticity verdict.
- `sourceright.export-manifest.schema.json`: export artifact inventories.
- `sourceright.sync-manifest.schema.json`: planned citation-manager sync
  manifests.
- `sourceright.citation-sync.schema.json`: `sourceright.citation_sync.v1`
  preview/apply reports, including suppressed and review-required suggestion
  counts.
- `sourceright.policy.schema.json`: journal or workflow policy inputs for style,
  recency, and integrity checks.
- `sourceright.policy-report.schema.json`: deterministic policy-check report
  output.
- `sourceright.plugin-manifest.schema.json`: plugin manifest metadata,
  contracts, capabilities, fixtures, and safety posture.
- `sourceright.mcp-status.schema.json`: machine-readable readiness output for
  the MCP status surface.
- `sourceright.submission-packets.schema.json`: submission packet inventories
  and live evidence manifests for external submission surfaces.
- `sourceright.live-submission-evidence.schema.json`: live submission evidence
  records for external submission surfaces and their public URLs.
- `sourceright.submission-requirements.schema.json`: submission requirements inventories for external submission surfaces and self-improving control loops.
- `sourceright.interoperability-fixture.schema.json`: fixture inputs for
  differential citation-parser interoperability checks.
- `sourceright.interoperability-report.schema.json`: deterministic reports
  classifying equivalent items and field-level interoperability differences.
- `sourceright.open-publishing-platform-registry.schema.json`: evidence-backed
  registry records for open publishing platform workflow trials.
- `sourceright.scoped-evidence-binding.v1.schema.json`: scoped evidence-view
  bindings with SHA-256 source/view digests and UTF-8 byte spans (Track 110).
- `sourceright.quantitative-cell-provenance.v1.schema.json`: cell-level
  quantitative table estimate, interval, and footnote-caution propagation
  sidecar (Track 111).
