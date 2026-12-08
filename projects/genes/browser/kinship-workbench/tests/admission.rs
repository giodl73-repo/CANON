use genes_kinship_workbench::{evaluate, MAX_REQUEST_BYTES};
use serde_json::{json, Value};

fn run(doc: Value) -> Value {
    raw(&doc.to_string())
}
fn raw(doc: &str) -> Value {
    serde_json::from_str(&evaluate(&json!({"document":doc}).to_string())).unwrap()
}
fn base() -> Value {
    json!({"document_id":"x","subjects":[{"subject_id":"s","label":"Subject","kind":"person"}],
      "relationships":[{"relationship_id":"r","from_subject":"s","to_subject":"s","kind":"ritual_kin","active_under":["sys"]}],
      "inheritance_systems":[{"system_id":"sys","label":"System","kind":"ritual","rules":[{"rule_id":"rule","description":"Supplied","precedence":65535}]}],
      "succession_claims":[{"claim_id":"c","claimant_subject":"s","target_subject":"s","system_id":"sys","status":"recognized","consequence":"Supplied","basis_relationships":["r"]}]})
}

#[test]
fn competing_claims_and_systems_keep_input_order_without_ranking() {
    let mut doc = base();
    let mut other = doc["inheritance_systems"][0].clone();
    other["system_id"] = json!("system:a");
    other["kind"] = json!("adoption");
    other["rules"][0]["precedence"] = json!(0);
    doc["inheritance_systems"]
        .as_array_mut()
        .unwrap()
        .push(other);
    let mut other = doc["succession_claims"][0].clone();
    other["claim_id"] = json!("claim:competing");
    other["status"] = json!("contested");
    doc["succession_claims"].as_array_mut().unwrap().push(other);
    let report = run(doc);
    assert_eq!(report["kind"], "report");
    assert_eq!(report["has_errors"], false);
    assert_eq!(report["declared_systems"][0]["system_id"], "sys");
    assert_eq!(report["declared_systems"][1]["system_id"], "system:a");
    assert_eq!(report["declared_claims"][0]["status"], "recognized");
    assert_eq!(report["declared_claims"][1]["status"], "contested");
    assert!(report.get("winner").is_none());
}

#[test]
fn optional_u16_precedence_is_preserved_and_native_range_errors_stay_errors() {
    let report = run(base());
    assert_eq!(
        report["declared_systems"][0]["rules"][0]["precedence"],
        65535
    );
    let mut doc = base();
    doc["inheritance_systems"][0]["rules"][0]["precedence"] = json!(65536);
    let report = run(doc);
    assert_eq!(report["phase"], "document");
    assert!(report.get("declared_systems").is_none());
}

#[test]
fn native_reference_errors_remain_findings_without_adjudication() {
    let mut doc = base();
    doc["relationships"][0]["to_subject"] = json!("missing");
    doc["succession_claims"][0]["system_id"] = json!("missing");
    doc["succession_claims"][0]["basis_relationships"] = json!(["missing"]);
    let report = run(doc);
    assert_eq!(report["has_errors"], true);
    for code in [
        "unknown_subject_ref",
        "unknown_claim_system",
        "unknown_basis_relationship",
    ] {
        assert!(report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["code"] == code));
    }
}

#[test]
fn native_warning_is_not_an_error_or_source_verification() {
    let report =
        run(json!({"document_id":"x","subjects":[{"subject_id":"s","label":"S","kind":"person"}]}));
    assert_eq!(report["has_errors"], false);
    assert_eq!(report["warnings"], 1);
    assert_eq!(report["findings"][0]["code"], "subject_without_evidence");
}

