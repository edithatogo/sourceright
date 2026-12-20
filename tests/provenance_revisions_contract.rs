use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use sourceright::provenance_revisions::*;

const TEXT: &str = "This synthetic claim contains several words (Smith, 2024).";

fn source(id: &str, text: &str) -> SourceSnapshot {
    SourceSnapshot {
        source_id: id.into(),
        text: text.into(),
        state: SourceState::Active,
        allowed_spans: vec![ByteSpan {
            start: 0,
            end: text.len() as u64,
        }],
    }
}

fn observation(id: &str, input: &RevisionInput, source: &SourceSnapshot) -> SupportObservation {
    SupportObservation {
        observation_id: id.into(),
        manuscript_sha256: text_sha256(TEXT),
        claim_id: "claim-0001".into(),
        claim_sha256: text_sha256(TEXT.trim_end_matches('.')),
        scope: input.scope.clone(),
        assessor_id: "synthetic-assessor".into(),
        method_revision: "method:1".into(),
        configuration_revision: "config:1".into(),
        execution: ExecutionStatus::Completed,
        verdict: ObservationVerdict::Supported,
        evidence: vec![EvidenceSpan {
            source_id: source.source_id.clone(),
            source_sha256: text_sha256(&source.text),
            span: source.allowed_spans[0].clone(),
        }],
    }
}

fn fixture() -> RevisionInput {
    let mut input = RevisionInput {
        schema_version: REVISION_INPUT_SCHEMA_VERSION.into(),
        scope: AssessmentScope {
            view_id: "synthetic-view".into(),
            view_revision: "view:1".into(),
            policy_revision: "policy:1".into(),
        },
        sources: vec![
            source("a", "Café\r\nsource body A."),
            source("b", "Source body B."),
        ],
        observations: vec![],
    };
    input.observations = vec![
        observation("obs-a", &input, &input.sources[0]),
        observation("obs-b", &input, &input.sources[1]),
    ];
    input
}

fn report(input: &RevisionInput) -> RevisionReport {
    analyze_provenance_revisions(TEXT, input).unwrap()
}

fn codes(report: &RevisionReport, observation_id: &str) -> Vec<InvalidationCode> {
    report
        .observations
        .iter()
        .find(|item| item.observation.observation_id == observation_id)
        .unwrap()
        .invalidations
        .iter()
        .map(|reason| reason.code)
        .collect()
}

#[test]
fn alternative_supports_survive_one_withdrawal_but_not_the_last() {
    let mut input = fixture();
    assert_eq!(
        report(&input).claims[0].supporting_observations,
        ["obs-a", "obs-b"]
    );
    input.sources[0].state = SourceState::Withdrawn;
    let one = report(&input);
    assert_eq!(one.claims[0].supporting_observations, ["obs-b"]);
    assert_eq!(codes(&one, "obs-a"), [InvalidationCode::SourceWithdrawn]);
    assert_eq!(one.observations[0].observation, input.observations[0]);
    input.sources[1].state = SourceState::Withdrawn;
    let none = report(&input);
    assert!(none.claims[0].supporting_observations.is_empty());
    assert!(none.claims[0].contradicting_observations.is_empty());
    assert!(!none.claims[0].has_conflicting_assessments);
    assert_eq!(none.observations.len(), 2);
}

#[test]
fn all_premises_are_required_with_overlapping_alternative_observations() {
    let mut input = fixture();
    let mut joint = input.observations[0].clone();
    joint.observation_id = "obs-a-and-b".into();
    joint
        .evidence
        .push(input.observations[1].evidence[0].clone());
    input.observations.push(joint);
    input.sources[1].state = SourceState::Withdrawn;
    let actual = report(&input);
    assert_eq!(actual.claims[0].supporting_observations, ["obs-a"]);
    assert_eq!(
        codes(&actual, "obs-a-and-b"),
        [InvalidationCode::SourceWithdrawn]
    );
}

#[test]
fn changed_bytes_invalidate_old_observation_and_new_revision_can_be_assessed() {
    let mut input = fixture();
    input.sources[0] = source("a", "Replacement bytes, with the same source identity.");
    let changed = report(&input);
    assert_eq!(changed.claims[0].supporting_observations, ["obs-b"]);
    assert_eq!(codes(&changed, "obs-a"), [InvalidationCode::SourceChanged]);
    let replacement = observation("obs-a-revised", &input, &input.sources[0]);
    input.observations.push(replacement);
    let revised = report(&input);
    assert_eq!(
        revised.claims[0].supporting_observations,
        ["obs-a-revised", "obs-b"]
    );
    assert_eq!(revised.observations.len(), 3);
    assert_eq!(codes(&revised, "obs-a"), [InvalidationCode::SourceChanged]);
}

