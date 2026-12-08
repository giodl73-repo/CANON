use serde_json::{json, Value};
use storm_hazard_workbench::evaluate;
fn seed() -> Value {
    json!({"document_id":"demo","weather_systems":[{"system_id":"s","label":"Supplied","kind":"fog","seasonality":"supplied","signals":[{"signal_id":"signal","description":"supplied"}],"evidence_refs":[{"source_id":"e","path":"inert"}]}],"hazard_events":[{"event_id":"h","label":"Supplied","weather_system":"s","hazard_kind":"visibility_loss","exposure":"supplied","consequence":"supplied","affected_systems":[{"repo":"porto","handoff":"supplied"}]}],"preparedness_profiles":[{"profile_id":"p","label":"","target_hazard":"h","preparation":"supplied","tradeoff":"supplied"}],"recovery_windows":[{"window_id":"w","hazard_event":"h","timing":"not a date","recovery_action":"supplied","downstream_decision":"supplied"}]})
}
fn report(d: &Value) -> Value {
    serde_json::from_str(&evaluate(&json!({"document":d.to_string()}).to_string())).unwrap()
}
#[test]
fn original_validator_preserves_unchecked_label_evidence_and_timing() {
    let d = seed();
    let r = report(&d);
    assert_eq!(r["kind"], "report");
    assert_eq!(r["errors"], 0);
    assert_eq!(r["warnings"], 0);
    for field in [
        "weather_systems",
        "hazard_events",
        "preparedness_profiles",
        "recovery_windows",
        "signals",
        "affected_systems",
        "evidence_refs",
    ] {
        assert_eq!(r[field], 1, "{field}");
    }
}
#[test]
fn complete_native_findings_and_reference_membership() {
    let mut d = seed();
    d["weather_systems"][0]["signals"] = json!([]);
    d["weather_systems"][0]["evidence_refs"] = json!([]);
    d["hazard_events"][0]["affected_systems"] = json!([]);
    assert_eq!(report(&d)["warnings"], 3);
    for (group, field) in [
        ("hazard_events", "weather_system"),
        ("preparedness_profiles", "target_hazard"),
        ("recovery_windows", "hazard_event"),
    ] {
        d[group][0][field] = json!("missing");
    }
    let r = report(&d);
    assert_eq!(r["errors"], 3);
    assert_eq!(r["has_errors"], true);
    let native: storm_core::StormDocument = serde_json::from_value(d).unwrap();
    assert_eq!(
        r["findings_json"],
        serde_json::to_string_pretty(&storm_core::validate_document(&native)).unwrap()
    );
}
#[test]
fn metadata_huge_integer_retains_native_ignored_semantics() {
    let document = format!("{{\"document_id\":\"x\",\"unknown\":{}}}", "9".repeat(1000));
    let r: Value =
        serde_json::from_str(&evaluate(&json!({"document":document}).to_string())).unwrap();
    assert_eq!(r["kind"], "report");
    assert_eq!(r["ignored_fields"], json!(["unknown"]));
}
#[test]
fn transport_parse_trailing_and_bytes() {
    for request in ["{}", "null", r#"{"document":"{}","extra":1}"#] {
        let r: Value = serde_json::from_str(&evaluate(request)).unwrap();
        assert_eq!(r["phase"], "request");
    }
    for document in [
        "{}",
        "null",
        "\u{feff}{\"document_id\":\"x\"}",
        "{\"document_id\":\"x\"} false",
    ] {
        let r: Value =
            serde_json::from_str(&evaluate(&json!({"document":document}).to_string())).unwrap();
        assert_eq!(r["phase"], "document");
        assert_eq!(r["kind"], "error");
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
fn all_four_record_maxima_and_identifier_utf8() {
    for group in [
        "weather_systems",
        "hazard_events",
        "preparedness_profiles",
        "recovery_windows",
    ] {
        let mut d = seed();
        let item = d[group][0].clone();
        d[group] = Value::Array(vec![item.clone(); 256]);
        assert_eq!(report(&d)["kind"], "report", "{group}");
        d[group].as_array_mut().unwrap().push(item);
        assert_eq!(report(&d)["kind"], "refused", "{group}");
    }
    let mut d = seed();
    d["document_id"] = json!("界".repeat(85));
    assert_eq!(report(&d)["kind"], "report");
    d["document_id"] = json!("界".repeat(86));
    assert_eq!(report(&d)["kind"], "refused");
}
#[test]
fn nested_maxima_one_over_and_global_totals() {
    for (group, field, item, limit) in [
        (
            "weather_systems",
            "signals",
            json!({"signal_id":"s","description":"x"}),
            1024,
        ),
        (
            "hazard_events",
            "affected_systems",
            json!({"repo":"porto","handoff":"x"}),
            1024,
        ),
        (
            "weather_systems",
            "evidence_refs",
            json!({"source_id":"s","path":"x"}),
            4096,
        ),
    ] {
        let mut d = seed();
        d[group][0][field] = Value::Array(vec![item.clone(); limit]);
        assert_eq!(report(&d)["kind"], "report", "{field}");
        d[group][0][field]
            .as_array_mut()
            .unwrap()
            .push(item.clone());
        assert_eq!(report(&d)["kind"], "refused", "{field}");
        d[group][0][field] = Value::Array(vec![item.clone(); limit / 2 + 1]);
        let second = d[group][0].clone();
        d[group].as_array_mut().unwrap().push(second);
        assert_eq!(report(&d)["kind"], "refused", "global {field}");
    }
    // Evidence is summed across all four categories, not just within weather.
    let mut d = seed();
    for group in [
        "weather_systems",
        "hazard_events",
        "preparedness_profiles",
        "recovery_windows",
    ] {
        d[group][0]["evidence_refs"] = Value::Array(vec![json!({"source_id":"","path":""}); 1024]);
    }
    assert_eq!(report(&d)["kind"], "report");
    d["recovery_windows"][0]["evidence_refs"]
        .as_array_mut()
        .unwrap()
        .push(json!({"source_id":"","path":""}));
    assert_eq!(report(&d)["kind"], "refused");
}
#[test]
fn scalar_and_metadata_admission_boundaries() {
    let mut d = seed();
    d["hazard_events"][0]["exposure"] = json!("x".repeat(16384));
    assert_eq!(report(&d)["kind"], "report");
    d["hazard_events"][0]["exposure"] = json!("x".repeat(16385));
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
    d["weather_systems"][0]["system_id"] = json!("\u{1}".repeat(256));
    d["weather_systems"][0]["signals"] =
        Value::Array(vec![json!({"signal_id":"","description":""}); 1024]);
    let r = report(&d);
    assert_eq!(r["kind"], "refused");
    assert_eq!(r["message"], "Report exceeds 2 MiB");
    assert!(r.get("findings").is_none());
    assert!(r.get("findings_json").is_none());
}
