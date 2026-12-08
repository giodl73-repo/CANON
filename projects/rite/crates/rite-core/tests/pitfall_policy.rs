use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Deserialize)]
struct AuthorityBoundaries {
    schema: String,
    repo: String,
    pitfalls: Vec<PitfallBoundary>,
}

#[derive(Debug, Deserialize)]
struct PitfallBoundary {
    id: String,
    status: String,
    boundary: String,
    #[serde(default)]
    not_authorized: Vec<String>,
    #[serde(default)]
    required_public_claim: Option<String>,
    #[serde(default)]
    consumer_ownership: Vec<ConsumerOwnership>,
    #[serde(default)]
    required_handoff_claim: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ConsumerOwnership {
    consumer: String,
    owns: String,
}

#[test]
fn ritual_evidence_does_not_claim_theology_law_or_adjudication() {
    let boundaries = load_boundaries();
    let pitfall = boundaries
        .pitfalls
        .iter()
        .find(|pitfall| pitfall.id == "RITE-PF-02")
        .expect("RITE-PF-02 boundary is recorded");

    assert_eq!(pitfall.status, "mitigated");
    assert!(pitfall.boundary.contains("metadata only"));
    assert_not_authorized(
        pitfall,
        &[
            "real_world_religious_truth",
            "theological_prescription",
            "legal_authority",
            "adjudication",
            "cultural_prescription",
            "historical_interpretation",
        ],
    );
    assert!(pitfall
        .required_public_claim
        .as_deref()
        .expect("public claim boundary")
        .contains("product-neutral evidence and validation layer"));
}

#[test]
fn consumer_probe_does_not_transfer_downstream_ownership() {
    let boundaries = load_boundaries();
    let pitfall = boundaries
        .pitfalls
        .iter()
        .find(|pitfall| pitfall.id == "RITE-PF-03")
        .expect("RITE-PF-03 boundary is recorded");

    assert_eq!(pitfall.status, "mitigated");
    assert!(pitfall
        .boundary
        .contains("consumer probes prove artifact fit only"));
    assert!(pitfall
        .required_handoff_claim
        .as_deref()
        .expect("handoff claim boundary")
        .contains("not downstream adoption"));

    let ownership: HashSet<_> = pitfall
        .consumer_ownership
        .iter()
        .map(|entry| (entry.consumer.as_str(), entry.owns.as_str()))
        .collect();
    for consumer in ["BANISH", "LUCIA", "CANON", "PORTO", "CERES", "MAXIM"] {
        assert!(
            ownership
                .iter()
                .any(|(name, owns)| *name == consumer && !owns.trim().is_empty()),
            "{consumer} must retain explicit ownership outside RITE"
        );
    }
}

fn assert_not_authorized(pitfall: &PitfallBoundary, required: &[&str]) {
    for value in required {
        assert!(
            pitfall.not_authorized.iter().any(|actual| actual == value),
            "{value} must be explicitly denied"
        );
    }
}

fn load_boundaries() -> AuthorityBoundaries {
    let raw = include_str!("../../../docs/authority-boundaries.v1.json");
    let boundaries: AuthorityBoundaries =
        serde_json::from_str(raw).expect("authority-boundaries.v1.json parses");
    assert_eq!(boundaries.schema, "rite.authority-boundaries.v1");
    assert_eq!(boundaries.repo, "RITE");
    boundaries
}