#[test]
fn late_support_updates_explanations_even_when_support_presence_is_unchanged() {
    let mut input = fixture();
    input.observations.pop();
    assert_eq!(report(&input).claims[0].supporting_observations, ["obs-a"]);
    input
        .observations
        .push(observation("obs-b-late", &input, &input.sources[1]));
    let actual = report(&input);
    assert_eq!(
        actual.claims[0].supporting_observations,
        ["obs-a", "obs-b-late"]
    );
    assert!(
        actual
            .observations
            .iter()
            .all(|item| item.current_for_review)
    );
}

#[test]
fn source_addition_rechecks_pending_observations_but_does_not_invent_them() {
    let mut input = fixture();
    let absent = input.sources.pop().unwrap();
    let before = report(&input);
    assert_eq!(codes(&before, "obs-b"), [InvalidationCode::SourceMissing]);
    input.sources.push(absent);
    assert_eq!(
        report(&input).claims[0].supporting_observations,
        ["obs-a", "obs-b"]
    );
    input
        .sources
        .push(source("c", "Additional source without an assessment."));
    let after = report(&input);
    assert_eq!(after.claims[0].supporting_observations, ["obs-a", "obs-b"]);
    assert_eq!(after.source_revisions.len(), 3);
}

#[test]
fn changed_manuscript_claim_view_and_policy_cannot_reuse_old_assessments() {
    let mut input = fixture();
    let edited = TEXT.replace("synthetic", "edited");
    let actual = analyze_provenance_revisions(&edited, &input).unwrap();
    assert_eq!(
        codes(&actual, "obs-a"),
        [
            InvalidationCode::ManuscriptChanged,
            InvalidationCode::ClaimChanged
        ]
    );
    assert!(actual.claims[0].supporting_observations.is_empty());
    let absent = analyze_provenance_revisions("", &input).unwrap();
    assert_eq!(
        codes(&absent, "obs-a"),
        [
            InvalidationCode::ManuscriptChanged,
            InvalidationCode::ClaimMissing
        ]
    );
    input.scope.view_revision = "view:2".into();
    input.scope.policy_revision = "policy:2".into();
    let actual = report(&input);
    assert_eq!(
        codes(&actual, "obs-a"),
        [
            InvalidationCode::ViewChanged,
            InvalidationCode::PolicyChanged
        ]
    );
    assert!(actual.claims[0].supporting_observations.is_empty());
}

#[test]
fn explicitly_opposed_current_observations_are_preserved_for_review() {
    let mut input = fixture();
    input.observations[1].verdict = ObservationVerdict::Contradicted;
    let actual = report(&input);
    assert_eq!(actual.claims[0].supporting_observations, ["obs-a"]);
    assert_eq!(actual.claims[0].contradicting_observations, ["obs-b"]);
    assert!(actual.claims[0].has_conflicting_assessments);
    input.observations[1].scope.view_id = "different-view".into();
    assert!(!report(&input).claims[0].has_conflicting_assessments);
    input.observations[1].scope = input.scope.clone();
    input.observations[1].execution = ExecutionStatus::Unavailable;
    let unavailable = report(&input);
    assert!(!unavailable.claims[0].has_conflicting_assessments);
    assert_eq!(
        codes(&unavailable, "obs-b"),
        [InvalidationCode::ExecutionNotCompleted]
    );
    assert_eq!(
        unavailable.observations[1].observation.verdict,
        ObservationVerdict::Contradicted
    );
}

#[test]
fn exact_utf8_crlf_ranges_are_required_and_overflow_does_not_panic() {
    let mut input = fixture();
    let valid = ByteSpan {
        start: 0,
        end: "Café\r\n".len() as u64,
    };
    input.sources[0].allowed_spans = vec![valid.clone()];
    input.observations[0].evidence[0].span = valid;
    assert!(report(&input).observations[0].current_for_review);
    for invalid in [
        ByteSpan { start: 3, end: 4 },
        ByteSpan { start: 5, end: 4 },
        ByteSpan {
            start: 0,
            end: u64::MAX,
        },
        ByteSpan {
            start: u64::MAX,
            end: u64::MAX,
        },
        ByteSpan { start: 0, end: 0 },
    ] {
        input.observations[0].evidence[0].span = invalid;
        assert_eq!(
            codes(&report(&input), "obs-a"),
            [InvalidationCode::InvalidSpan]
        );
    }
    input.observations[0].evidence[0].span = ByteSpan { start: 7, end: 13 };
    assert_eq!(
        codes(&report(&input), "obs-a"),
        [InvalidationCode::SpanOutsideView]
    );
    input.sources[0].allowed_spans[0].end = 4;
    assert_eq!(
        analyze_provenance_revisions(TEXT, &input),
        Err(RevisionError::InvalidAllowedSpan)
    );
}

