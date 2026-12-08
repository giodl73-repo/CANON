use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenesDocument {
    pub document_id: String,
    #[serde(default)]
    pub subjects: Vec<SubjectRecord>,
    #[serde(default)]
    pub relationships: Vec<KinshipRelationship>,
    #[serde(default)]
    pub inheritance_systems: Vec<InheritanceSystem>,
    #[serde(default)]
    pub succession_claims: Vec<SuccessionClaim>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubjectRecord {
    pub subject_id: String,
    pub label: String,
    pub kind: SubjectKind,
    #[serde(default)]
    pub evidence_refs: Vec<EvidenceRef>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubjectKind {
    Person,
    Household,
    House,
    Clan,
    Lineage,
    Institution,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KinshipRelationship {
    pub relationship_id: String,
    pub from_subject: String,
    pub to_subject: String,
    pub kind: RelationshipKind,
    #[serde(default)]
    pub active_under: Vec<String>,
    #[serde(default)]
    pub evidence_refs: Vec<EvidenceRef>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipKind {
    BiologicalParent,
    AdoptiveParent,
    FosterParent,
    AffinalSpouse,
    Sibling,
    HouseMembership,
    ClanMembership,
    LegalWard,
    RitualKin,
    MentorLine,
    Patronage,
    ContestedParentage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InheritanceSystem {
    pub system_id: String,
    pub label: String,
    pub kind: InheritanceKind,
    #[serde(default)]
    pub rules: Vec<InheritanceRule>,
    #[serde(default)]
    pub evidence_refs: Vec<EvidenceRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InheritanceKind {
    Bloodline,
    Adoption,
    Affinity,
    House,
    Clan,
    Legal,
    Ritual,
    Mentorship,
    Mixed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InheritanceRule {
    pub rule_id: String,
    pub description: String,
    #[serde(default)]
    pub precedence: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuccessionClaim {
    pub claim_id: String,
    pub claimant_subject: String,
    pub target_subject: String,
    pub system_id: String,
    pub status: ClaimStatus,
    #[serde(default)]
    pub basis_relationships: Vec<String>,
    pub consequence: String,
    #[serde(default)]
    pub evidence_refs: Vec<EvidenceRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimStatus {
    Candidate,
    Recognized,
    Contested,
    Excluded,
    Superseded,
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

pub fn validate_document(document: &GenesDocument) -> Vec<ValidationFinding> {
    let mut findings = Vec::new();
    require_non_empty(
        &mut findings,
        "document_id",
        "document.document_id",
        &document.document_id,
    );

    let mut subject_ids = HashSet::new();
    for subject in &document.subjects {
        require_non_empty(
            &mut findings,
            "subject_id",
            "subject.subject_id",
            &subject.subject_id,
        );
        require_non_empty(
            &mut findings,
            "subject_label",
            &subject.subject_id,
            &subject.label,
        );
        if !subject_ids.insert(subject.subject_id.as_str()) {
            findings.push(error(
                "duplicate_subject_id",
                &subject.subject_id,
                "subject id appears more than once",
            ));
        }
        if subject.evidence_refs.is_empty() {
            findings.push(warning(
                "subject_without_evidence",
                &subject.subject_id,
                "subject has no evidence reference",
            ));
        }
    }

    let mut system_ids = HashSet::new();
    for system in &document.inheritance_systems {
        require_non_empty(
            &mut findings,
            "system_id",
            "inheritance_system.system_id",
            &system.system_id,
        );
        require_non_empty(
            &mut findings,
            "system_label",
            &system.system_id,
            &system.label,
        );
        if !system_ids.insert(system.system_id.as_str()) {
            findings.push(error(
                "duplicate_system_id",
                &system.system_id,
                "inheritance system id appears more than once",
            ));
        }
        if system.rules.is_empty() {
            findings.push(warning(
                "system_without_rules",
                &system.system_id,
                "inheritance system has no rules",
            ));
        }
        for rule in &system.rules {
            require_non_empty(&mut findings, "rule_id", &system.system_id, &rule.rule_id);
            require_non_empty(
                &mut findings,
                "rule_description",
                &rule.rule_id,
                &rule.description,
            );
        }
    }

    let mut relationship_ids = HashSet::new();
    for relationship in &document.relationships {
        require_non_empty(
            &mut findings,
            "relationship_id",
            "relationship.relationship_id",
            &relationship.relationship_id,
        );
        if !relationship_ids.insert(relationship.relationship_id.as_str()) {
            findings.push(error(
                "duplicate_relationship_id",
                &relationship.relationship_id,
                "relationship id appears more than once",
            ));
        }
        check_subject_ref(
            &mut findings,
            &subject_ids,
            &relationship.relationship_id,
            &relationship.from_subject,
        );
        check_subject_ref(
            &mut findings,
            &subject_ids,
            &relationship.relationship_id,
            &relationship.to_subject,
        );
        for system_id in &relationship.active_under {
            if !system_ids.contains(system_id.as_str()) {
                findings.push(error(
                    "unknown_relationship_system",
                    &relationship.relationship_id,
                    &format!("relationship references unknown inheritance system `{system_id}`"),
                ));
            }
        }
        if relationship.evidence_refs.is_empty() {
            findings.push(warning(
                "relationship_without_evidence",
                &relationship.relationship_id,
                "relationship has no evidence reference",
            ));
        }
    }

    let mut claim_ids = HashSet::new();
    for claim in &document.succession_claims {
        require_non_empty(
            &mut findings,
            "claim_id",
            "succession_claim.claim_id",
            &claim.claim_id,
        );
        if !claim_ids.insert(claim.claim_id.as_str()) {
            findings.push(error(
                "duplicate_claim_id",
                &claim.claim_id,
                "succession claim id appears more than once",
            ));
        }
        check_subject_ref(
            &mut findings,
            &subject_ids,
            &claim.claim_id,
            &claim.claimant_subject,
        );
        check_subject_ref(
            &mut findings,
            &subject_ids,
            &claim.claim_id,
            &claim.target_subject,
        );
        if !system_ids.contains(claim.system_id.as_str()) {
            findings.push(error(
                "unknown_claim_system",
                &claim.claim_id,
                &format!(
                    "succession claim references unknown inheritance system `{}`",
                    claim.system_id
                ),
            ));
        }
        for relationship_id in &claim.basis_relationships {
            if !relationship_ids.contains(relationship_id.as_str()) {
                findings.push(error(
                    "unknown_basis_relationship",
                    &claim.claim_id,
                    &format!("claim references unknown relationship `{relationship_id}`"),
                ));
            }
        }
        require_non_empty(
            &mut findings,
            "claim_consequence",
            &claim.claim_id,
            &claim.consequence,
        );
        if claim.evidence_refs.is_empty() {
            findings.push(warning(
                "claim_without_evidence",
                &claim.claim_id,
                "succession claim has no evidence reference",
            ));
        }
    }

    findings
}

pub fn has_errors(findings: &[ValidationFinding]) -> bool {
    findings
        .iter()
        .any(|finding| finding.severity == FindingSeverity::Error)
}

fn check_subject_ref(
    findings: &mut Vec<ValidationFinding>,
    subject_ids: &HashSet<&str>,
    location: &str,
    subject_id: &str,
) {
    require_non_empty(findings, "subject_ref", location, subject_id);
    if !subject_id.trim().is_empty() && !subject_ids.contains(subject_id) {
        findings.push(error(
            "unknown_subject_ref",
            location,
            &format!("subject reference `{subject_id}` is not declared"),
        ));
    }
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
    fn complete_mixed_inheritance_document_has_no_errors() {
        let document = seed_document();
        assert!(!has_errors(&validate_document(&document)));
    }

    #[test]
    fn claims_must_reference_declared_systems() {
        let mut document = seed_document();
        document.succession_claims[0].system_id = "system:missing".to_string();
        let findings = validate_document(&document);
        assert!(findings
            .iter()
            .any(|finding| finding.code == "unknown_claim_system"));
        assert!(has_errors(&findings));
    }

    #[test]
    fn relationships_must_reference_declared_subjects() {
        let mut document = seed_document();
        document.relationships[0].to_subject = "person:unknown".to_string();
        let findings = validate_document(&document);
        assert!(findings
            .iter()
            .any(|finding| finding.code == "unknown_subject_ref"));
        assert!(has_errors(&findings));
    }

    fn seed_document() -> GenesDocument {
        GenesDocument {
            document_id: "genes:test".to_string(),
            subjects: vec![
                subject("person:mara", "Mara", SubjectKind::Person),
                subject("person:toma", "Toma", SubjectKind::Person),
                subject("person:ilan", "Ilan", SubjectKind::Person),
                subject("house:ash", "House Ash", SubjectKind::House),
            ],
            relationships: vec![
                relationship(
                    "relationship:adoptive-parent:mara-ilan",
                    "person:mara",
                    "person:ilan",
                    RelationshipKind::AdoptiveParent,
                    vec!["system:house-adoption"],
                ),
                relationship(
                    "relationship:biological-parent:toma-ilan",
                    "person:toma",
                    "person:ilan",
                    RelationshipKind::ContestedParentage,
                    vec!["system:bloodline"],
                ),
                relationship(
                    "relationship:house-member:ilan-ash",
                    "person:ilan",
                    "house:ash",
                    RelationshipKind::HouseMembership,
                    vec!["system:house-adoption"],
                ),
            ],
            inheritance_systems: vec![
                system(
                    "system:bloodline",
                    "Bloodline claims",
                    InheritanceKind::Bloodline,
                ),
                system(
                    "system:house-adoption",
                    "House adoption",
                    InheritanceKind::Adoption,
                ),
            ],
            succession_claims: vec![SuccessionClaim {
                claim_id: "claim:ilan-house-ash".to_string(),
                claimant_subject: "person:ilan".to_string(),
                target_subject: "house:ash".to_string(),
                system_id: "system:house-adoption".to_string(),
                status: ClaimStatus::Recognized,
                basis_relationships: vec!["relationship:house-member:ilan-ash".to_string()],
                consequence:
                    "Ilan inherits House Ash obligations through adoption rather than bloodline."
                        .to_string(),
                evidence_refs: vec![evidence("claim:ilan-house-ash")],
            }],
        }
    }

    fn subject(subject_id: &str, label: &str, kind: SubjectKind) -> SubjectRecord {
        SubjectRecord {
            subject_id: subject_id.to_string(),
            label: label.to_string(),
            kind,
            evidence_refs: vec![evidence(subject_id)],
            notes: Vec::new(),
        }
    }

    fn relationship(
        relationship_id: &str,
        from_subject: &str,
        to_subject: &str,
        kind: RelationshipKind,
        active_under: Vec<&str>,
    ) -> KinshipRelationship {
        KinshipRelationship {
            relationship_id: relationship_id.to_string(),
            from_subject: from_subject.to_string(),
            to_subject: to_subject.to_string(),
            kind,
            active_under: active_under.into_iter().map(str::to_string).collect(),
            evidence_refs: vec![evidence(relationship_id)],
            notes: Vec::new(),
        }
    }

    fn system(system_id: &str, label: &str, kind: InheritanceKind) -> InheritanceSystem {
        InheritanceSystem {
            system_id: system_id.to_string(),
            label: label.to_string(),
            kind,
            rules: vec![InheritanceRule {
                rule_id: format!("{system_id}:rule:primary"),
                description: "Declared relationships define precedence for this seed.".to_string(),
                precedence: Some(1),
            }],
            evidence_refs: vec![evidence(system_id)],
        }
    }

    fn evidence(anchor: &str) -> EvidenceRef {
        EvidenceRef {
            source_id: "seed".to_string(),
            path: "fixtures\\seed-genes.json".to_string(),
            anchor: Some(anchor.to_string()),
        }
    }
}
