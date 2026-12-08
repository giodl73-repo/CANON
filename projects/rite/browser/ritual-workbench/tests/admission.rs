use rite_ritual_workbench::evaluate;
use serde_json::{json, Value};
fn report(doc: &Value) -> Value {
    serde_json::from_str(&evaluate(&json!({"document":doc.to_string()}).to_string())).unwrap()
}
fn seed() -> Value {
    json!({"document_id":"demo","rites":[{"rite_id":"r","label":"Supplied","kind":"oath","obligations":[{"obligation_id":"o","category":"required_action","description":"Supplied action"}],"evidence_refs":[{"source_id":"s","path":"inert"}]}]})
}
fn items() -> Vec<(&'static str, Value, usize)> {
    vec![
        (
            "obligations",
            json!({"obligation_id":"o","category":"required_action","description":"x"}),
            1024,
        ),
        ("taboos", json!({"taboo_id":"t","boundary":"x"}), 1024),
        ("sacred_places", json!({"place_id":"p","label":"x"}), 1024),
        (
            "calendar_events",
            json!({"event_id":"e","timing":"x","activates":"x"}),
            1024,
        ),
        ("evidence_refs", json!({"source_id":"s","path":"x"}), 4096),
    ]
}
#[test]
fn complete_original_validator_and_unchecked_semantics() {
    let mut d = seed();
    d["rites"][0]["calendar_events"] =
        json!([{"event_id":"e","timing":"not a date","activates":"missing:target"}]);
    d["rites"][0]["sacred_places"] = json!([{"place_id":"p","label":"x","access_note":null}]);
    let r = report(&d);
    assert_eq!(r["kind"], "report");
    assert_eq!(r["errors"], 0);
    assert_eq!(r["warnings"], 0);
    assert_eq!(r["calendar_events"], 1);
    assert_eq!(r["sacred_places"], 1);
}
#[test]
fn native_warnings_errors_and_exact_finding_strings() {
    let mut d = seed();
    d["rites"][0]["obligations"] = json!([]);
    d["rites"][0]["evidence_refs"] = json!([]);
    let r = report(&d);
    assert_eq!(r["warnings"], 2);
    assert_eq!(r["errors"], 0);
    assert_eq!(r["has_errors"], false);
    let duplicate = d["rites"][0].clone();
    d["rites"].as_array_mut().unwrap().push(duplicate);
    let r = report(&d);
    assert_eq!(r["errors"], 1);
    assert_eq!(r["has_errors"], true);
    let native: rite_core::RiteDocument = serde_json::from_value(d).unwrap();
    assert_eq!(
        r["findings_json"],
        serde_json::to_string_pretty(&rite_core::validate_document(&native)).unwrap()
    );
}
#[test]
fn metadata_large_integer_retains_native_ignored_semantics() {
    let raw = format!(
        "{{\"document\":{}}}",
        serde_json::to_string(&format!(
            "{{\"document_id\":\"x\",\"unknown\":{}}}",
            "9".repeat(1000)
        ))
        .unwrap()
    );
    let r: Value = serde_json::from_str(&evaluate(&raw)).unwrap();
    assert_eq!(r["kind"], "report");
    assert_eq!(r["ignored_fields"], json!(["unknown"]));
}
#[test]
fn transport_parse_trailing_and_byte_admission() {
    for request in ["{}", "null", r#"{"document":"{}","extra":1}"#] {
        let r: Value = serde_json::from_str(&evaluate(request)).unwrap();
        assert_eq!(r["phase"], "request");
    }
    for raw in [
        "{}",
        "null",
        "\u{feff}{\"document_id\":\"x\"}",
        "{\"document_id\":\"x\"} false",
    ] {
        let r: Value =
            serde_json::from_str(&evaluate(&json!({"document":raw}).to_string())).unwrap();
        assert_eq!(r["kind"], "error");
        assert_eq!(r["phase"], "document");
        assert!(r["native_error_debug"].is_string());
    }
    let r: Value = serde_json::from_str(&evaluate(&"x".repeat(1048577))).unwrap();
    assert_eq!(r["kind"], "refused");
    let r: Value = serde_json::from_str(&evaluate(
        &json!({"document":"x".repeat(262145)}).to_string(),
    ))
    .unwrap();
    assert_eq!(r["kind"], "refused");
}
#[test]
fn record_maximum_and_identifier_utf8_boundaries() {
    let mut d = seed();
    d["rites"] = Value::Array(vec![d["rites"][0].clone(); 256]);
    assert_eq!(report(&d)["kind"], "report");
    d["rites"]
        .as_array_mut()
        .unwrap()
        .push(json!({"rite_id":"x","label":"x","kind":"oath"}));
    assert_eq!(report(&d)["kind"], "refused");
    let mut d = seed();
    d["document_id"] = json!("界".repeat(85));
    assert_eq!(report(&d)["kind"], "report");
    d["document_id"] = json!("界".repeat(86));
    assert_eq!(report(&d)["kind"], "refused");
}
#[test]
fn nested_maxima_one_over_and_global_aggregation() {
    for (field, item, limit) in items() {
        let mut d = seed();
        d["rites"][0][field] = Value::Array(vec![item.clone(); limit]);
        assert_eq!(report(&d)["kind"], "report", "{field}");
        d["rites"][0][field]
            .as_array_mut()
            .unwrap()
            .push(item.clone());
        assert_eq!(report(&d)["kind"], "refused", "{field}");
        d["rites"][0][field] = Value::Array(vec![item; limit / 2 + 1]);
        let second = d["rites"][0].clone();
        d["rites"].as_array_mut().unwrap().push(second);
        assert_eq!(report(&d)["kind"], "refused", "global {field}");
    }
}
#[test]
fn scalar_and_ignored_metadata_limits() {
    let mut d = seed();
    d["rites"][0]["label"] = json!("x".repeat(16384));
    assert_eq!(report(&d)["kind"], "report");
    d["rites"][0]["label"] = json!("x".repeat(16385));
    assert_eq!(report(&d)["kind"], "refused");
    let mut d = seed();
    for i in 0..1024 {
        d[format!("unknown{i}")] = json!(true);
    }
    assert_eq!(report(&d)["kind"], "report");
    d["one_over"] = json!(true);
    assert_eq!(report(&d)["kind"], "refused");
    let mut d = seed();
    d["x".repeat(4096)] = json!(true);
    assert_eq!(report(&d)["kind"], "report");
    d["x".repeat(4097)] = json!(true);
    assert_eq!(report(&d)["kind"], "refused");
}
#[test]
fn whole_report_refusal_exports_no_partial_findings() {
    let mut d = seed();
    d["rites"][0]["rite_id"] = json!("\u{1}".repeat(256));
    d["rites"][0]["obligations"] = Value::Array(vec![
        json!({"obligation_id":"","category":"required_action","description":""});
        1024
    ]);
    let r = report(&d);
    assert_eq!(r["kind"], "refused");
    assert_eq!(r["message"], "Report exceeds 2 MiB");
    assert!(r.get("findings").is_none());
    assert!(r.get("findings_json").is_none());
}