#[test]
fn malformed_duplicate_and_unbounded_inputs_fail_closed() {
    let mut input = fixture();
    let mut conflicting = input.observations[0].clone();
    conflicting.verdict = ObservationVerdict::Contradicted;
    input.observations.push(conflicting);
    assert_eq!(
        analyze_provenance_revisions(TEXT, &input),
        Err(RevisionError::DuplicateIdentifier)
    );
    input.observations.pop();
    input
        .sources
        .push(source("a", "Conflicting duplicate source."));
    assert_eq!(
        analyze_provenance_revisions(TEXT, &input),
        Err(RevisionError::DuplicateIdentifier)
    );
    input.sources.pop();
    input.observations[0].claim_sha256 = "not-a-digest".into();
    assert_eq!(
        analyze_provenance_revisions(TEXT, &input),
        Err(RevisionError::InvalidDigest)
    );
    input = fixture();
    input.scope.view_id.clear();
    assert_eq!(
        analyze_provenance_revisions(TEXT, &input),
        Err(RevisionError::InvalidIdentifier)
    );
    input = fixture();
    input.schema_version.push_str(".unknown");
    assert_eq!(
        analyze_provenance_revisions(TEXT, &input),
        Err(RevisionError::UnsupportedVersion)
    );
    input = fixture();
    assert_eq!(
        analyze_provenance_revisions(&"x".repeat(MAX_REVISION_MANUSCRIPT_BYTES + 1), &input),
        Err(RevisionError::LimitExceeded)
    );
    input.observations = vec![input.observations[0].clone(); 4097];
    assert_eq!(
        analyze_provenance_revisions(TEXT, &input),
        Err(RevisionError::LimitExceeded)
    );
}

#[test]
fn a_short_dense_manuscript_cannot_allocate_unbounded_proximity_links() {
    let text = "A claim has four words (Smith, 2024). ".repeat(400);
    assert!(text.len() < MAX_REVISION_MANUSCRIPT_BYTES);
    assert_eq!(
        analyze_provenance_revisions(&text, &fixture()),
        Err(RevisionError::LimitExceeded)
    );
}

#[test]
fn latex_expansion_is_bounded_before_copies_even_without_any_claims() {
    // About 2 KiB of input would copy over 1 MiB of full citation commands.
    // Keep the fixture small even if the guard regresses; no large allocation test.
    let text = format!("\\cite{{{}a}}", "a,".repeat(1000));
    assert!(text.len() < 2100);
    assert_eq!(
        analyze_provenance_revisions(&text, &fixture()),
        Err(RevisionError::LimitExceeded)
    );

    let small = "A claim cites several works \\cite*[see][p. 4]{alpha, beta,alpha}.";
    let actual = analyze_provenance_revisions(small, &fixture()).unwrap();
    assert_eq!(
        actual.linkage,
        sourceright::analyze_claim_source_provenance_v2(small)
    );
    assert_eq!(actual.linkage.graph.sources.len(), 3);
}

#[test]
fn missing_assessment_and_missing_evidence_never_become_positive_or_negative_facts() {
    let mut input = fixture();
    input.observations[0].evidence.clear();
    input.observations[1].verdict = ObservationVerdict::NotAssessed;
    input.observations[1].evidence.clear();
    let actual = report(&input);
    assert_eq!(codes(&actual, "obs-a"), [InvalidationCode::NoEvidence]);
    assert!(actual.claims[0].supporting_observations.is_empty());
    assert!(actual.claims[0].contradicting_observations.is_empty());
    assert!(
        actual.claims[0]
            .insufficient_evidence_observations
            .is_empty()
    );
    assert!(actual.observations[1].current_for_review);
    input.observations[1].verdict = ObservationVerdict::InsufficientEvidence;
    input.observations[1].evidence = fixture().observations[1].evidence.clone();
    assert_eq!(
        report(&input).claims[0].insufficient_evidence_observations,
        ["obs-b"]
    );
}

