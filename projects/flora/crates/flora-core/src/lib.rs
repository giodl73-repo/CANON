use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FloraDocument {
    pub document_id: String,
    #[serde(default)]
    pub plants: Vec<PlantRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlantRecord {
    pub plant_id: String,
    pub label: String,
    pub role: PlantRole,
    #[serde(default)]
    pub habitats: Vec<HabitatConstraint>,
    #[serde(default)]
    pub cycles: Vec<GrowthCycle>,
    #[serde(default)]
    pub uses_or_threats: Vec<UseOrThreat>,
    #[serde(default)]
    pub evidence_refs: Vec<EvidenceRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlantRole {
    Crop,
    Tree,
    Orchard,
    Herb,
    Fiber,
    Fuel,
    Medicine,
    Invasive,
    Woodland,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HabitatConstraint {
    pub habitat_id: String,
    pub label: String,
    #[serde(default)]
    pub constraint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrowthCycle {
    pub cycle_id: String,
    pub kind: GrowthKind,
    pub description: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrowthKind {
    Planting,
    Fruiting,
    Harvest,
    Dormancy,
    Coppice,
    Succession,
    Blight,
    Regrowth,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UseOrThreat {
    pub use_id: String,
    pub category: UseCategory,
    pub downstream_effect: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UseCategory {
    Food,
    Fuel,
    Timber,
    Medicine,
    Fiber,
    Dye,
    SoilRepair,
    BlightRisk,
    InvasivePressure,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceRef {
    pub source_id: String,
    pub path: String,
    #[serde(default)]
    pub anchor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationFinding {
    pub severity: FindingSeverity,
    pub code: String,
    pub location: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingSeverity {
    Error,
    Warning,
}

pub fn validate_document(document: &FloraDocument) -> Vec<ValidationFinding> {
    let mut findings = Vec::new();
    require_non_empty(
        &mut findings,
        "document_id",
        "document.document_id",
        &document.document_id,
    );

    let mut seen_plant_ids = HashSet::new();
    for plant in &document.plants {
        require_non_empty(&mut findings, "plant_id", "plant.plant_id", &plant.plant_id);
        require_non_empty(&mut findings, "plant_label", &plant.plant_id, &plant.label);
        if !seen_plant_ids.insert(plant.plant_id.as_str()) {
            findings.push(error(
                "duplicate_plant_id",
                &plant.plant_id,
                "plant id appears more than once",
            ));
        }
        if plant.habitats.is_empty() {
            findings.push(warning(
                "plant_without_habitat",
                &plant.plant_id,
                "plant has no habitat constraint",
            ));
        }
        if plant.cycles.is_empty() {
            findings.push(warning(
                "plant_without_cycle",
                &plant.plant_id,
                "plant has no growth cycle",
            ));
        }
        if plant.uses_or_threats.is_empty() {
            findings.push(warning(
                "plant_without_use_or_threat",
                &plant.plant_id,
                "plant has no use or threat",
            ));
        }
        if plant.evidence_refs.is_empty() {
            findings.push(warning(
                "plant_without_evidence",
                &plant.plant_id,
                "plant has no evidence reference",
            ));
        }
        for habitat in &plant.habitats {
            require_non_empty(
                &mut findings,
                "habitat_id",
                &plant.plant_id,
                &habitat.habitat_id,
            );
            require_non_empty(
                &mut findings,
                "habitat_label",
                &plant.plant_id,
                &habitat.label,
            );
        }
        for cycle in &plant.cycles {
            require_non_empty(&mut findings, "cycle_id", &plant.plant_id, &cycle.cycle_id);
            require_non_empty(
                &mut findings,
                "cycle_description",
                &cycle.cycle_id,
                &cycle.description,
            );
        }
        for use_or_threat in &plant.uses_or_threats {
            require_non_empty(
                &mut findings,
                "use_id",
                &plant.plant_id,
                &use_or_threat.use_id,
            );
            require_non_empty(
                &mut findings,
                "downstream_effect",
                &use_or_threat.use_id,
                &use_or_threat.downstream_effect,
            );
        }
    }

    findings
}

pub fn has_errors(findings: &[ValidationFinding]) -> bool {
    findings
        .iter()
        .any(|finding| finding.severity == FindingSeverity::Error)
}

fn require_non_empty(
    findings: &mut Vec<ValidationFinding>,
    code: &str,
    location: &str,
    value: &str,
) {
    if value.trim().is_empty() {
        findings.push(error(code, location, "required field is empty"));
    }
}

fn error(code: &str, location: &str, message: &str) -> ValidationFinding {
    ValidationFinding {
        severity: FindingSeverity::Error,
        code: code.to_string(),
        location: location.to_string(),
        message: message.to_string(),
    }
}

fn warning(code: &str, location: &str, message: &str) -> ValidationFinding {
    ValidationFinding {
        severity: FindingSeverity::Warning,
        code: code.to_string(),
        location: location.to_string(),
        message: message.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_plant_ids_are_errors() {
        let document = FloraDocument {
            document_id: "flora:test".to_string(),
            plants: vec![plant("plant:willow"), plant("plant:willow")],
        };
        let findings = validate_document(&document);
        assert!(findings
            .iter()
            .any(|finding| finding.code == "duplicate_plant_id"));
        assert!(has_errors(&findings));
    }

    #[test]
    fn complete_plant_record_has_no_errors() {
        // FLORA-PF-01/FLORA-PF-02: promoted plant records must retain habitat,
        // cycle, use/threat, downstream-effect, and evidence context without
        // turning plant pressure into consumer-owned outcomes.
        let document = FloraDocument {
            document_id: "flora:test".to_string(),
            plants: vec![plant("plant:willow")],
        };
        assert!(!has_errors(&validate_document(&document)));
    }

    fn plant(plant_id: &str) -> PlantRecord {
        PlantRecord {
            plant_id: plant_id.to_string(),
            label: "River willow".to_string(),
            role: PlantRole::Tree,
            habitats: vec![HabitatConstraint {
                habitat_id: "habitat:wet-bank".to_string(),
                label: "Wet riverbank".to_string(),
                constraint: Some("Needs seasonal water access.".to_string()),
            }],
            cycles: vec![GrowthCycle {
                cycle_id: "cycle:coppice-regrowth".to_string(),
                kind: GrowthKind::Coppice,
                description: "Cut poles regrow on a multi-year cycle if stools survive flooding."
                    .to_string(),
            }],
            uses_or_threats: vec![UseOrThreat {
                use_id: "use:basketry-fuel".to_string(),
                category: UseCategory::Fuel,
                downstream_effect: "Coppice timing affects baskets, fences, and emergency fuel."
                    .to_string(),
            }],
            evidence_refs: vec![EvidenceRef {
                source_id: "seed".to_string(),
                path: "fixtures\\seed-flora.json".to_string(),
                anchor: Some(plant_id.to_string()),
            }],
        }
    }
}
