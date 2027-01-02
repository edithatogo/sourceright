//! Offline parity qualification for Track 112 (`112-shared-provider-consolidation`).

use serde_json::json;
use sourceright::csl::CslItem;
use sourceright::providers::{
    AcademicProvider, ProviderResultStatus, crossref_candidate_from_work,
    openalex_candidate_from_work, pubmed_candidate_from_record,
};

fn sample_item() -> CslItem {
    serde_json::from_value(json!({
        "id": "ref-1",
        "type": "article-journal",
        "title": "Determinants of rural digital equity",
        "DOI": "10.1000/test-doi"
    }))
    .expect("canonical csl item")
}

#[test]
fn frozen_public_provider_normalization_matches_offline_contract() {
    let canonical = sample_item();

    let cr = crossref_candidate_from_work(
        "2027-01-02T00:00:00Z",
        &canonical,
        &json!({"DOI": "10.1000/test-doi", "title": ["Determinants of rural digital equity"]}),
    );
    assert_eq!(cr.provider, AcademicProvider::Crossref);
    assert_eq!(cr.status, ProviderResultStatus::Match);

    let cr_bad = crossref_candidate_from_work("2027-01-02T00:00:00Z", &canonical, &json!("bad"));
    assert_eq!(cr_bad.status, ProviderResultStatus::Error);
    assert_eq!(
        cr_bad.errors[0].code,
        "provider.crossref.malformed_response"
    );

    let oa = openalex_candidate_from_work(
        "2027-01-02T00:00:00Z",
        &canonical,
        &json!({"id": "https://openalex.org/W123", "doi": "https://doi.org/10.1000/test-doi", "title": "Determinants of rural digital equity"}),
    );
    assert_eq!(oa.provider, AcademicProvider::OpenAlex);
    assert_eq!(oa.status, ProviderResultStatus::Match);

    let pm = pubmed_candidate_from_record(
        "2027-01-02T00:00:00Z",
        &canonical,
        &json!({"uid": "12345678", "title": "Determinants of rural digital equity", "articleids": [{"idtype": "doi", "value": "10.1000/test-doi"}]}),
    );
    assert_eq!(pm.provider, AcademicProvider::PubMed);
    assert_eq!(pm.status, ProviderResultStatus::Match);
}
