use rite_core::{has_errors, validate_document, FindingSeverity, RiteDocument};
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

pub const MAX_REQUEST_BYTES: usize = 1_048_576;
const MAX_DOCUMENT_BYTES: usize = 262_144;
const MAX_REPORT_BYTES: usize = 2_097_152;
const SCOPE: &str = "Original native structural ritual-record checks only. RITE records metadata; no religious truth, theology, law, adjudication, cultural prescription, historical interpretation, evidence authentication, rubric score, capability promotion, consumer adoption or publication approval follows. Nested IDs, reference contents and calendar/access/activation semantics remain unchecked where native rules leave them unchecked. Extra fields retain native ignored semantics and remain in original source.";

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

fn admit_document(document: &RiteDocument) -> Result<(), Value> {
    let obligations: usize = document.rites.iter().map(|r| r.obligations.len()).sum();
    let taboos: usize = document.rites.iter().map(|r| r.taboos.len()).sum();
    let places: usize = document.rites.iter().map(|r| r.sacred_places.len()).sum();
    let events: usize = document.rites.iter().map(|r| r.calendar_events.len()).sum();
    let evidence: usize = document.rites.iter().map(|r| r.evidence_refs.len()).sum();
    if document.rites.len() > 256
        || obligations > 1024
        || taboos > 1024
        || places > 1024
        || events > 1024
        || evidence > 4096
    {
        return Err(issue("refused", "admission", "Limits: 256 rites, 1024 obligations/taboos/sacred places/calendar events, 4096 evidence references"));
    }
    let mut ids = vec![document.document_id.as_str()];
    let mut scalars = Vec::new();
    for rite in &document.rites {
        ids.push(rite.rite_id.as_str());
        scalars.push(rite.label.as_str());
        for item in &rite.obligations {
            ids.push(item.obligation_id.as_str());
            scalars.push(item.description.as_str());
        }
        for item in &rite.taboos {
            ids.push(item.taboo_id.as_str());
            scalars.push(item.boundary.as_str());
        }
        for item in &rite.sacred_places {
            ids.push(item.place_id.as_str());
            scalars.push(item.label.as_str());
            scalars.extend(item.access_note.as_deref());
        }
        for item in &rite.calendar_events {
            ids.push(item.event_id.as_str());
            scalars.extend([item.timing.as_str(), item.activates.as_str()]);
        }
        for item in &rite.evidence_refs {
            ids.push(item.source_id.as_str());
            scalars.push(item.path.as_str());
            scalars.extend(item.anchor.as_deref());
        }
    }
    if ids.iter().any(|id| id.len() > 256) || scalars.iter().any(|text| text.len() > 16_384) {
        return Err(issue(
            "refused",
            "admission",
            "Limits: 256 UTF-8 bytes per identifier and 16 KiB per other string",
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
    let parsed: Result<RiteDocument, serde_json::Error> =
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
        "rites":document.rites.len(),
        "obligations":document.rites.iter().map(|s|s.obligations.len()).sum::<usize>(),
        "taboos":document.rites.iter().map(|s|s.taboos.len()).sum::<usize>(),
        "sacred_places":document.rites.iter().map(|s|s.sacred_places.len()).sum::<usize>(),
        "calendar_events":document.rites.iter().map(|s|s.calendar_events.len()).sum::<usize>(),
        "evidence_refs":document.rites.iter().map(|s|s.evidence_refs.len()).sum::<usize>()}),
    )
}

#[wasm_bindgen]
pub fn engine_info() -> String {
    json!({"scope":SCOPE,"request_bytes":MAX_REQUEST_BYTES,"document_bytes":MAX_DOCUMENT_BYTES,
        "report_bytes":MAX_REPORT_BYTES,"rites":256,"obligations":1024,"taboos":1024,"sacred_places":1024,"calendar_events":1024,"evidence_refs":4096,"identifier_utf8_bytes":256,"other_string_utf8_bytes":16384,"ignored_fields":1024})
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
