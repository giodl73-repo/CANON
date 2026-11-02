use canon_identity_workbench::{evaluate, MAX_REQUEST_BYTES};
use serde_json::{json, Value};

fn evaluate_document(value: Value) -> Value {
    serde_json::from_str(&evaluate(
        &json!({"document":value.to_string()}).to_string(),
    ))
    .unwrap()
}

fn entity(id: &str) -> Value {
    json!({"canon_id":id,"kind":"concept","label":"Example"})
}

#[test]
fn warning_only_remains_no_native_errors() {
    let report =
        evaluate_document(json!({"document_id":"example","entities":[entity("concept:x")]}));
    assert_eq!(report["kind"], "report");
    assert_eq!(report["has_errors"], false);
    assert_eq!(report["warnings"], 1);
    assert_eq!(report["findings"][0]["code"], "entity_without_evidence");
}

#[test]
fn ignored_metadata_is_disclosed_without_becoming_a_native_error() {
    let report =
        evaluate_document(json!({"document_id":"example","unvalidated":{"claim":"supplied"}}));
    assert_eq!(report["has_errors"], false);
    assert_eq!(report["ignored_fields"], json!(["unvalidated"]));
    assert_eq!(report["findings_json"], "[]");
}

#[test]
fn transport_and_document_byte_bounds_are_distinct() {
    assert_eq!(
        serde_json::from_str::<Value>(&evaluate(&" ".repeat(MAX_REQUEST_BYTES + 1))).unwrap()
            ["kind"],
        "refused"
    );
    let report: Value = serde_json::from_str(&evaluate(
        &json!({"document":" ".repeat(262_145)}).to_string(),
    ))
    .unwrap();
    assert_eq!(report["kind"], "refused");
    assert!(report["message"].as_str().unwrap().contains("Document"));
}

#[test]
fn native_parse_error_and_unknown_request_field_are_not_findings() {
    let parse: Value =
        serde_json::from_str(&evaluate(&json!({"document":"{}"}).to_string())).unwrap();
    assert_eq!(parse["phase"], "document");
    assert!(parse.get("findings").is_none());
    let request: Value = serde_json::from_str(&evaluate(
        &json!({"document":"{}","unexpected":true}).to_string(),
    ))
    .unwrap();
    assert_eq!(request["phase"], "request");
}

#[test]
fn entity_count_and_identifier_bytes_are_bounded_before_validation() {
    assert_eq!(
        evaluate_document(json!({"document_id":"x","entities":vec![entity("x");257]}))["kind"],
        "refused"
    );
    assert_eq!(
        evaluate_document(json!({"document_id":"x","entities":[entity(&"x".repeat(257))]}))["kind"],
        "refused"
    );
}

#[test]
fn aliases_notes_participants_and_evidence_are_bounded() {
    let mut e = entity("concept:x");
    e["aliases"] = json!(vec![json!({"value":"x","scope":"exact"}); 1025]);
    assert_eq!(
        evaluate_document(json!({"document_id":"x","entities":[e]}))["kind"],
        "refused"
    );
    let mut e = entity("concept:x");
    e["notes"] = json!(vec!["x"; 1025]);
    assert_eq!(
        evaluate_document(json!({"document_id":"x","entities":[e]}))["kind"],
        "refused"
    );
    let mut e = entity("concept:x");
    e["evidence_refs"] = json!(vec![json!({"source_id":"s","path":"p"}); 4097]);
    assert_eq!(
        evaluate_document(json!({"document_id":"x","entities":[e]}))["kind"],
        "refused"
    );
    let event = json!({"event_id":"e","title":"t","event_kind":"project_decision","consequence":"c","participants":vec!["missing";2049]});
    assert_eq!(
        evaluate_document(json!({"document_id":"x","events":[event]}))["kind"],
        "refused"
    );
}

#[test]
fn unknown_metadata_count_is_a_browser_limit_not_a_native_verdict() {
    let mut doc = json!({"document_id":"x"});
    for i in 0..1025 {
        doc[format!("extra{i}")] = json!(true);
    }
    let report = evaluate_document(doc);
    assert_eq!(report["kind"], "refused");
    assert!(report.get("has_errors").is_none());
}

#[test]
fn oversized_findings_produce_no_partial_transcript() {
    let event = json!({"event_id":"\u{1}".repeat(256),"title":"t","event_kind":"project_decision","consequence":"c","participants":vec!["missing";2048]});
    let report = evaluate_document(json!({"document_id":"x","events":[event]}));
    assert_eq!(report["kind"], "refused");
    assert!(report["message"]
        .as_str()
        .unwrap()
        .contains("Report exceeds"));
    assert!(report.get("findings_json").is_none());
}
