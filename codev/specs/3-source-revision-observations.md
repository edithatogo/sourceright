# Source revision observation currency

Extend Track 110 with an explicit local-only snapshot operation. Reuse the
current v2 citation graph and existing sha2/serde dependencies. Do not change
v1/v2 wire shapes or defaults, canonical CSL, providers, or assessor behavior.

`provenance --revisions <snapshot.json> <manuscript.txt>` and the existing
read-only MCP tool with `schema_version: revisions-v1` and `revision_input_path`
return `sourceright.provenance_revision_report.v1`. The input version is
`sourceright.provenance_revision_input.v1`; unknown fields/versions fail closed.

Current source text is hashed as exact UTF-8 bytes. Each retained external
observation binds a manuscript digest, extracted claim ID and text digest,
declared view/policy revisions, assessor/method/configuration revisions and one
or more source digest/byte-span premises. Source IDs belong to the caller and
are not the citation occurrence IDs in the linkage graph. Sources specify their
currently allowed UTF-8 byte spans and active/withdrawn state. The caller owns
authorization and the meaning/authenticity of these identifiers.

The claim digest covers the existing extracted `ClaimNode.text` (trimmed sentence
fragment without the terminating period), not a raw original sentence span.
The manuscript digest covers complete original bytes including whitespace/CRLF.

All premises of one observation must remain current (AND); multiple observations
are alternatives (OR), not statistically independent evidence. Recompute every observation and explanation
from the complete snapshot. Retain stale records with explicit reasons. The
absence of current supporting observations is unknown support, never a negative
fact. Matching hashes only establish byte/revision currency and declared span
membership; they do not authenticate an assessor, prove entailment or admit an
inference backend. The unchanged nested v2 report still says not_assessed.

Bound input sizes/counts and the reused linkage graph to 100,000 claim-by-citation
comparisons before constructing links; reject duplicate IDs, malformed digests and schemas.
Bound extraction first to 1,024 intermediate citation occurrences and 1 MiB of
copied citation-surface bytes, precharging multi-key LaTeX/numeric expansions
before cloning. Reuse one grammar and pass parsed parts directly to the v2
builder; zero extracted claims must not bypass the extraction budget.
Invalid, overflowing, disallowed or non-UTF-8-boundary evidence spans cannot
qualify. Do not fetch sources, execute a model, write files, or echo source text
in validation errors/output source summaries. No event store or cache is added.
