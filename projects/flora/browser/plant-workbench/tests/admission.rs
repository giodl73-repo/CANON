use flora_plant_workbench::{evaluate, MAX_REQUEST_BYTES};
use serde_json::{json, Value};

fn run(document: Value) -> Value {
    serde_json::from_str(&evaluate(
        &json!({"document":document.to_string()}).to_string(),
    ))
    .unwrap()
}

fn plant() -> Value {
    json!({"plant_id":"plant:x","label":"Example","role":"crop"})
}

#[test]
fn four_native_warnings_remain_warning_only() {
    let report = run(json!({"document_id":"x","plants":[plant()]}));
    assert_eq!(report["kind"], "report");
    assert_eq!(report["has_errors"], false);
    assert_eq!(report["warnings"], 4);
    assert_eq!(report["findings"][0]["code"], "plant_without_habitat");
}

#[test]
fn ignored_large_integer_does_not_require_value_roundtrip() {
    let source = r#"{"document_id":"x","unvalidated":123456789012345678901234567890}"#;
    let report: Value =
        serde_json::from_str(&evaluate(&json!({"document":source}).to_string())).unwrap();
    assert_eq!(report["kind"], "report");
    assert_eq!(report["ignored_fields"], json!(["unvalidated"]));
    assert_eq!(report["findings_json"], "[]");
}

#[test]
fn transport_and_document_byte_limits_are_distinct() {
    let request: Value =
        serde_json::from_str(&evaluate(&" ".repeat(MAX_REQUEST_BYTES + 1))).unwrap();
    assert_eq!(request["kind"], "refused");
    let report: Value = serde_json::from_str(&evaluate(
        &json!({"document":" ".repeat(262145)}).to_string(),
    ))
    .unwrap();
    assert_eq!(report["kind"], "refused");
    assert!(report["message"].as_str().unwrap().contains("Document"));
}

#[test]
fn native_parse_and_invalid_transport_do_not_export_findings() {
    let report = run(json!({}));
    assert_eq!(report["phase"], "document");
    assert!(report.get("findings").is_none());
    let report: Value = serde_json::from_str(&evaluate(
        &json!({"document":"{}","unexpected":true}).to_string(),
    ))
    .unwrap();
    assert_eq!(report["phase"], "request");
}

#[test]
fn plants_and_utf8_identifier_boundaries_precede_native_findings() {
    assert_eq!(
        run(json!({"document_id":"x","plants":vec![plant();256]}))["kind"],
        "report"
    );
    assert_eq!(
        run(json!({"document_id":"x","plants":vec![plant();257]}))["kind"],
        "refused"
    );
    let mut record = plant();
    record["plant_id"] = json!("柳".repeat(85) + "x");
    assert_eq!(
        run(json!({"document_id":"x","plants":[record.clone()]}))["kind"],
        "report"
    );
    record["plant_id"] = json!("柳".repeat(86));
    assert_eq!(
        run(json!({"document_id":"x","plants":[record]}))["kind"],
        "refused"
    );
}

#[test]
fn nested_record_budgets_accept_maximum_and_refuse_one_more() {
    for (field, item, count) in [
        ("habitats", json!({"habitat_id":"h","label":"x"}), 1024),
        (
            "cycles",
            json!({"cycle_id":"b","kind":"planting","description":"x"}),
            1024,
        ),
        (
            "uses_or_threats",
            json!({"use_id":"p","category":"food","downstream_effect":"x"}),
            1024,
        ),
        ("evidence_refs", json!({"source_id":"s","path":"p"}), 4096),
    ] {
        let mut record = plant();
        record[field] = json!(vec![item.clone(); count]);
        assert_eq!(
            run(json!({"document_id":"x","plants":[record.clone()]}))["kind"],
            "report",
            "{field}"
        );
        record[field] = json!(vec![item.clone(); count + 1]);
        assert_eq!(
            run(json!({"document_id":"x","plants":[record]}))["kind"],
            "refused",
            "{field}"
        );
        let mut first = plant();
        first[field] = json!(vec![item.clone(); count / 2]);
        let mut second = first.clone();
        second["plant_id"] = json!("plant:y");
        assert_eq!(
            run(json!({"document_id":"x","plants":[first.clone(),second.clone()]}))["kind"],
            "report",
            "combined {field}"
        );
        second[field] = json!(vec![item; count / 2 + 1]);
        assert_eq!(
            run(json!({"document_id":"x","plants":[first,second]}))["kind"],
            "refused",
            "combined {field}"
        );
    }
}

#[test]
fn ignored_metadata_has_separate_count_and_path_budgets() {
    let mut doc = json!({"document_id":"x"});
    for i in 0..1024 {
        doc[format!("extra{i}")] = json!(true);
    }
    assert_eq!(run(doc.clone())["kind"], "report");
    doc["one_more"] = json!(true);
    assert_eq!(run(doc)["kind"], "refused");
    let mut doc = json!({"document_id":"x"});
    doc["x".repeat(4096)] = json!(true);
    assert_eq!(run(doc)["kind"], "report");
    let mut doc = json!({"document_id":"x"});
    doc["x".repeat(4097)] = json!(true);
    assert_eq!(run(doc)["kind"], "refused");
}

#[test]
fn full_report_cap_returns_no_partial_findings() {
    let mut record = plant();
    record["plant_id"] = json!("\u{1}".repeat(256));
    record["habitats"] = json!(vec![json!({"habitat_id":"","label":""}); 1024]);
    let report = run(json!({"document_id":"x","plants":[record]}));
    assert_eq!(report["kind"], "refused");
    assert!(report["message"]
        .as_str()
        .unwrap()
        .contains("Report exceeds"));
    assert!(report.get("findings_json").is_none());
}
