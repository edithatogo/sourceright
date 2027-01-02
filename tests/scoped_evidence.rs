//! Integration tests for Track 110 scoped evidence-view bindings.

use sourceright::scoped_evidence::{
    AllowedSourceSpan, ObservationState, SCOPED_EVIDENCE_SCHEMA_VERSION, ScopedBindingStatus,
    ScopedEvidenceView, digest_utf8_sha256, recheck_scoped_binding, verify_scoped_binding,
};

#[test]
fn verifies_in_view_utf8_span_and_rejects_out_of_view_or_mismatch() {
    let source = "Intro — permitted evidence snippet. Secret tail outside view.";
    let sha = digest_utf8_sha256(source);
    let permitted_end = source.find(". Secret").expect("marker") + 1;
    let view = ScopedEvidenceView {
        view_id: "view-caw08-a".to_owned(),
        view_digest_sha256: digest_utf8_sha256("view-v1"),
        policy_revision: "pol-v1".to_owned(),
        recipient_scope_ref: "clinician-panel".to_owned(),
        temporal_cutoff: Some("2026-12-31T00:00:00Z".to_owned()),
        allowed_spans: vec![AllowedSourceSpan {
            source_id: "doc-1".to_owned(),
            source_sha256: sha.clone(),
            byte_start: 0,
            byte_end: permitted_end,
        }],
    };

    let ok = verify_scoped_binding(&view, "claim-1", "doc-1", source, 0, permitted_end, None);
    assert_eq!(ok.schema_version, SCOPED_EVIDENCE_SCHEMA_VERSION);
    assert_eq!(ok.status, ScopedBindingStatus::VerifiedInView);
    assert!(!ok.semantic_truth_claimed);
    assert_eq!(
        ok.support_observation.execution_state,
        ObservationState::NotAssessed
    );
    assert!(ok.matched_excerpt.as_deref().unwrap().contains("—"));

    // Out-of-view span rejected even though it exists in source bytes
    let oov = verify_scoped_binding(
        &view,
        "claim-1",
        "doc-1",
        source,
        permitted_end,
        source.len(),
        None,
    );
    assert_eq!(oov.status, ScopedBindingStatus::OutOfViewRejected);
    assert_eq!(oov.matched_excerpt, None);

    // Different source digest rejected
    let altered = format!("{source}!");
    let bad_sha = verify_scoped_binding(&view, "claim-1", "doc-1", &altered, 0, 10, None);
    assert_eq!(bad_sha.status, ScopedBindingStatus::SourceDigestMismatch);

    // Splitting a multi-byte UTF-8 em-dash fails closed
    let dash_pos = source.find('—').expect("dash");
    let bad_utf8 = verify_scoped_binding(&view, "claim-1", "doc-1", source, dash_pos + 1, 20, None);
    assert_eq!(bad_utf8.status, ScopedBindingStatus::SpanOutOfBounds);

    // Post-transform claim edit invalidates binding
    let stale = recheck_scoped_binding(&ok, "claim-1-edited", &view);
    assert_eq!(stale.status, ScopedBindingStatus::StaleAfterTransform);
    assert_eq!(
        stale.support_observation.execution_state,
        ObservationState::Stale
    );

    // Different view_id yields isolated cache key
    let mut view_b = view.clone();
    view_b.view_id = "view-caw08-b".to_owned();
    let other = verify_scoped_binding(&view_b, "claim-1", "doc-1", source, 0, permitted_end, None);
    assert_ne!(ok.cache_key, other.cache_key);
}
