use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanonDocument {
    pub document_id: String,
    #[serde(default)]
    pub entities: Vec<CanonEntity>,
    #[serde(default)]
    pub events: Vec<ContinuityEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanonEntity {
    pub canon_id: String,
    pub kind: EntityKind,
    pub label: String,
    #[serde(default)]
    pub aliases: Vec<Alias>,
    #[serde(default)]
    pub evidence_refs: Vec<EvidenceRef>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Person,
    Place,
    Work,
    Concept,
    Institution,
    Facility,
    Material,
    Repo,
    Project,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alias {
    pub value: String,
    pub scope: AliasScope,
    #[serde(default)]
    pub evidence_refs: Vec<EvidenceRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AliasScope {
    Exact,
    Transliteration,
    HistoricalName,
    LocalName,
    Abbreviation,
    FormerName,
    RelatedButDistinct,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContinuityEvent {
    pub event_id: String,
    pub title: String,
    pub event_kind: EventKind,
    #[serde(default)]
    pub time_label: Option<String>,
    #[serde(default)]
    pub participants: Vec<String>,
    #[serde(default)]
    pub evidence_refs: Vec<EvidenceRef>,
    pub consequence: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    IdentityDecision,
    HistoricalEvent,
    ProjectDecision,
    SourceBackfill,
    SchemaChange,
    DependencyChange,
    Publication,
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

pub fn validate_document(document: &CanonDocument) -> Vec<ValidationFinding> {
    let mut findings = Vec::new();
    require_non_empty(
        &mut findings,
        "document_id",
        "document.document_id",
        &document.document_id,
    );

    let entity_ids = document
        .entities
        .iter()
        .map(|entity| entity.canon_id.as_str())
        .collect::<HashSet<_>>();
    let mut seen_entity_ids = HashSet::new();
    let mut seen_event_ids = HashSet::new();

    for entity in &document.entities {
        require_non_empty(
            &mut findings,
            "entity_id",
            "entity.canon_id",
            &entity.canon_id,
        );
        require_non_empty(
            &mut findings,
            "entity_label",
            &entity.canon_id,
            &entity.label,
        );
        if !seen_entity_ids.insert(entity.canon_id.as_str()) {
            findings.push(error(
                "duplicate_entity_id",
                &entity.canon_id,
                "canonical entity id appears more than once",
            ));
        }
        if entity.evidence_refs.is_empty() {
            findings.push(warning(
                "entity_without_evidence",
                &entity.canon_id,
                "canonical entity has no evidence reference",
            ));
        }
        for alias in &entity.aliases {
            require_non_empty(&mut findings, "alias_value", &entity.canon_id, &alias.value);
            if alias.scope == AliasScope::RelatedButDistinct && alias.evidence_refs.is_empty() {
                findings.push(warning(
                    "distinct_alias_without_evidence",
                    &entity.canon_id,
                    "related-but-distinct aliases should carry evidence",
                ));
            }
        }
    }

    for event in &document.events {
        require_non_empty(&mut findings, "event_id", "event.event_id", &event.event_id);
        require_non_empty(&mut findings, "event_title", &event.event_id, &event.title);
        require_non_empty(
            &mut findings,
            "event_consequence",
            &event.event_id,
            &event.consequence,
        );
        if !seen_event_ids.insert(event.event_id.as_str()) {
            findings.push(error(
                "duplicate_event_id",
                &event.event_id,
                "continuity event id appears more than once",
            ));
        }
        for participant in &event.participants {
            if !entity_ids.contains(participant.as_str()) {
                findings.push(error(
                    "unknown_event_participant",
                    &event.event_id,
                    &format!("event participant `{participant}` is not a canonical entity"),
                ));
            }
        }
        if event.evidence_refs.is_empty() {
            findings.push(warning(
                "event_without_evidence",
                &event.event_id,
                "continuity event has no evidence reference",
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

    fn evidence() -> EvidenceRef {
        EvidenceRef {
            source_id: "tracker-roadmap".to_string(),
            path: "TRACKER.md".to_string(),
            anchor: Some("candidate".to_string()),
        }
    }

    #[test]
    fn valid_document_has_no_errors() {
        // CANON-PF-01/CANON-PF-02: exact aliases and continuity events remain
        // evidence-backed records, not overmerged identities or interpretations.
        let document = CanonDocument {
            document_id: "seed".to_string(),
            entities: vec![CanonEntity {
                canon_id: "repo:canon".to_string(),
                kind: EntityKind::Repo,
                label: "CANON".to_string(),
                aliases: vec![Alias {
                    value: "canonical identity and continuity system".to_string(),
                    scope: AliasScope::Exact,
                    evidence_refs: vec![evidence()],
                }],
                evidence_refs: vec![evidence()],
                notes: vec!["THREAD-style continuity lives inside CANON.".to_string()],
            }],
            events: vec![ContinuityEvent {
                event_id: "canon-adopted".to_string(),
                title: "CANON adopted as combined identity and continuity repo".to_string(),
                event_kind: EventKind::ProjectDecision,
                time_label: Some("2026-05-17".to_string()),
                participants: vec!["repo:canon".to_string()],
                evidence_refs: vec![evidence()],
                consequence: "CANON owns entity canon plus event canon.".to_string(),
            }],
        };

        assert!(!has_errors(&validate_document(&document)));
    }

    #[test]
    fn event_participants_must_reference_entities() {
        // CANON-PF-02: continuity events must stay tied to canonical entities
        // before downstream repos interpret the event.
        let document = CanonDocument {
            document_id: "seed".to_string(),
            entities: Vec::new(),
            events: vec![ContinuityEvent {
                event_id: "dangling".to_string(),
                title: "Dangling event".to_string(),
                event_kind: EventKind::ProjectDecision,
                time_label: None,
                participants: vec!["missing".to_string()],
                evidence_refs: vec![evidence()],
                consequence: "Should fail validation.".to_string(),
            }],
        };

        let findings = validate_document(&document);

        assert!(findings
            .iter()
            .any(|finding| finding.code == "unknown_event_participant"));
        assert!(has_errors(&findings));
    }
}
