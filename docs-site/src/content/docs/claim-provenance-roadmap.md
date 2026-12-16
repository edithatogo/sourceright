---
title: Claim and provenance roadmap
description: Citation linkage contracts, version selection and unassessed semantic support.
---

# Claim And Provenance Layer

The default provenance analyzer detects citation linkage in document text.
The opt-in revision report also checks supplied source bytes and the currency of
external observations. Neither operation assesses whether a source entails a claim.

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
remain unimplemented. Track 110 still owns downstream consumer authorization,
assessor qualification and operational adoption. The snapshot operation below
checks declared view membership; it does not decide who may access a source.
Canonical CSL data remains separate from provenance reports.

## Source revision observations

Select the additive snapshot contract explicitly:

```sh
sourceright provenance --revisions examples/provenance-revisions/snapshot.json examples/provenance-revisions/manuscript.txt
```

The Rust API is `provenance_revisions::analyze_provenance_revisions`; its bounded
file adapter is `report_from_paths`. The existing MCP tool accepts
`{"path":"manuscript.txt","schema_version":"revisions-v1","revision_input_path":"snapshot.json"}`.
The input must have `schema_version: sourceright.provenance_revision_input.v1`.
The result is `sourceright.provenance_revision_report.v1`. The existing v1/v2
tool selections, CLI defaults and read-only resource contracts are unchanged.
`revision_input_path` with any other tool version is an error.

Supply the complete current source snapshot and retain any old observations you
want explained. A source has a caller-owned ID, exact local text, active/withdrawn
state and an explicit list of allowed byte spans. The operation hashes the
actual supplied UTF-8 bytes; it performs no newline or Unicode normalization.
Ranges are half-open `[start, end)`, must be nonempty and on UTF-8 boundaries,
and must fit entirely inside one declared allowed span. An empty allowlist
permits no evidence. Source IDs are separate from citation occurrence IDs such
as `source-0001`; no bibliography identity or exact attachment is inferred.

Each external observation records an observation ID, exact manuscript and claim
SHA-256, claim ID, view/policy revisions, assessor ID, method/configuration
revisions, execution status, verdict and source digest/spans. All of an
observation's evidence premises are required. Different observations are
alternative records; their count does not establish statistical independence
or calibrated confidence. Generate a report with no observations to inspect the
current claim/source digests before constructing an observation. Claim IDs still
use the existing segmentation heuristic, so the manuscript and claim hashes
must also match; an ordinal ID alone cannot carry an old assessment forward.
`claim_sha256` hashes the existing extracted `ClaimNode.text`: a trimmed
sentence fragment without its terminating period. It does not identify a raw
original sentence span. `manuscript_sha256` binds the complete original UTF-8
bytes, including whitespace, final newlines and CRLF sequences.

| Output | Interpretation |
| --- | --- |
| `linkage` | The existing v2 citation text/proximity report, with `semantic_support: not_assessed`. It remains separate from external assessments. |
| `source_revisions` | Computed source hashes, declared state and allowed spans. Source snapshot bodies are omitted; extracted manuscript claim text remains in `linkage`. |
| `observations[].current_for_review` | All declared revision/span premises match and execution completed. This does not authenticate the assessor, authorize the view or prove entailment. |
| `observations[].invalidations` | Explicit stale/missing/withdrawn source, edited manuscript/claim, changed view/policy, invalid/disallowed span, missing evidence or unavailable execution reasons. The supplied observation record is retained. |
| Per-claim observation ID lists | The current external `supported`, `contradicted` and `insufficient_evidence` records. Empty lists mean no such current assessment, never that the claim is false. |
| `has_conflicting_assessments` | Both supported and contradicted current records exist for this exact claim/view. Both remain visible for review. |

Every call recomputes all records and explanation lists. Withdrawing one of two
sources removes only observations that require it; withdrawing the last leaves
no current supporting observation. Replacing source bytes invalidates the old
digest even when the source ID stays the same. A newly available source or late
assessment appears in the next report even if another support already existed.
The synthetic example retains withdrawn `assessment-a` and current
`assessment-b`. Retraction alone is not a contradiction of a claim.

The caller supplies the authoritative current source list and immutable
view/policy references, changing the relevant revision when that scope changes.
The operation only checks those declared references and allowed spans; it does
not authenticate identities or prove that all relevant evidence was supplied.
It has no event store, historical source archive, cache, network fallback, model
execution or file writes. Keep input snapshots/old source bytes in the consumer's
existing audit store if durable history is required.

Limits: 64 KiB manuscript; 1,024 intermediate citation occurrences and 1 MiB
total extracted citation-surface bytes; 100,000 claim-by-citation comparisons
before constructing the linkage graph; 16 MiB JSON file; 1,024 sources with 8 MiB total
source text; 4,096 observations; 64 evidence/allowed spans per record; identifiers
at most 256 UTF-8 bytes. Unknown fields/versions, malformed digests, duplicate
IDs and malformed allowlists fail closed. Oversized or invalid input produces
an error without echoing source content. Unsupported/unavailable execution and
`not_assessed` records never become a support or contradiction finding.

Citation expansion is checked before copying a multi-key command, even when
the document contains no extracted claims. The budget includes intermediate
styles later discarded by identifier dominance. The bounded citations feed the
shared v2 graph directly; there is no second unbounded extraction. These limits
apply to the new revision profile; the legacy v1/v2 entry points are unchanged.
