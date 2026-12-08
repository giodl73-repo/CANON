use serde_json::Value;

fn assert_contains(source_name: &str, source: &str, needle: &str) {
    assert!(
        source.contains(needle),
        "{source_name} should contain policy text: {needle}"
    );
}

#[test]
fn pitfall_boundaries_are_machine_readable() {
    let manifest: Value =
        serde_json::from_str(include_str!("../../../docs/pitfall-boundaries.v1.json"))
            .expect("pitfall boundary manifest should parse");
    assert_eq!(manifest["schema"], "flora.pitfall-boundaries.v1");
    assert_eq!(manifest["owner_repo"], "FLORA");
    assert_eq!(manifest["authority"]["plant_evidence"], "FLORA");
    assert_eq!(
        manifest["authority"]["consumer_outcomes"],
        "owning downstream repositories"
    );
    assert_eq!(
        manifest["authority"]["runtime_simulation"],
        "deferred until repeated product-neutral need"
    );

    let boundaries = manifest["boundaries"]
        .as_array()
        .expect("manifest should expose boundaries");
    assert_eq!(boundaries.len(), 3);

    let plant_record = boundaries
        .iter()
        .find(|boundary| boundary["pitfall_id"] == "FLORA-PF-01")
        .expect("FLORA-PF-01 boundary should exist");
    assert_eq!(plant_record["boundary"], "plant_record_not_generic_yield");
    assert!(plant_record["required_promotion_evidence"]
        .as_array()
        .unwrap()
        .contains(&Value::String("growth cycle".to_string())));
    assert!(plant_record["blocked_claims"]
        .as_array()
        .unwrap()
        .contains(&Value::String("plant value is generic yield".to_string())));

    let consumer_outcome = boundaries
        .iter()
        .find(|boundary| boundary["pitfall_id"] == "FLORA-PF-02")
        .expect("FLORA-PF-02 boundary should exist");
    assert_eq!(
        consumer_outcome["boundary"],
        "plant_pressure_not_consumer_outcome"
    );
    assert!(consumer_outcome["owned_elsewhere"]
        .as_array()
        .unwrap()
        .contains(&Value::String("CERES price or production math".to_string())));
    assert!(consumer_outcome["blocked_claims"]
        .as_array()
        .unwrap()
        .contains(&Value::String(
            "plant pressure authorizes adoption approval".to_string()
        )));

    let expansion = boundaries
        .iter()
        .find(|boundary| boundary["pitfall_id"] == "FLORA-PF-03")
        .expect("FLORA-PF-03 boundary should exist");
    assert_eq!(expansion["boundary"], "capability_expansion_not_simulator");
    assert!(expansion["allowed_expansion"]
        .as_array()
        .unwrap()
        .contains(&Value::String("repeated rubric gap".to_string())));
    assert!(expansion["deferred_until_repeated_need"]
        .as_array()
        .unwrap()
        .contains(&Value::String("farming simulator".to_string())));
    assert!(expansion["blocked_claims"]
        .as_array()
        .unwrap()
        .contains(&Value::String(
            "FLORA can own consumer runtime behavior before repeated need".to_string()
        )));
}

#[test]
fn pitfall_policy_keeps_capability_expansion_bounded() {
    // FLORA-PF-03: expansion candidates are plant-evidence artifacts, not a
    // full botany, farming, disease, medicine, forest, or ecology simulator.
    let product_plan = include_str!("../../../PRODUCT_PLAN.md");
    let readme = include_str!("../../../README.md");
    let capability_expansion = include_str!("../../../docs/capability-expansion.md");
    let agent_expansion = include_str!("../../../docs/agent-expansion-experiment.md");
    let boundary_role = include_str!("../../../.roles/parliament/boundary-skeptic.md");

    assert_contains(
        "PRODUCT_PLAN.md",
        product_plan,
        "No full botany, forest, or farming simulation engine",
    );
    assert_contains(
        "README.md",
        readme,
        "does not become a full botany, farming, or forest simulator",
    );
    assert_contains(
        "docs/capability-expansion.md",
        capability_expansion,
        "FLORA should expand through validated plant-life capabilities",
    );
    assert_contains(
        "docs/agent-expansion-experiment.md",
        agent_expansion,
        "What repo should own the adjacent mechanics or interpretation",
    );
    assert_contains(
        ".roles/parliament/boundary-skeptic.md",
        boundary_role,
        "FLORA does not become a full botany, farming, or forest simulator",
    );
}

#[test]
fn pitfall_policy_marks_published_artifacts_as_bounded_evidence() {
    // FLORA-PF-04: registry rows and future generated outputs are custody
    // metadata for bounded artifacts, not plant authority or adoption approval.
    let readme = include_str!("../../../README.md");
    let product_plan = include_str!("../../../PRODUCT_PLAN.md");
    let evidence_role = include_str!("../../../.roles/stakeholders/evidence-custodian.md");
    let proof_depth_pulse =
        include_str!("../../../context/waves/2026-05-17-flora-foundation/pulses/pulse-06.md");
    let registry: Value = serde_json::from_str(include_str!(
        "../../../.fletch/registries/flora-foundation-assets.json"
    ))
    .expect("flora FLETCH registry should parse as JSON");

    assert_contains(
        "README.md",
        readme,
        "FLORA does not own fetch/cache, context cropping, rendering, or portable pack",
    );
    assert_contains(
        "PRODUCT_PLAN.md",
        product_plan,
        "No fetch/cache, graph-cut selection, portable pack, or rendering ownership",
    );
    assert_contains(
        ".roles/stakeholders/evidence-custodian.md",
        evidence_role,
        "Block promotion of plant-system claims without inspectable provenance",
    );
    assert_contains(
        "context/waves/2026-05-17-flora-foundation/pulses/pulse-06.md",
        proof_depth_pulse,
        "Show one accepted FLORA fixture and one deterministic failure",
    );

    let fletches = registry["fletches"]
        .as_array()
        .expect("registry should expose fletches array");
    assert!(
        fletches
            .iter()
            .all(|entry| entry["metadata"]["owner_repo"] == "FLORA"),
        "FLORA-PF-04 requires registered artifacts to carry owner_repo metadata"
    );
    assert!(
        fletches
            .iter()
            .all(|entry| entry["metadata"]["fetch_policy"] == "local_file"),
        "FLORA-PF-04 requires registry rows to remain local artifact pointers"
    );
    assert!(
        fletches
            .iter()
            .all(|entry| entry["metadata"]["custody_status"] == "repo_owned"),
        "FLORA-PF-04 requires registry rows to preserve custody status"
    );
    assert!(
        fletches
            .iter()
            .all(|entry| entry["metadata"]["authority_boundary"]
                == "registry row is generated availability, not plant authority"),
        "FLORA-PF-04 requires registry rows to deny plant authority"
    );
    assert!(
        fletches
            .iter()
            .all(|entry| entry["metadata"]["source_truth"]
                == "FLORA source file remains authoritative"),
        "FLORA-PF-04 requires registry rows to preserve source truth"
    );
    assert!(
        fletches
            .iter()
            .all(|entry| entry["metadata"]["adoption_boundary"]
                == "no downstream consumer adoption approval"),
        "FLORA-PF-04 requires registry rows to deny adoption approval"
    );
}