#[test]
fn linkage_remains_unassessed_and_reports_do_not_emit_source_bodies() {
    let mut input = fixture();
    let actual = report(&input);
    assert_eq!(
        actual.linkage,
        sourceright::analyze_claim_source_provenance_v2(TEXT)
    );
    let json = serde_json::to_string(&actual).unwrap();
    for source in &input.sources {
        assert!(!json.contains(&serde_json::to_string(&source.text).unwrap()));
    }
    let roundtrip: RevisionReport = serde_json::from_str(&json).unwrap();
    assert_eq!(roundtrip, actual);
    input.sources.reverse();
    input.observations.reverse();
    assert_eq!(report(&input), actual);
}

fn mcp(arguments: Value) -> Value {
    let mut process = Command::new(env!("CARGO_BIN_EXE_sourceright"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = process.stdin.take().unwrap();
    writeln!(
        stdin,
        "{}",
        json!({"jsonrpc":"2.0", "id":1, "method":"initialize"})
    )
    .unwrap();
    writeln!(
        stdin,
        "{}",
        json!({"jsonrpc":"2.0", "id":2, "method":"tools/call", "params": {
            "name":"provenance.analyze_claim_sources", "arguments": arguments
        }})
    )
    .unwrap();
    drop(stdin);
    let output = process.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|message| message["id"] == 2)
        .unwrap()
}

#[test]
fn cli_and_mcp_use_the_same_snapshot_evaluator_and_explicit_opt_in() {
    let dir = tempfile::tempdir().unwrap();
    let manuscript = dir.path().join("manuscript.txt");
    let snapshot = dir.path().join("snapshot.json");
    std::fs::write(&manuscript, TEXT).unwrap();
    let mut input = fixture();
    for withdrawn in [false, true] {
        if withdrawn {
            input.sources[0].state = SourceState::Withdrawn;
        }
        std::fs::write(&snapshot, serde_json::to_vec(&input).unwrap()).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_sourceright"))
            .args(["provenance", "--revisions"])
            .arg(&snapshot)
            .arg(&manuscript)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let expected = serde_json::to_value(report(&input)).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&output.stdout).unwrap(),
            expected
        );
        let response = mcp(
            json!({"path": manuscript, "schema_version": "revisions-v1", "revision_input_path": snapshot}),
        );
        assert_eq!(
            serde_json::from_str::<Value>(
                response["result"]["content"][0]["text"].as_str().unwrap()
            )
            .unwrap(),
            expected
        );
    }
    for arguments in [
        json!({"path": manuscript, "schema_version": "revisions-v1"}),
        json!({"path": manuscript, "schema_version": "v2", "revision_input_path": snapshot}),
        json!({"path": manuscript, "schema_version": "revisions-v1", "revision_input_path": 42}),
    ] {
        assert_eq!(mcp(arguments)["error"]["code"], -32602);
    }
}

#[test]
fn unknown_fields_and_invalid_json_are_rejected_without_echoing_content() {
    let dir = tempfile::tempdir().unwrap();
    let manuscript = dir.path().join("manuscript.txt");
    let snapshot = dir.path().join("snapshot.json");
    std::fs::write(&manuscript, TEXT).unwrap();
    let mut input = serde_json::to_value(fixture()).unwrap();
    input["observations"][0]["verdict"] = json!("PRIVATE_SOURCE_CANARY");
    let mut unknown_field = serde_json::to_value(fixture()).unwrap();
    unknown_field["sources"][0]["PRIVATE_SOURCE_CANARY"] = json!(true);
    for invalid in [input, unknown_field, json!({"PRIVATE_SOURCE_CANARY": true})] {
        std::fs::write(&snapshot, serde_json::to_vec(&invalid).unwrap()).unwrap();
        let response = mcp(
            json!({"path": manuscript, "schema_version": "revisions-v1", "revision_input_path": snapshot}),
        );
        assert_eq!(response["error"]["code"], -32602);
        assert!(!response.to_string().contains("PRIVATE_SOURCE_CANARY"));
        let output = Command::new(env!("CARGO_BIN_EXE_sourceright"))
            .args(["provenance", "--revisions"])
            .arg(&snapshot)
            .arg(&manuscript)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&output.stderr).contains("PRIVATE_SOURCE_CANARY"));
    }
}
