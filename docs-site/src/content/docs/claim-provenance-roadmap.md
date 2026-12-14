---
title: Claim and provenance roadmap
description: Citation linkage contracts, version selection and unassessed semantic support.
---

# Claim And Provenance Layer

The provenance analyzer detects citation linkage in document text. It does not
read the cited source or assess whether the source supports a claim.

## Report versions

`sourceright provenance <document-text.txt>` retains the existing v1 JSON shape
and behavior for compatibility. The legacy `citation_support` label means a
citation surface matched the claim text or was detected on the same line.
`unsupported_claim` means no such link was detected. Neither label is a semantic
judgment. Consumers must not treat those labels as evidence for or against a
claim.

Use `sourceright provenance --v2 <document-text.txt>` for the explicit
`sourceright.provenance_report.v2` contract. The Rust entry point is
`analyze_claim_source_provenance_v2`.

| V2 field | Meaning |
| --- | --- |
| `citation_relation: citation_text_match` | A detected citation surface occurs in the claim text on the same line. This text match does not prove exact attachment or reference identity. |
| `citation_relation: line_proximity` | A citation is elsewhere on the same line. The claim receives a `proximity_only` issue if it has no citation text match. |
| `semantic_support: not_assessed` | No source-content assessment was performed. This is explicit on the report and every link, including when the report has no links. |
| `no_detected_citation` | No citation was detected on that claim's line. This does not mean the claim is false or contradicted. |

V2 does not link identical citation surfaces across different lines. Claim
segmentation still uses the existing period/line heuristic and four-word minimum;
claim spans remain coarse line references. Citation surface text alone cannot
identify which occurrence belongs to which claim when a line repeats it.

## MCP selection

`provenance.analyze_claim_sources` defaults to v1. Send
`{"path":"document-text.txt","schema_version":"v2"}` to opt into v2, or use
`schema_version=v2` in the `sourceright://reports/claim-source-provenance` resource
query alongside `path`. Explicit `v1` remains available. Unknown versions and
non-string tool versions return an invalid-parameters error rather than falling
back silently.

## Remaining work

Quote and paraphrase verification, source-quality scoring and semantic grading
remain unimplemented. Track 110 still owns exact source revisions, byte spans,
permitted evidence-view bindings and separately attributed support observations.
The v2 linkage report does not implement those checks or call a model. Canonical
CSL data remains separate from provenance reports.
