const README: &str = include_str!("../../../README.md");
const PRODUCT_PLAN: &str = include_str!("../../../PRODUCT_PLAN.md");
const CAPABILITY_EXPANSION: &str = include_str!("../../../docs/capability-expansion.md");
const REGISTRY: &str = include_str!("../../../.fletch/registries/canon-foundation-assets.json");
const BOUNDARIES: &str = include_str!("../../../docs/pitfall-boundaries.v1.json");
const PUBLISHER_PULSE: &str =
    include_str!("../../../context/waves/2026-05-17-canon-foundation/pulses/pulse-05.md");
const PITFALLS: &str = include_str!("../../../.pitfall/PITFALLS.md");

fn assert_contains(haystack: &str, needle: &str) {
    let normalized_haystack = haystack.replace("\r\n", "\n");
    let normalized_needle = needle.replace("\r\n", "\n");
    assert!(
        normalized_haystack.contains(&normalized_needle),
        "expected text to contain: {needle}"
    );
}

#[test]
fn identity_continuity_and_probe_boundaries_are_machine_readable() {
    let manifest: serde_json::Value = serde_json::from_str(BOUNDARIES).unwrap();
    assert_eq!(manifest["schema"], "canon.pitfall-boundaries.v1");
    assert_eq!(manifest["owner_repo"], "CANON");
    assert_eq!(
        manifest["authority"]["consumer_interpretation"],
        "owning downstream repositories"
    );
    assert_eq!(
        manifest["authority"]["adoption_approval"],
        "owning downstream repositories"
    );

    let boundaries = manifest["boundaries"].as_array().unwrap();
    assert_eq!(boundaries.len(), 3);

    let alias_scope = boundaries
        .iter()
        .find(|boundary| boundary["pitfall_id"] == "CANON-PF-01")
        .unwrap();
    assert_eq!(alias_scope["boundary"], "alias_scope");
    assert!(alias_scope["required_evidence"]
        .as_array()
        .unwrap()
        .contains(&serde_json::Value::String("evidence_refs".to_string())));
    assert!(alias_scope["blocked_claims"].as_array().unwrap().contains(
        &serde_json::Value::String("weak alias evidence authorizes merge".to_string())
    ));

    let continuity = boundaries
        .iter()
        .find(|boundary| boundary["pitfall_id"] == "CANON-PF-02")
        .unwrap();
    assert_eq!(continuity["boundary"], "continuity_consequence");
    assert!(continuity["owned_elsewhere"]
        .as_array()
        .unwrap()
        .contains(&serde_json::Value::String("PORTO maps".to_string())));
    assert!(continuity["blocked_claims"]
        .as_array()
        .unwrap()
        .contains(&serde_json::Value::String(
            "descriptive event text creates product policy".to_string()
        )));

    let probe = boundaries
        .iter()
        .find(|boundary| boundary["pitfall_id"] == "CANON-PF-03")
        .unwrap();
    assert_eq!(probe["boundary"], "consumer_probe");
    assert!(probe["not_adoption_contract_without"]
        .as_array()
        .unwrap()
        .contains(&serde_json::Value::String(
            "consumer-owned import record".to_string()
        )));
    assert!(probe["blocked_claims"]
        .as_array()
        .unwrap()
        .contains(&serde_json::Value::String(
            "passing probe proves stable dependency adoption".to_string()
        )));
}

#[test]
fn publisher_registry_does_not_become_canon_authority() {
    assert_contains(PITFALLS, "CANON-PF-04");
    assert_contains(PITFALLS, "Publisher Registry Looks Like Canon Authority");
    assert_contains(PITFALLS, "publisher/export\nowner");

    assert_contains(REGISTRY, "\"owner_repo\": \"CANON\"");
    assert_contains(REGISTRY, "\"fetch_policy\": \"local_file\"");
    assert_contains(REGISTRY, "\"asset_kind\": \"consumer-probe\"");
    assert_contains(
        REGISTRY,
        "\"authority_boundary\": \"registry row is generated availability, not identity truth\"",
    );
    assert_contains(
        REGISTRY,
        "\"source_truth\": \"CANON source file remains authoritative\"",
    );
    assert_contains(
        REGISTRY,
        "\"adoption_boundary\": \"no downstream consumer adoption approval\"",
    );
    assert_contains(
        PUBLISHER_PULSE,
        "without\nMUNDUS becoming the owner of CANON outputs",
    );
    assert_contains(
        PRODUCT_PLAN,
        "keeps fetch/cache/crop/render ownership outside CANON",
    );
    assert_contains(
        PRODUCT_PLAN,
        "No fetch/cache, graph-cut selection, portable pack, or rendering ownership",
    );
    assert_contains(README, "CANON does not own fetch/cache");
    assert_contains(CAPABILITY_EXPANSION, "while avoiding downstream policy");
}
