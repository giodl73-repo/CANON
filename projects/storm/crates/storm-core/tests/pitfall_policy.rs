use serde_json::Value;

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

fn claim_boundaries() -> Value {
    serde_json::from_str(include_str!("../../../docs/storm-claim-boundaries.v1.json"))
        .expect("claim boundary manifest must remain valid JSON")
}

fn pitfall_boundary<'a>(manifest: &'a Value, pitfall: &str) -> &'a Value {
    manifest["pitfall_boundaries"]
        .as_array()
        .expect("manifest should retain pitfall boundaries")
        .iter()
        .find(|boundary| boundary["pitfall"] == pitfall)
        .unwrap_or_else(|| panic!("missing boundary for {pitfall}"))
}

fn string_array_contains(value: &Value, needle: &str) -> bool {
    value
        .as_array()
        .expect("expected JSON array")
        .iter()
        .any(|entry| entry.as_str() == Some(needle))
}

#[test]
fn scenario_weather_does_not_become_emergency_advice() {
    // Checks STORM-PF-01: scenario records are not emergency advice.
    let readme = include_str!("../../../README.md");
    let plan = include_str!("../../../PRODUCT_PLAN.md");
    let roles = include_str!("../../../.roles/ROLE.md");
    let expansion = include_str!("../../../docs/scenario-expansion.md");
    let manifest = claim_boundaries();
    let boundary = pitfall_boundary(&manifest, "STORM-PF-01");

    assert!(readme.contains("does not provide real-world emergency"));
    assert!(plan.contains("No real-world emergency guidance"));
    assert!(roles.contains("forecasting engine, emergency-advice repo"));
    assert!(expansion.contains("STORM records flood pressure"));
    assert_eq!(boundary["required_owner"], "Evidence Custodian");
    assert!(string_array_contains(
        &boundary["blocked_claims"],
        "real-world emergency guidance"
    ));
    assert!(string_array_contains(
        &boundary["blocked_claims"],
        "forecast certainty"
    ));
    assert!(string_array_contains(
        &boundary["required_publication_fields"],
        "emergency_advice_boundary"
    ));
}

#[test]
fn hazard_handoffs_stop_before_consumer_models() {
    // Checks STORM-PF-02: affected-system text does not own downstream behavior.
    let rubric = include_str!("../../../QUALITY_RUBRIC.md");
    let expansion = include_str!("../../../docs/scenario-expansion.md");
    let fixture: Value = serde_json::from_str(include_str!("../../../fixtures/seed-storm.json"))
        .expect("seed fixture must remain valid JSON");
    let manifest = claim_boundaries();
    let boundary = pitfall_boundary(&manifest, "STORM-PF-02");

    assert!(rubric.contains("PORTO map effects"));
    assert!(rubric.contains("CERES economics"));
    assert!(expansion.contains("ecology simulation"));
    assert!(rubric.contains("RITE adjudication"));
    assert!(rubric.contains("BANISH mechanics"));
    assert_eq!(boundary["required_owner"], "Consumer Boundary Skeptic");
    for blocked in [
        "PORTO map effect",
        "CERES economic model",
        "FAUNA animal model",
        "FLORA ecology simulation",
        "RITE legitimacy adjudication",
        "BANISH game mechanic",
    ] {
        assert!(string_array_contains(&boundary["blocked_claims"], blocked));
    }

    let handoffs = fixture["hazard_events"][0]["affected_systems"]
        .as_array()
        .expect("seed hazard should retain affected-system handoffs");
    assert!(handoffs.len() >= 6);
    for handoff in handoffs {
        assert!(handoff["repo"].as_str().is_some());
        assert!(handoff["handoff"].as_str().is_some());
    }
}

#[test]
fn preparedness_windows_remain_scenario_tradeoffs() {
    // Checks STORM-PF-03: preparedness is scoped tradeoff, not universal playbook.
    let game_needs = include_str!("../../../docs/game-needs-rubric.md");
    let rubric = include_str!("../../../QUALITY_RUBRIC.md");
    let fixture: Value = serde_json::from_str(include_str!("../../../fixtures/seed-storm.json"))
        .expect("seed fixture must remain valid JSON");
    let manifest = claim_boundaries();
    let boundary = pitfall_boundary(&manifest, "STORM-PF-03");

    assert!(contains_any(
        game_needs,
        &["tradeoff", "downstream", "game-facing"]
    ));
    assert!(game_needs.contains("Preparation changes exposure while costing"));
    assert!(rubric.contains("visible labor, resource, route, or legitimacy tradeoff"));
    assert_eq!(boundary["required_owner"], "Preparedness/Recovery Reviewer");
    assert!(string_array_contains(
        &boundary["blocked_claims"],
        "universal best practice"
    ));
    assert!(string_array_contains(
        &boundary["blocked_claims"],
        "imperative real-world action guidance"
    ));
    assert!(string_array_contains(
        &boundary["required_profile_fields"],
        "tradeoff"
    ));
    assert!(string_array_contains(
        &boundary["required_window_fields"],
        "downstream_decision"
    ));
    assert!(fixture["preparedness_profiles"][0]["tradeoff"]
        .as_str()
        .is_some_and(|tradeoff| tradeoff.contains("CERES")));
    assert!(fixture["recovery_windows"][0]["downstream_decision"]
        .as_str()
        .is_some_and(|decision| decision.contains("BANISH")));
}

#[test]
fn publisher_registry_does_not_claim_hazard_authority() {
    // Checks STORM-PF-04: registry rows are custody metadata, not approval.
    let registry: Value = serde_json::from_str(include_str!(
        "../../../.fletch/registries/storm-foundation-assets.json"
    ))
    .expect("FLETCH registry seed must remain valid JSON");
    let pulse =
        include_str!("../../../context/waves/2026-05-17-storm-foundation/pulses/pulse-05.md");

    let fletches = registry["fletches"]
        .as_array()
        .expect("registry should retain fletches array");
    assert!(fletches.len() >= 4);
    for row in fletches {
        let metadata = &row["metadata"];
        assert_eq!(metadata["owner_repo"], "STORM");
        assert_eq!(metadata["fetch_policy"], "local_file");
        assert_eq!(metadata["custody_status"], "repo_owned");
        assert_eq!(metadata["validation_state"], "local_storm_validation_only");
        assert_eq!(
            metadata["downstream_adoption_boundary"],
            "consumer_repos_must_accept_before_use"
        );
        let evidence_posture = metadata["evidence_posture"]
            .as_str()
            .expect("registry rows should carry evidence posture");
        assert!(contains_any(
            evidence_posture,
            &[
                "not_forecast_or_emergency_advice",
                "not_hazard_certification",
                "not_adoption_approval"
            ]
        ));
        assert_ne!(metadata["asset_kind"], "forecast");
        assert_ne!(metadata["asset_kind"], "emergency_approval");
    }
    assert!(pulse.contains("No GitHub issue was filed"));
}
