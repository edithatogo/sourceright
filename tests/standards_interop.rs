//! Standards-based interoperability tests across CSL-JSON, org.scholarly.stream,
//! RO-Crate 1.3 / W3C PROV-O, and W3C Web Annotation Data Model.

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use sourceright::csl::{
    SCHOLARLY_STREAM_CONTRACT_ID, SCHOLARLY_STREAM_VERSION, parse_scholarly_stream_csl_json,
};
use sourceright::export::{RO_CRATE_CONTEXT, build_ro_crate_metadata, export_suite};
use sourceright::tabular::{ground_markdown_tables, to_w3c_web_annotations};

fn canonicalize(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut entries: Vec<_> = m.iter().collect();
            entries.sort_by(|(a, _), (b, _)| a.cmp(b));
            let mut out = Map::new();
            for (k, val) in entries {
                out.insert(k.clone(), canonicalize(val));
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(canonicalize).collect()),
        other => other.clone(),
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let d = Sha256::digest(bytes);
    let mut s = String::with_capacity(64);
    for b in d {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn make_event(seq: u64, change: Value) -> Value {
    let canon = serde_json::to_vec(&canonicalize(&change)).expect("canonical change");
    let digest = sha256_hex(&canon);
    let policy_ref = json!({
        "id": "policy-1",
        "schema_id": "urn:policy:v1",
        "digest": { "algorithm": "sha256", "hex": "0".repeat(64) },
        "media_type": "application/json"
    });
    json!({
        "contract_id": SCHOLARLY_STREAM_CONTRACT_ID,
        "version": SCHOLARLY_STREAM_VERSION,
        "stream_id": "test-stream",
        "epoch": "1",
        "sequence": seq.to_string(),
        "event_id": format!("ev-{seq}"),
        "observed_at": "2027-01-02T00:00:00Z",
        "source_revision": policy_ref.clone(),
        "prior_revision": null,
        "rights": {
            "metadata": "redistributable",
            "abstracts": "absent",
            "full_text": "absent",
            "policy": policy_ref
        },
        "canonicalization": "rfc8785",
        "payload_digest": { "algorithm": "sha256", "hex": digest },
        "change": change
    })
}

#[test]
fn parses_scholarly_stream_ndjson_and_fails_closed() {
    let ev1 = make_event(
        1,
        json!({
            "op": "upsert",
            "object": {
                "kind": "publication",
                "key": "pub-1",
                "csl": { "id": "pub-1", "type": "article-journal", "title": "Paper One" },
                "extensions": []
            }
        }),
    );
    let ev2 = make_event(
        2,
        json!({
            "op": "upsert",
            "object": {
                "kind": "publication",
                "key": "pub-2",
                "csl": { "id": "pub-2", "type": "article", "title": "Paper Two" },
                "extensions": []
            }
        }),
    );
    let ev3 = make_event(
        3,
        json!({
            "op": "retract",
            "target": "pub-1",
            "reason": "publisher notice",
            "replacement": null
        }),
    );
    let ev4 = make_event(
        4,
        json!({
            "op": "delete",
            "target": "pub-2",
            "reason": "rights revoked",
            "replacement": null
        }),
    );
    let ndjson = format!("{ev1}\n{ev2}\n{ev3}\n{ev4}\n");
    let doc = parse_scholarly_stream_csl_json(&ndjson).expect("valid stream");
    assert_eq!(doc.items.len(), 1);
    assert_eq!(doc.items[0].id, "pub-1");
    assert!(doc.validate().is_empty());

    // Tampered digest must fail closed
    let mut bad_ev = ev1.clone();
    bad_ev["payload_digest"]["hex"] = json!("f".repeat(64));
    assert!(parse_scholarly_stream_csl_json(&bad_ev.to_string()).is_err());

    // Non-monotonic sequence must fail closed
    let non_mono = format!("{ev1}\n{ev1}\n");
    assert!(parse_scholarly_stream_csl_json(&non_mono).is_err());

    // Build RO-Crate 1.3 + W3C PROV-O metadata for exported artifacts
    let artifacts = export_suite(&doc);
    let csl_sha = sha256_hex(serde_json::to_string(&doc).expect("csl json").as_bytes());
    let crate_json = build_ro_crate_metadata("Standards test bundle", &csl_sha, &artifacts);
    assert_eq!(crate_json["@context"][0], RO_CRATE_CONTEXT);
    let graph = crate_json["@graph"].as_array().expect("@graph array");
    assert!(graph.iter().any(|n| n["@id"] == "ro-crate-metadata.json"));
    assert!(graph.iter().any(|n| n["@id"] == "./"));
    assert!(
        graph
            .iter()
            .any(|n| n["@id"] == "#sourceright-export-activity")
    );
}

#[test]
fn emits_w3c_web_annotations_from_citeweft_tabular() {
    let md =
        "| Area | Rate |\n| --- | --- |\n| North | 12.4% (95% CI 10.0–15.0) * |\n\n* Caution.\n";
    let grounded = ground_markdown_tables(md).expect("grounded markdown");
    let page = to_w3c_web_annotations(&grounded, "urn:sha256:test");
    assert_eq!(page.context, "http://www.w3.org/ns/anno.jsonld");
    assert_eq!(page.kind, "AnnotationPage");
    assert!(!page.items.is_empty());
    for item in &page.items {
        let sel = &item.target.selector;
        assert_eq!(sel.kind, "TextPositionSelector");
        assert_eq!(&md[sel.start..sel.end], sel.exact);
    }
}
