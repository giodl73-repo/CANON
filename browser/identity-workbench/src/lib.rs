use canon_core::{has_errors, validate_document, CanonDocument, FindingSeverity};
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

pub const MAX_REQUEST_BYTES: usize = 1_048_576;
const MAX_DOCUMENT_BYTES: usize = 262_144;
const MAX_REPORT_BYTES: usize = 2_097_152;
const SCOPE: &str = "Native structural identity/continuity ledger checks only. Supplied ids, aliases, evidence paths/anchors and consequences are unverified. No identity equivalence, historical truth, source authentication, consumer adoption, publisher approval or downstream interpretation is established. Extra fields retain native ignored semantics and remain in the original source.";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    document: String,
}

fn issue(kind: &str, phase: &str, message: impl ToString) -> Value {
    json!({"kind":kind,"phase":phase,"message":message.to_string(),"scope":SCOPE})
}

pub fn refusal(message: &str) -> String {
    issue("refused", "admission", message).to_string()
}

fn native_error(error: serde_json::Error) -> Value {
    json!({"kind":"error","phase":"document","message":error.to_string(),
        "native_error_debug":format!("{error:?}"),"scope":SCOPE})
}

fn admit_document(document: &CanonDocument) -> Result<(), Value> {
    if document.entities.len() > 256 || document.events.len() > 256 {
        return Err(issue(
            "refused",
            "admission",
            "Limits: 256 entities and 256 events",
        ));
    }
    let aliases: usize = document.entities.iter().map(|e| e.aliases.len()).sum();
    let participants: usize = document.events.iter().map(|e| e.participants.len()).sum();
    let notes: usize = document.entities.iter().map(|e| e.notes.len()).sum();
    let evidence: usize = document
        .entities
        .iter()
        .map(|e| {
            e.evidence_refs.len()
                + e.aliases
                    .iter()
                    .map(|a| a.evidence_refs.len())
                    .sum::<usize>()
        })
        .sum::<usize>()
        + document
            .events
            .iter()
            .map(|e| e.evidence_refs.len())
            .sum::<usize>();
    if aliases > 1024 || participants > 2048 || notes > 1024 || evidence > 4096 {
        return Err(issue(
            "refused",
            "admission",
            "Limits: 1024 aliases/notes, 2048 participants, 4096 evidence references",
        ));
    }
    let mut scalars = vec![document.document_id.as_str()];
    let mut ids = Vec::new();
    for entity in &document.entities {
        ids.push(entity.canon_id.as_str());
        scalars.extend([entity.label.as_str()]);
        scalars.extend(entity.notes.iter().map(String::as_str));
        for reference in &entity.evidence_refs {
            scalars.extend([reference.source_id.as_str(), reference.path.as_str()]);
            scalars.extend(reference.anchor.as_deref());
        }
        for alias in &entity.aliases {
            scalars.push(alias.value.as_str());
            for reference in &alias.evidence_refs {
                scalars.extend([reference.source_id.as_str(), reference.path.as_str()]);
                scalars.extend(reference.anchor.as_deref());
            }
        }
    }
    for event in &document.events {
        ids.push(event.event_id.as_str());
        ids.extend(event.participants.iter().map(String::as_str));
        scalars.extend([event.title.as_str(), event.consequence.as_str()]);
        scalars.extend(event.time_label.as_deref());
        for reference in &event.evidence_refs {
            scalars.extend([reference.source_id.as_str(), reference.path.as_str()]);
            scalars.extend(reference.anchor.as_deref());
        }
    }
    if ids.iter().any(|id| id.len() > 256) || scalars.iter().any(|text| text.len() > 16_384) {
        return Err(issue(
            "refused",
            "admission",
            "Limits: 256 UTF-8 bytes per entity/event/participant id and 16 KiB per other string",
        ));
    }
    Ok(())
}

fn report(input: &str) -> Result<Value, Value> {
    let request: Request = serde_json::from_str(input).map_err(|e| issue("error", "request", e))?;
    if request.document.len() > MAX_DOCUMENT_BYTES {
        return Err(issue("refused", "admission", "Document exceeds 256 KiB"));
    }
    let mut ignored_fields = Vec::new();
    let mut ignored_overflow = false;
    let mut deserializer = serde_json::Deserializer::from_str(&request.document);
    let parsed: Result<CanonDocument, serde_json::Error> =
        serde_ignored::deserialize(&mut deserializer, |path| {
            let path = path.to_string();
            if ignored_fields.len() >= 1024 || path.len() > 4096 {
                ignored_overflow = true;
            } else {
                ignored_fields.push(path);
            }
        });
    let document = parsed.map_err(native_error)?;
    deserializer.end().map_err(native_error)?;
    if ignored_overflow {
        return Err(issue(
            "refused",
            "admission",
            "Ignored metadata exceeds 1024 fields or 4096 bytes per path",
        ));
    }
    admit_document(&document)?;
    let findings = validate_document(&document);
    let findings_json = serde_json::to_string_pretty(&findings).map_err(native_error)?;
    let errors = findings
        .iter()
        .filter(|f| f.severity == FindingSeverity::Error)
        .count();
    let warnings = findings
        .iter()
        .filter(|f| f.severity == FindingSeverity::Warning)
        .count();
    Ok(
        json!({"kind":"report","scope":SCOPE,"has_errors":has_errors(&findings),
        "errors":errors,"warnings":warnings,"findings":findings,"findings_json":findings_json,
        "ignored_fields":ignored_fields,"document_id":document.document_id,
        "entities":document.entities.len(),"events":document.events.len()}),
    )
}

#[wasm_bindgen]
pub fn engine_info() -> String {
    json!({"scope":SCOPE,"request_bytes":MAX_REQUEST_BYTES,"document_bytes":MAX_DOCUMENT_BYTES,
        "report_bytes":MAX_REPORT_BYTES,"entities":256,"events":256,"aliases":1024,
        "participants":2048,"evidence_refs":4096,"ignored_fields":1024})
    .to_string()
}

#[wasm_bindgen]
pub fn evaluate(input: &str) -> String {
    if input.len() > MAX_REQUEST_BYTES {
        return refusal("Request exceeds 1 MiB");
    }
    let result = report(input).unwrap_or_else(|issue| issue).to_string();
    if result.len() > MAX_REPORT_BYTES {
        refusal("Report exceeds 2 MiB")
    } else {
        result
    }
}
