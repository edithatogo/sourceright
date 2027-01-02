//! Integration tests for Track 111 quantitative table-cell and claim provenance.

use sourceright::quantitative::{
    QUANTITATIVE_SIDECAR_SCHEMA_VERSION, QuantitativeClaimInput, QuantitativeMatchStatus,
    verify_csv_quantitative_claim, verify_html_quantitative_claim,
    verify_markdown_quantitative_claim,
};
use sourceright::scoped_evidence::digest_utf8_sha256;

#[test]
fn verifies_exact_rounded_mismatch_hash_and_unpropagated_footnotes() {
    let md = "\
| Group | Prevalence |
| --- | --- |
| Regional | 14.2% (95% CI 12.1–16.5) * |
| Remote | <LOQ |

* High RSE (>25%); interpret with caution.
";
    let sha = digest_utf8_sha256(md);

    // Missing caution footnote must be flagged
    let unprop = QuantitativeClaimInput {
        claim_id: "c1".to_owned(),
        document_or_sheet_id: "tbl-1".to_owned(),
        expected_source_sha256: sha.clone(),
        table_index: 0,
        row_index: 1,
        col_index: 1,
        cited_point_value: Some(14.2),
        cited_lower: Some(12.1),
        cited_upper: Some(16.5),
        rounding_tolerance: 0.0,
        carried_footnote_symbols: vec![],
        carries_caution_flag: false,
    };
    let r1 = verify_markdown_quantitative_claim(&unprop, md).expect("md verify");
    assert_eq!(r1.schema_version, QUANTITATIVE_SIDECAR_SCHEMA_VERSION);
    assert_eq!(
        r1.status,
        QuantitativeMatchStatus::FootnoteCautionUnpropagated
    );
    assert!(r1.footnote_check.high_rse_detected);
    assert!(!r1.causal_validity_claimed);

    // Propagated footnote verifies exact
    let mut prop = unprop.clone();
    prop.carried_footnote_symbols = vec!["*".to_owned()];
    prop.carries_caution_flag = true;
    let r2 = verify_markdown_quantitative_claim(&prop, md).expect("md verify");
    assert_eq!(r2.status, QuantitativeMatchStatus::VerifiedExact);

    // Tolerance-bounded rounding verifies rounded
    let mut rounded = prop.clone();
    rounded.cited_point_value = Some(14.0);
    rounded.rounding_tolerance = 0.25;
    let r3 = verify_markdown_quantitative_claim(&rounded, md).expect("md verify");
    assert_eq!(r3.status, QuantitativeMatchStatus::VerifiedRounded);

    // Wrong cell / transposed value rejected
    let mut wrong = prop.clone();
    wrong.cited_point_value = Some(99.9);
    let r4 = verify_markdown_quantitative_claim(&wrong, md).expect("md verify");
    assert_eq!(r4.status, QuantitativeMatchStatus::Mismatch);

    // Wrong source SHA rejected
    let mut bad_sha = prop;
    bad_sha.expected_source_sha256 = "0".repeat(64);
    let r5 = verify_markdown_quantitative_claim(&bad_sha, md).expect("md verify");
    assert_eq!(r5.status, QuantitativeMatchStatus::SourceHashMismatch);

    // HTML & CSV helpers work identically
    let html = "<table><tr><th>Area</th><th>Rate</th></tr><tr><td>N</td><td>5.5</td></tr></table>";
    let hclaim = QuantitativeClaimInput {
        claim_id: "h1".to_owned(),
        document_or_sheet_id: "html-1".to_owned(),
        expected_source_sha256: digest_utf8_sha256(html),
        table_index: 0,
        row_index: 1,
        col_index: 1,
        cited_point_value: Some(5.5),
        cited_lower: None,
        cited_upper: None,
        rounding_tolerance: 0.0,
        carried_footnote_symbols: vec![],
        carries_caution_flag: false,
    };
    assert_eq!(
        verify_html_quantitative_claim(&hclaim, html)
            .expect("html")
            .status,
        QuantitativeMatchStatus::VerifiedExact
    );

    let csv = "Area,Rate\nN,7.2\n";
    let cclaim = QuantitativeClaimInput {
        claim_id: "csv1".to_owned(),
        document_or_sheet_id: "csv-1".to_owned(),
        expected_source_sha256: digest_utf8_sha256(csv),
        table_index: 0,
        row_index: 1,
        col_index: 1,
        cited_point_value: Some(7.2),
        cited_lower: None,
        cited_upper: None,
        rounding_tolerance: 0.0,
        carried_footnote_symbols: vec![],
        carries_caution_flag: false,
    };
    assert_eq!(
        verify_csv_quantitative_claim(&cclaim, csv)
            .expect("csv")
            .status,
        QuantitativeMatchStatus::VerifiedExact
    );
}
