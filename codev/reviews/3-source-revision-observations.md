# Source revision observation currency review

Implemented the additive snapshot evaluator through the existing provenance CLI
and read-only MCP tool. It reuses v2 citation extraction, existing sha2/serde and
stdlib ordered collections. No dependency, lockfile, provider pin, default v1/v2
output, canonical CSL or inference backend changed. The new report checks
currency for review; it does not perform semantic inference or authenticate
caller-supplied assessments.

## Qualification

| Command/check | Local result |
| --- | --- |
| `cargo +1.94.1 fmt --all -- --check` | Passed. |
| `cargo +1.94.1 clippy --locked --offline --all-targets -- -D warnings` | Passed. |
| `cargo +1.94.1 test --locked --offline` | 409 passed, zero failed, one existing ignored Zotero live smoke requiring explicit credentials. |
| `cargo +1.94.1 check --locked --offline` | Passed. |
| New input/report JSON Schema against synthetic input and actual CLI output | Passed, including expected withdrawn A/current B outcome. |
| Three checked-in MCP server cards against runtime | Passed; existing full-suite discovery/contract checks also passed. |
| Public documentation parity and `git diff --check` | Passed; pre-existing schema-page editorial differences retained. |

Fifteen new contract tests and two shared-extractor boundary tests cover overlapping AND/OR premises, first/last source
withdrawal, same-ID source replacement, late observations, source addition,
manuscript/claim/view/policy changes, conflicting assessments, unavailable
execution, unknown/insufficient states, UTF-8/CRLF and malformed/overflowing
spans, duplicate IDs, bounded inputs, source-body/error redaction and actual
CLI/MCP behavior. The four existing v1/v2 contract tests passed unchanged.

Independent parent review of the evaluator, callers and cases found no blocker.
Review requested explicit documentation that the claim hash covers extracted
`ClaimNode.text`, while the manuscript hash covers original bytes; both public
pages and the spec now say this. Multiple observations are alternatives, not
statistically independent evidence.

Self-review found that byte limits alone did not bound v2's claim/citation
cross-product. The new operation now caps it at 100,000 comparisons before
constructing links, reusing both existing extractors. A dense input below the manuscript byte limit
is rejected; legacy v1/v2 behavior is untouched. This is a deliberate bounded
snapshot profile, not a general large-document graph service.

Independent allocation review then found a second risk before that graph guard:
the existing LaTeX extractor clones a complete command for every key. The shared
extractor now accepts an optional budget, precharging cumulative occurrence
count and surface bytes before LaTeX/numeric expansion. The revision profile
permits 1,024 intermediate occurrences / 1 MiB extracted surface text, including
zero-claim documents, and passes those already bounded parts into the shared v2
builder. Legacy entry points use the same grammar without the new limits.
A compact approximately 2 KiB fixture is refused without exercising a large
allocation. Boundary tests cover refusal before group emission, cumulative
budgets and intermediate styles subsequently discarded by identifier dominance.
Independent re-review of the exact correction confirmed that reservation precedes
cloning on all three extraction paths and that the revision route performs no
unbounded re-extraction. It found no remaining concrete blocker in this bounded
source review; the reviewer did not execute a large allocation case.

During draft validation, JSON reserialization of the evidence ledger collapsed
pre-existing duplicate keys outside this track and triggered its existing arXiv
policy test. The original ledger was restored byte-for-byte outside the Track
110 value, that value was replaced in isolation, and the full suite then passed.
No unrelated ledger content was removed or repaired.

## Scope and remaining gates

Base is `50116ffbdcb3e4f6ee461714932176afc2be62f1`. Fresh repository inspection
confirmed CiteWeft, Sourceright and CiteLattice unarchived. Sourceright PR #162
owns Track 112 and top-level Conductor indexes, and PR #105 owns its separate
StandardFlow integration; neither overlaps this runtime change. CiteLattice
PR #37 owns replay behavior and is untouched. Central coordination is
[repository-standards #451](https://github.com/edithatogo/repository-standards/issues/451).

The caller supplies current sources, immutable view/policy references and
assessor/method/configuration identities. Matching declared bytes/spans does not
prove identity, entailment, authorization or complete retrieval. The consumer
must retain old snapshots/source bytes for durable history. No event store,
cache, semantic model, remote fallback, write operation or consumer admission is
added. The broader Track 110 requirements remain open.

Exact published-head ordinary CI and receiving integration remain required.
Local checks are synthetic fixture qualification, not deployment evidence.
