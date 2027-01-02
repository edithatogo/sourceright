//! Scoped evidence-view binding contract for Track 110 (`110-scoped-evidence-consumers`).
//!
//! Preserves legacy v1/v2 `provenance` contracts unchanged. Every scoped check
//! binds exact source SHA-256 digests, allowed UTF-8 byte spans, consumer
//! view/policy revisions, and opaque temporal context without inferring truth or
//! promoting `not_assessed` observations into support findings.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SCOPED_EVIDENCE_SCHEMA_VERSION: &str = "sourceright.scoped_evidence_binding.v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllowedSourceSpan {
    pub source_id: String,
    pub source_sha256: String,
    pub byte_start: usize,
    pub byte_end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopedEvidenceView {
    pub view_id: String,
    pub view_digest_sha256: String,
    pub policy_revision: String,
    pub recipient_scope_ref: String,
    pub temporal_cutoff: Option<String>,
    pub allowed_spans: Vec<AllowedSourceSpan>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservationState {
    NotAssessed,
    Observed,
    Stale,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportObservation {
    pub assessor: String,
    pub method_revision: String,
    pub configuration_revision: String,
    pub source_digest_sha256: String,
    pub claim_digest_sha256: String,
    pub view_digest_sha256: String,
    pub execution_state: ObservationState,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScopedBindingStatus {
    VerifiedInView,
    OutOfViewRejected,
    SourceDigestMismatch,
    SpanOutOfBounds,
    StaleAfterTransform,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopedCacheKey {
    pub view_id: String,
    pub view_digest_sha256: String,
    pub policy_revision: String,
    pub claim_digest_sha256: String,
    pub source_id: String,
    pub source_sha256: String,
    pub byte_start: usize,
    pub byte_end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopedBindingResult {
    pub schema_version: String,
    pub status: ScopedBindingStatus,
    pub cache_key: ScopedCacheKey,
    pub bound_claim_digest_sha256: String,
    pub bound_view_digest_sha256: String,
    pub matched_excerpt: Option<String>,
    pub support_observation: SupportObservation,
    pub semantic_truth_claimed: bool,
    pub diagnostics: Vec<String>,
}

pub fn digest_utf8_sha256(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn default_not_assessed(
    source_digest: &str,
    claim_digest: &str,
    view_digest: &str,
) -> SupportObservation {
    SupportObservation {
        assessor: "sourceright.scoped_evidence".to_owned(),
        method_revision: SCOPED_EVIDENCE_SCHEMA_VERSION.to_owned(),
        configuration_revision: "deterministic-linkage-only".to_owned(),
        source_digest_sha256: source_digest.to_owned(),
        claim_digest_sha256: claim_digest.to_owned(),
        view_digest_sha256: view_digest.to_owned(),
        execution_state: ObservationState::NotAssessed,
        label: None,
    }
}

/// Bind a claim and source span strictly inside a consumer-supplied evidence view.
pub fn verify_scoped_binding(
    view: &ScopedEvidenceView,
    claim_text: &str,
    source_id: &str,
    source_text: &str,
    byte_start: usize,
    byte_end: usize,
    observation: Option<SupportObservation>,
) -> ScopedBindingResult {
    let claim_digest = digest_utf8_sha256(claim_text);
    let actual_source_sha = digest_utf8_sha256(source_text);
    let cache_key = ScopedCacheKey {
        view_id: view.view_id.clone(),
        view_digest_sha256: view.view_digest_sha256.clone(),
        policy_revision: view.policy_revision.clone(),
        claim_digest_sha256: claim_digest.clone(),
        source_id: source_id.to_owned(),
        source_sha256: actual_source_sha.clone(),
        byte_start,
        byte_end,
    };

    let obs = observation.unwrap_or_else(|| {
        default_not_assessed(&actual_source_sha, &claim_digest, &view.view_digest_sha256)
    });

    // Check UTF-8 boundaries and bounds first (fail closed).
    if byte_start > byte_end
        || byte_end > source_text.len()
        || !source_text.is_char_boundary(byte_start)
        || !source_text.is_char_boundary(byte_end)
    {
        return ScopedBindingResult {
            schema_version: SCOPED_EVIDENCE_SCHEMA_VERSION.to_owned(),
            status: ScopedBindingStatus::SpanOutOfBounds,
            cache_key,
            bound_claim_digest_sha256: claim_digest,
            bound_view_digest_sha256: view.view_digest_sha256.clone(),
            matched_excerpt: None,
            support_observation: obs,
            semantic_truth_claimed: false,
            diagnostics: vec![
                "requested span is out of bounds or splits a UTF-8 codepoint".to_owned(),
            ],
        };
    }

    let source_entries: Vec<&AllowedSourceSpan> = view
        .allowed_spans
        .iter()
        .filter(|span| span.source_id == source_id)
        .collect();
    if source_entries.is_empty() {
        return ScopedBindingResult {
            schema_version: SCOPED_EVIDENCE_SCHEMA_VERSION.to_owned(),
            status: ScopedBindingStatus::OutOfViewRejected,
            cache_key,
            bound_claim_digest_sha256: claim_digest,
            bound_view_digest_sha256: view.view_digest_sha256.clone(),
            matched_excerpt: None,
            support_observation: obs,
            semantic_truth_claimed: false,
            diagnostics: vec!["source_id is not permitted in this ScopedEvidenceView".to_owned()],
        };
    }

    let matching_digest: Vec<&AllowedSourceSpan> = source_entries
        .into_iter()
        .filter(|span| span.source_sha256 == actual_source_sha)
        .collect();
    if matching_digest.is_empty() {
        return ScopedBindingResult {
            schema_version: SCOPED_EVIDENCE_SCHEMA_VERSION.to_owned(),
            status: ScopedBindingStatus::SourceDigestMismatch,
            cache_key,
            bound_claim_digest_sha256: claim_digest,
            bound_view_digest_sha256: view.view_digest_sha256.clone(),
            matched_excerpt: None,
            support_observation: obs,
            semantic_truth_claimed: false,
            diagnostics: vec![
                "source bytes SHA-256 does not match any allowed revision in view".to_owned(),
            ],
        };
    }

    let in_view = matching_digest
        .iter()
        .any(|span| span.byte_start <= byte_start && byte_end <= span.byte_end);
    if !in_view {
        return ScopedBindingResult {
            schema_version: SCOPED_EVIDENCE_SCHEMA_VERSION.to_owned(),
            status: ScopedBindingStatus::OutOfViewRejected,
            cache_key,
            bound_claim_digest_sha256: claim_digest,
            bound_view_digest_sha256: view.view_digest_sha256.clone(),
            matched_excerpt: None,
            support_observation: obs,
            semantic_truth_claimed: false,
            diagnostics: vec![
                "requested span extends outside permitted view byte ranges".to_owned(),
            ],
        };
    }

    ScopedBindingResult {
        schema_version: SCOPED_EVIDENCE_SCHEMA_VERSION.to_owned(),
        status: ScopedBindingStatus::VerifiedInView,
        cache_key,
        bound_claim_digest_sha256: claim_digest,
        bound_view_digest_sha256: view.view_digest_sha256.clone(),
        matched_excerpt: Some(source_text[byte_start..byte_end].to_owned()),
        support_observation: obs,
        semantic_truth_claimed: false,
        diagnostics: Vec::new(),
    }
}

/// Recheck a binding after report transformation; invalidates if claim or view changed.
pub fn recheck_scoped_binding(
    prior: &ScopedBindingResult,
    current_claim_text: &str,
    current_view: &ScopedEvidenceView,
) -> ScopedBindingResult {
    let new_claim_digest = digest_utf8_sha256(current_claim_text);
    if new_claim_digest != prior.bound_claim_digest_sha256
        || current_view.view_digest_sha256 != prior.bound_view_digest_sha256
    {
        let mut stale = prior.clone();
        stale.status = ScopedBindingStatus::StaleAfterTransform;
        stale.support_observation.execution_state = ObservationState::Stale;
        stale.diagnostics.push(
            "claim or evidence view digest changed after binding; prior result invalidated"
                .to_owned(),
        );
        return stale;
    }
    prior.clone()
}