#[test]
fn ignored_large_integer_keeps_native_ignored_semantics() {
    let report = raw(r#"{"document_id":"x","unvalidated":123456789012345678901234567890}"#);
    assert_eq!(report["findings_json"], "[]");
    assert_eq!(report["ignored_fields"], json!(["unvalidated"]));
}

#[test]
fn transport_document_and_native_parse_failures_stay_distinct() {
    let report: Value =
        serde_json::from_str(&evaluate(&" ".repeat(MAX_REQUEST_BYTES + 1))).unwrap();
    assert_eq!(report["kind"], "refused");
    assert_eq!(raw(&" ".repeat(262145))["kind"], "refused");
    assert_eq!(run(json!({}))["phase"], "document");
    let report: Value = serde_json::from_str(&evaluate(
        &json!({"document":"{}","unexpected":true}).to_string(),
    ))
    .unwrap();
    assert_eq!(report["phase"], "request");
}

#[test]
fn record_and_unicode_identifier_maxima_are_real_boundaries() {
    for field in [
        "subjects",
        "relationships",
        "inheritance_systems",
        "succession_claims",
    ] {
        let mut doc = base();
        let item = doc[field][0].clone();
        doc[field] = json!(vec![item.clone(); 256]);
        assert_eq!(run(doc.clone())["kind"], "report", "{field}");
        doc[field] = json!(vec![item; 257]);
        assert_eq!(run(doc)["kind"], "refused", "{field}");
    }
    let mut doc = base();
    doc["subjects"][0]["subject_id"] = json!("柳".repeat(85) + "x");
    assert_eq!(run(doc.clone())["kind"], "report");
    doc["subjects"][0]["subject_id"] = json!("柳".repeat(86));
    assert_eq!(run(doc)["kind"], "refused");
}

#[test]
fn nested_budgets_accept_maximum_and_refuse_one_more() {
    for (group, field, item, max) in [
        (
            "inheritance_systems",
            "rules",
            json!({"rule_id":"r","description":"x"}),
            1024,
        ),
        ("subjects", "notes", json!("x"), 1024),
        ("relationships", "active_under", json!("sys"), 2048),
        ("succession_claims", "basis_relationships", json!("r"), 2048),
        (
            "subjects",
            "evidence_refs",
            json!({"source_id":"s","path":"p"}),
            4096,
        ),
    ] {
        let mut doc = base();
        doc[group][0][field] = json!(vec![item.clone(); max]);
        assert_eq!(run(doc.clone())["kind"], "report", "{field}");
        doc[group][0][field] = json!(vec![item; max + 1]);
        assert_eq!(run(doc)["kind"], "refused", "{field}");
    }
    let mut doc = base();
    doc["subjects"][0]["notes"] = json!(vec!["x"; 512]);
    doc["relationships"][0]["notes"] = json!(vec!["x"; 512]);
    assert_eq!(run(doc.clone())["kind"], "report");
    doc["relationships"][0]["notes"] = json!(vec!["x"; 513]);
    assert_eq!(run(doc)["kind"], "refused");
}

#[test]
fn ignored_field_path_and_other_string_bounds_do_not_become_native_verdicts() {
    let mut doc = json!({"document_id":"x"});
    for n in 0..1024 {
        doc[format!("extra{n}")] = json!(true);
    }
    assert_eq!(run(doc.clone())["kind"], "report");
    doc["one_more"] = json!(true);
    assert_eq!(run(doc)["kind"], "refused");
    let mut doc = json!({"document_id":"x"});
    doc["x".repeat(4097)] = json!(true);
    assert_eq!(run(doc)["kind"], "refused");
    let mut doc = base();
    doc["subjects"][0]["label"] = json!("x".repeat(16384));
    assert_eq!(run(doc.clone())["kind"], "report");
    doc["subjects"][0]["label"] = json!("x".repeat(16385));
    assert_eq!(run(doc)["kind"], "refused");
}

#[test]
fn whole_report_refusal_exports_neither_partial_findings_nor_partial_claims() {
    let mut doc = base();
    doc["succession_claims"][0]["claim_id"] = json!("\u{1}".repeat(256));
    doc["succession_claims"][0]["basis_relationships"] = json!(vec!["missing"; 2048]);
    let report = run(doc);
    assert_eq!(report["kind"], "refused");
    assert!(report["message"]
        .as_str()
        .unwrap()
        .contains("Report exceeds"));
    assert!(report.get("findings_json").is_none());
    assert!(report.get("declared_claims").is_none());
}
