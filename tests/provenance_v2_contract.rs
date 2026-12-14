use std::process::Command;

use serde_json::{Value, json};
use sourceright::{
    CitationRelation, PROVENANCE_REPORT_V2_SCHEMA_VERSION, ProvenanceIssueTypeV2,
    ProvenanceReportV2, SemanticSupportStatus, analyze_claim_source_provenance,
    analyze_claim_source_provenance_v2,
};

const TEXT: &str = "The first claim has no citation. Another claim has a citation (Smith, 2024).";

#[test]
fn legacy_shape_and_labels_remain_unchanged() {
    let report = serde_json::to_value(analyze_claim_source_provenance(TEXT)).unwrap();
    assert_eq!(
        report,
        json!({
            "graph": {
                "claims": [
                    {"id": "claim-0001", "text": "The first claim has no citation", "span": "line:1"},
                    {"id": "claim-0002", "text": "Another claim has a citation (Smith, 2024)", "span": "line:1"}
                ],
                "sources": [
                    {"id": "source-0001", "citation_text": "(Smith, 2024)", "span": "line:1:63-75"}
                ],
                "links": [
                    {"claim_id": "claim-0001", "source_id": "source-0001", "link_type": "citation_support"},
                    {"claim_id": "claim-0002", "source_id": "source-0001", "link_type": "citation_support"}
                ]
            },
            "issues": []
        })
    );
}

#[test]
fn v2_keeps_text_match_proximity_and_semantic_support_separate() {
    let report = analyze_claim_source_provenance_v2(TEXT);
    assert_eq!(report.schema_version, PROVENANCE_REPORT_V2_SCHEMA_VERSION);
    assert_eq!(report.semantic_support, SemanticSupportStatus::NotAssessed);
    assert_eq!(report.graph.links.len(), 2);
    assert_eq!(
        report.graph.links[0].citation_relation,
        CitationRelation::LineProximity
    );
    assert_eq!(
        report.graph.links[1].citation_relation,
        CitationRelation::CitationTextMatch
    );
    assert!(
        report
            .graph
            .links
            .iter()
            .all(|link| { link.semantic_support == SemanticSupportStatus::NotAssessed })
    );
    assert_eq!(report.issues.len(), 1);
    assert_eq!(
        report.issues[0].issue_type,
        ProvenanceIssueTypeV2::ProximityOnly
    );
    assert_eq!(report.issues[0].claim_id, "claim-0001");

    let value = serde_json::to_value(&report).unwrap();
    assert_eq!(
        serde_json::from_value::<ProvenanceReportV2>(value.clone()).unwrap(),
        report
    );
    let mut invented_support = value;
    invented_support["graph"]["links"][0]["semantic_support"] = json!("supported");
    assert!(serde_json::from_value::<ProvenanceReportV2>(invented_support).is_err());
}

#[test]
fn v2_missing_or_repeated_citations_do_not_establish_support() {
    let absent = analyze_claim_source_provenance_v2("A quoted 'claim' requires careful review.");
    assert!(absent.graph.links.is_empty());
    assert_eq!(absent.semantic_support, SemanticSupportStatus::NotAssessed);
    assert_eq!(
        absent.issues[0].issue_type,
        ProvenanceIssueTypeV2::NoDetectedCitation
    );
    assert_eq!(
        absent.issues[1].issue_type,
        ProvenanceIssueTypeV2::QuoteWithoutCitation
    );

    let repeated = analyze_claim_source_provenance_v2(
        "The first sentence cites (Smith, 2024).\nThe second sentence cites (Smith, 2024).",
    );
    assert_eq!(repeated.graph.links.len(), 2);
    assert_eq!(repeated.graph.links[0].source_id, "source-0001");
    assert_eq!(repeated.graph.links[1].source_id, "source-0002");

    let empty = analyze_claim_source_provenance_v2("");
    assert!(empty.graph.claims.is_empty());
    assert_eq!(empty.semantic_support, SemanticSupportStatus::NotAssessed);
}

#[test]
fn cli_defaults_to_v1_and_requires_explicit_v2_opt_in() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("manuscript.txt");
    std::fs::write(&path, TEXT).unwrap();
    for v2 in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_sourceright"));
        command.arg("provenance");
        if v2 {
            command.arg("--v2");
        }
        let output = command.arg(&path).output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let actual: Value = serde_json::from_slice(&output.stdout).unwrap();
        let expected = if v2 {
            serde_json::to_value(analyze_claim_source_provenance_v2(TEXT)).unwrap()
        } else {
            serde_json::to_value(analyze_claim_source_provenance(TEXT)).unwrap()
        };
        assert_eq!(actual, expected);
    }
    let output = Command::new(env!("CARGO_BIN_EXE_sourceright"))
        .args(["provenance", "--v3"])
        .arg(&path)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}
