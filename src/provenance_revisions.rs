//! Currency checks for externally supplied, source-bound observations.
//!
//! This module does not assess entailment, authenticate an assessor or authorize
//! a source view. It recomputes review eligibility from the caller's complete
//! local snapshot, keeping citation linkage separate from semantic observations.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::provenance::{ProvenanceReportV2, extract_claims, provenance_v2_from_parts};
use crate::reconcile::extract_citation_occurrences_bounded;

pub const REVISION_INPUT_SCHEMA_VERSION: &str = "sourceright.provenance_revision_input.v1";
pub const REVISION_REPORT_SCHEMA_VERSION: &str = "sourceright.provenance_revision_report.v1";
pub const MAX_REVISION_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_REVISION_MANUSCRIPT_BYTES: usize = 64 * 1024;
pub const MAX_REVISION_LINKAGE_COMPARISONS: usize = 100_000;
pub const MAX_REVISION_CITATION_OCCURRENCES: usize = 1024;
pub const MAX_REVISION_CITATION_TEXT_BYTES: usize = 1024 * 1024;

/// Half-open offsets in the exact source UTF-8 bytes, without normalization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByteSpan {
    pub start: u64,
    pub end: u64,
}

/// Caller-declared immutable view and policy references, not credentials.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssessmentScope {
    pub view_id: String,
    pub view_revision: String,
    pub policy_revision: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceState {
    Active,
    Withdrawn,
}

/// Current local source bytes and the caller-declared allowed evidence spans.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSnapshot {
    pub source_id: String,
    pub text: String,
    pub state: SourceState,
    pub allowed_spans: Vec<ByteSpan>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceSpan {
    pub source_id: String,
    pub source_sha256: String,
    pub span: ByteSpan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservationVerdict {
    Supported,
    Contradicted,
    InsufficientEvidence,
    NotAssessed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Completed,
    Unavailable,
    Error,
}

/// A retained external assessment. Every evidence premise is required (AND).
/// Distinct records are alternatives, not evidence of statistical independence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportObservation {
    pub observation_id: String,
    pub manuscript_sha256: String,
    pub claim_id: String,
    pub claim_sha256: String,
    pub scope: AssessmentScope,
    pub assessor_id: String,
    pub method_revision: String,
    pub configuration_revision: String,
    pub execution: ExecutionStatus,
    pub verdict: ObservationVerdict,
    pub evidence: Vec<EvidenceSpan>,
}

