use serde_json::Value;

fn assert_contains(source_name: &str, source: &str, needle: &str) {
    let source = source.split_whitespace().collect::<Vec<_>>().join(" ");
    let needle = needle.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        source.contains(&needle),
        "{source_name} should contain policy text: {needle}"
    );
}

fn read_consumer_fixture(json: &str) -> Value {
    serde_json::from_str(json).expect("consumer fixture should remain valid JSON")
}

#[test]
fn consumer_probe_does_not_transfer_downstream_ownership() {
    // FAUNA-PF-03: consumer probes are bounded animal pressure, not ownership.
    let boundaries = include_str!("../../../docs/pitfall-boundaries.v1.json");
    let readme = include_str!("../../../README.md");
    let plan = include_str!("../../../PRODUCT_PLAN.md");
    let rubric = include_str!("../../../QUALITY_RUBRIC.md");
    let roles = include_str!("../../../.roles/ROLE.md");
    let nature_pack = read_consumer_fixture(include_str!(
        "../../../fixtures/consumers/banish-nature-rite-gamepack.json"
    ));
    let panel_pack = read_consumer_fixture(include_str!(
        "../../../fixtures/consumers/banish-panel-loop-gamepack.json"
    ));

    assert_contains(
        "README.md",
        readme,
        "does not own game mechanics, economic pricing, route geometry, or cultural interpretation",
    );
    assert_contains(
        "PRODUCT_PLAN.md",
        plan,
        "No CERES price/cost ownership, PORTO map ownership, or BANISH rules ownership",
    );
    assert_contains(
        "QUALITY_RUBRIC.md",
        rubric,
        "FAUNA keeps animal evidence separate from BANISH rules, CERES economics, PORTO maps, LUCIA interpretation, and CANON identity",
    );
    assert_contains(
        ".roles/ROLE.md",
        roles,
        "Keeps maps, economics, ritual, interpretation, and mechanics out",
    );
    assert_contains(
        "boundary manifest",
        boundaries,
        "consumer-probes-do-not-transfer-ownership",
    );
    assert_contains(
        "boundary manifest",
        boundaries,
        "BANISH, PORTO, CERES, LUCIA, CANON, and future consumers retain game mechanics, route geometry, prices, ritual interpretation, canonical identity, release evidence, and product fit",
    );
    assert_contains(".roles/ROLE.md", roles, "Consumer probe handoff");

    for pack in [&nature_pack, &panel_pack] {
        let species = pack["species"]
            .as_array()
            .expect("consumer fixture should retain species array");
        assert!(species.len() >= 10);
        for row in species {
            assert!(row["behaviors"]
                .as_array()
                .is_some_and(|items| !items.is_empty()));
            assert!(row["pressures"]
                .as_array()
                .is_some_and(|items| !items.is_empty()));
            assert!(row["evidence_refs"]
                .as_array()
                .is_some_and(|items| !items.is_empty()));
        }
    }
}

#[test]
fn capability_expansion_stays_proposal_until_source_and_consumer_proof() {
    // FAUNA-PF-04: large generated capability lists are proposals, not support.
    let boundaries = include_str!("../../../docs/pitfall-boundaries.v1.json");
    let invariants = include_str!("../../../.pitfall/fauna-invariants.md");
    let experiment = include_str!("../../../docs/agent-expansion-experiment.md");
    let expansion = include_str!("../../../docs/capability-expansion.md");
    let rubric = include_str!("../../../QUALITY_RUBRIC.md");
    let plan = include_str!("../../../PRODUCT_PLAN.md");
    let roles = include_str!("../../../.roles/ROLE.md");

    assert_contains(
        "docs/agent-expansion-experiment.md",
        experiment,
        "Every candidate must include",
    );
    assert_contains(
        "docs/agent-expansion-experiment.md",
        experiment,
        "What repo should own the adjacent mechanics or interpretation",
    );
    assert_contains(
        "docs/capability-expansion.md",
        expansion,
        "Status: proposal set for rubric-driven expansion",
    );
    assert_contains(
        "docs/capability-expansion.md",
        expansion,
        "validated fixtures, source refs, and at least one consumer-fit proof",
    );
    assert_contains(
        "QUALITY_RUBRIC.md",
        rubric,
        "ready for downstream prototype use only when every axis is at least 3",
    );
    assert_contains(
        "PRODUCT_PLAN.md",
        plan,
        "No shared RLINE extraction until at least two downstream repos need the same primitive",
    );
    assert_contains(
        "boundary manifest",
        boundaries,
        "capability-expansion-is-not-supported-coverage",
    );
    assert_contains(
        "boundary manifest",
        boundaries,
        "Candidate count alone does not authorize public support, coverage, readiness, or downstream adoption claims",
    );
    assert_contains(
        ".pitfall/fauna-invariants.md",
        invariants,
        "Capability Expansion Remains Proposal-Scoped",
    );
    assert_contains(".roles/ROLE.md", roles, "Capability expansion promotion");
}
