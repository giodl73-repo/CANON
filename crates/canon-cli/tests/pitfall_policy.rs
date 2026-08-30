const README: &str = include_str!("../../../README.md");
const PRODUCT_PLAN: &str = include_str!("../../../PRODUCT_PLAN.md");
const CAPABILITY_EXPANSION: &str = include_str!("../../../docs/capability-expansion.md");
const REGISTRY: &str = include_str!("../../../.fletch/registries/canon-foundation-assets.json");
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