/// A complete current snapshot; retained observations may refer to old revisions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevisionInput {
    pub schema_version: String,
    pub scope: AssessmentScope,
    pub sources: Vec<SourceSnapshot>,
    pub observations: Vec<SupportObservation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRevisionSummary {
    pub source_id: String,
    pub source_sha256: String,
    pub state: SourceState,
    pub allowed_spans: Vec<ByteSpan>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvalidationCode {
    ManuscriptChanged,
    ClaimMissing,
    ClaimChanged,
    ViewChanged,
    PolicyChanged,
    ExecutionNotCompleted,
    NoEvidence,
    SourceMissing,
    SourceWithdrawn,
    SourceChanged,
    InvalidSpan,
    SpanOutsideView,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservationInvalidation {
    pub code: InvalidationCode,
    pub source_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservationEvaluation {
    pub observation: SupportObservation,
    /// All declared revision/span premises match; this is not an admission verdict.
    pub current_for_review: bool,
    pub invalidations: Vec<ObservationInvalidation>,
}

/// Attributed observation IDs, never a Sourceright verdict on claim truth.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimObservations {
    pub claim_id: String,
    pub claim_sha256: String,
    pub supporting_observations: Vec<String>,
    pub contradicting_observations: Vec<String>,
    pub insufficient_evidence_observations: Vec<String>,
    pub has_conflicting_assessments: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevisionReport {
    pub schema_version: String,
    pub manuscript_sha256: String,
    pub scope: AssessmentScope,
    /// The unchanged v2 linkage report; semantic support remains not_assessed.
    pub linkage: ProvenanceReportV2,
    pub source_revisions: Vec<SourceRevisionSummary>,
    pub claims: Vec<ClaimObservations>,
    pub observations: Vec<ObservationEvaluation>,
}

/// Errors deliberately omit input values, source text and parser excerpts.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RevisionError {
    #[error("revision input exceeds the documented size or count bound")]
    LimitExceeded,
    #[error("revision input has an unsupported schema version")]
    UnsupportedVersion,
    #[error("revision input has an empty, oversized or invalid identifier")]
    InvalidIdentifier,
    #[error("revision input requires lowercase 64-character SHA-256 digests")]
    InvalidDigest,
    #[error("revision input has duplicate source or observation identifiers")]
    DuplicateIdentifier,
    #[error("revision input has an invalid allowed source span")]
    InvalidAllowedSpan,
    #[error("revision input is not valid JSON for this contract")]
    InvalidJson,
    #[error("revision input or manuscript could not be read as local UTF-8 text")]
    ReadFailed,
}

/// SHA-256 over exact UTF-8 bytes; no case folding or newline normalization.
pub fn text_sha256(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Read bounded local files. There is no provider lookup, network fallback or write.
pub fn report_from_paths(
    manuscript_path: &Path,
    input_path: &Path,
) -> Result<RevisionReport, RevisionError> {
    let text = read_bounded(manuscript_path, MAX_REVISION_MANUSCRIPT_BYTES)?;
    let json = read_bounded(input_path, MAX_REVISION_INPUT_BYTES)?;
    let input = serde_json::from_str(&json).map_err(|_| RevisionError::InvalidJson)?;
    analyze_provenance_revisions(&text, &input)
}

/// Recompute all current observations, including explanations for unchanged results.
pub fn analyze_provenance_revisions(
    text: &str,
    input: &RevisionInput,
) -> Result<RevisionReport, RevisionError> {
    validate_input(text, input)?;
    // Bound citation expansion before copying command text, including when there
    // are no claims. Reuse these exact parsed parts; do not extract again in v2.
    let claims = extract_claims(text);
    let citations = extract_citation_occurrences_bounded(
        text,
        MAX_REVISION_CITATION_OCCURRENCES,
        MAX_REVISION_CITATION_TEXT_BYTES,
    )
    .ok_or(RevisionError::LimitExceeded)?;
    if claims
        .len()
        .checked_mul(citations.len())
        .is_none_or(|count| count > MAX_REVISION_LINKAGE_COMPARISONS)
    {
        return Err(RevisionError::LimitExceeded);
    }
    let manuscript_sha256 = text_sha256(text);
    let linkage = provenance_v2_from_parts(claims, &citations);
    let mut claims: BTreeMap<_, _> = linkage
        .graph
        .claims
        .iter()
        .map(|claim| {
            (
                claim.id.clone(),
                ClaimObservations {
                    claim_id: claim.id.clone(),
                    claim_sha256: text_sha256(&claim.text),
                    supporting_observations: Vec::new(),
                    contradicting_observations: Vec::new(),
                    insufficient_evidence_observations: Vec::new(),
                    has_conflicting_assessments: false,
                },
            )
        })
        .collect();
    let sources: BTreeMap<_, _> = input
        .sources
        .iter()
        .map(|source| {
            (
                source.source_id.as_str(),
                (source, text_sha256(&source.text)),
            )
        })
        .collect();
    let mut observations = Vec::with_capacity(input.observations.len());

    // ponytail: bounded full snapshots avoid stale incremental explanation caches;
    // add an event store only if a measured consumer needs historical persistence.
    for observation in &input.observations {
        let mut invalidations = BTreeSet::new();
        let mut invalidate = |code, source_id: Option<&str>| {
            invalidations.insert(ObservationInvalidation {
                code,
                source_id: source_id.map(str::to_owned),
            });
        };
        if observation.manuscript_sha256 != manuscript_sha256 {
            invalidate(InvalidationCode::ManuscriptChanged, None);
        }
        match claims.get(&observation.claim_id) {
            None => invalidate(InvalidationCode::ClaimMissing, None),
            Some(claim) if claim.claim_sha256 != observation.claim_sha256 => {
                invalidate(InvalidationCode::ClaimChanged, None);
            }
            _ => {}
        }
        if observation.scope.view_id != input.scope.view_id
            || observation.scope.view_revision != input.scope.view_revision
        {
            invalidate(InvalidationCode::ViewChanged, None);
        }
        if observation.scope.policy_revision != input.scope.policy_revision {
            invalidate(InvalidationCode::PolicyChanged, None);
        }
        if observation.execution != ExecutionStatus::Completed {
            invalidate(InvalidationCode::ExecutionNotCompleted, None);
        }
        if observation.evidence.is_empty() && observation.verdict != ObservationVerdict::NotAssessed
        {
            invalidate(InvalidationCode::NoEvidence, None);
        }
        for evidence in &observation.evidence {
            let source_id = Some(evidence.source_id.as_str());
            let Some((source, digest)) = sources.get(evidence.source_id.as_str()) else {
                invalidate(InvalidationCode::SourceMissing, source_id);
                continue;
            };
            if source.state == SourceState::Withdrawn {
                invalidate(InvalidationCode::SourceWithdrawn, source_id);
            }
            if digest != &evidence.source_sha256 {
                invalidate(InvalidationCode::SourceChanged, source_id);
                // The old span belongs to old bytes, not to this replacement.
                continue;
            }
            if !valid_span(&source.text, &evidence.span) {
                invalidate(InvalidationCode::InvalidSpan, source_id);
            } else if !source.allowed_spans.iter().any(|allowed| {
                allowed.start <= evidence.span.start && evidence.span.end <= allowed.end
            }) {
                invalidate(InvalidationCode::SpanOutsideView, source_id);
            }
        }
        let current_for_review = invalidations.is_empty();
        if current_for_review {
            // The earlier claim lookup must have succeeded for this branch.
            if let Some(claim) = claims.get_mut(&observation.claim_id) {
                let ids = match observation.verdict {
                    ObservationVerdict::Supported => Some(&mut claim.supporting_observations),
                    ObservationVerdict::Contradicted => Some(&mut claim.contradicting_observations),
                    ObservationVerdict::InsufficientEvidence => {
                        Some(&mut claim.insufficient_evidence_observations)
                    }
                    ObservationVerdict::NotAssessed => None,
                };
                if let Some(ids) = ids {
                    ids.push(observation.observation_id.clone());
                }
            }
        }
        observations.push(ObservationEvaluation {
            observation: observation.clone(),
            current_for_review,
            invalidations: invalidations.into_iter().collect(),
        });
    }
    observations.sort_by(|left, right| {
        left.observation
            .observation_id
            .cmp(&right.observation.observation_id)
    });
    for claim in claims.values_mut() {
        claim.supporting_observations.sort();
        claim.contradicting_observations.sort();
        claim.insufficient_evidence_observations.sort();
        claim.has_conflicting_assessments = !claim.supporting_observations.is_empty()
            && !claim.contradicting_observations.is_empty();
    }
    Ok(RevisionReport {
        schema_version: REVISION_REPORT_SCHEMA_VERSION.to_owned(),
        manuscript_sha256,
        scope: input.scope.clone(),
        linkage,
        source_revisions: sources
            .values()
            .map(|(source, digest)| SourceRevisionSummary {
                source_id: source.source_id.clone(),
                source_sha256: digest.clone(),
                state: source.state,
                allowed_spans: source.allowed_spans.clone(),
            })
            .collect(),
        claims: claims.into_values().collect(),
        observations,
    })
}

fn validate_input(text: &str, input: &RevisionInput) -> Result<(), RevisionError> {
    if text.len() > MAX_REVISION_MANUSCRIPT_BYTES
        || input.sources.len() > 1024
        || input.observations.len() > 4096
    {
        return Err(RevisionError::LimitExceeded);
    }
    if input.schema_version != REVISION_INPUT_SCHEMA_VERSION {
        return Err(RevisionError::UnsupportedVersion);
    }
    validate_scope(&input.scope)?;
    let mut source_ids = BTreeSet::new();
    let mut total_source_bytes = 0usize;
    for source in &input.sources {
        validate_identifier(&source.source_id)?;
        if !source_ids.insert(&source.source_id) {
            return Err(RevisionError::DuplicateIdentifier);
        }
        total_source_bytes = total_source_bytes
            .checked_add(source.text.len())
            .ok_or(RevisionError::LimitExceeded)?;
        if total_source_bytes > 8 * 1024 * 1024 || source.allowed_spans.len() > 64 {
            return Err(RevisionError::LimitExceeded);
        }
        if source
            .allowed_spans
            .iter()
            .any(|span| !valid_span(&source.text, span))
        {
            return Err(RevisionError::InvalidAllowedSpan);
        }
    }
    let mut observation_ids = BTreeSet::new();
    for observation in &input.observations {
        for id in [
            &observation.observation_id,
            &observation.claim_id,
            &observation.assessor_id,
            &observation.method_revision,
            &observation.configuration_revision,
        ] {
            validate_identifier(id)?;
        }
        if !observation_ids.insert(&observation.observation_id) {
            return Err(RevisionError::DuplicateIdentifier);
        }
        validate_scope(&observation.scope)?;
        validate_digest(&observation.manuscript_sha256)?;
        validate_digest(&observation.claim_sha256)?;
        if observation.evidence.len() > 64 {
            return Err(RevisionError::LimitExceeded);
        }
        for evidence in &observation.evidence {
            validate_identifier(&evidence.source_id)?;
            validate_digest(&evidence.source_sha256)?;
        }
    }
    Ok(())
}

fn validate_scope(scope: &AssessmentScope) -> Result<(), RevisionError> {
    for id in [&scope.view_id, &scope.view_revision, &scope.policy_revision] {
        validate_identifier(id)?;
    }
    Ok(())
}

fn validate_identifier(value: &str) -> Result<(), RevisionError> {
    if value.trim().is_empty() || value.len() > 256 || value.chars().any(char::is_control) {
        Err(RevisionError::InvalidIdentifier)
    } else {
        Ok(())
    }
}

fn validate_digest(value: &str) -> Result<(), RevisionError> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        Err(RevisionError::InvalidDigest)
    } else {
        Ok(())
    }
}

fn valid_span(text: &str, span: &ByteSpan) -> bool {
    let (Ok(start), Ok(end)) = (usize::try_from(span.start), usize::try_from(span.end)) else {
        return false;
    };
    start < end && text.get(start..end).is_some()
}

fn read_bounded(path: &Path, limit: usize) -> Result<String, RevisionError> {
    let mut text = String::new();
    File::open(path)
        .map_err(|_| RevisionError::ReadFailed)?
        .take(limit as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|_| RevisionError::ReadFailed)?;
    if text.len() > limit {
        return Err(RevisionError::LimitExceeded);
    }
    Ok(text)
}
