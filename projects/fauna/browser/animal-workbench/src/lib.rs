use fauna_core::{has_errors, validate_document, FaunaDocument, FindingSeverity};
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

pub const MAX_REQUEST_BYTES: usize = 1_048_576;
const MAX_DOCUMENT_BYTES: usize = 262_144;
const MAX_REPORT_BYTES: usize = 2_097_152;
const SCOPE: &str = "Original native structural animal-record checks only. Evidence contents and ecological/biological claims remain supplied and unverified. No ecology simulation, rubric score, supported-capability promotion, source authentication, consumer readiness/adoption, game mechanics, geography, prices, cultural interpretation or publication approval is established. Extra fields retain native ignored semantics and remain in original source.";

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

fn admit_document(document: &FaunaDocument) -> Result<(), Value> {
    let habitats: usize = document.species.iter().map(|s| s.habitats.len()).sum();
    let behaviors: usize = document.species.iter().map(|s| s.behaviors.len()).sum();
    let pressures: usize = document.species.iter().map(|s| s.pressures.len()).sum();
    let evidence: usize = document.species.iter().map(|s| s.evidence_refs.len()).sum();
    if document.species.len() > 256
        || habitats > 1024
        || behaviors > 1024
        || pressures > 1024
        || evidence > 4096
    {
        return Err(issue(
            "refused",
            "admission",
            "Limits: 256 species, 1024 habitats/behaviors/pressures, 4096 evidence references",
        ));
    }
    let mut ids = vec![document.document_id.as_str()];
    let mut scalars = Vec::new();
    for species in &document.species {
        ids.push(species.species_id.as_str());
        scalars.push(species.label.as_str());
        for habitat in &species.habitats {
            ids.push(habitat.habitat_id.as_str());
            scalars.push(habitat.label.as_str());
            scalars.extend(habitat.season.as_deref());
        }
        for behavior in &species.behaviors {
            ids.push(behavior.behavior_id.as_str());
            scalars.push(behavior.description.as_str());
        }
        for pressure in &species.pressures {
            ids.push(pressure.pressure_id.as_str());
            scalars.push(pressure.downstream_effect.as_str());
        }
        for reference in &species.evidence_refs {
            ids.push(reference.source_id.as_str());
            scalars.push(reference.path.as_str());
            scalars.extend(reference.anchor.as_deref());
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
    let parsed: Result<FaunaDocument, serde_json::Error> =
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
        "species":document.species.len(),
        "habitats":document.species.iter().map(|s|s.habitats.len()).sum::<usize>(),
        "behaviors":document.species.iter().map(|s|s.behaviors.len()).sum::<usize>(),
        "pressures":document.species.iter().map(|s|s.pressures.len()).sum::<usize>(),
        "evidence_refs":document.species.iter().map(|s|s.evidence_refs.len()).sum::<usize>()}),
    )
}

#[wasm_bindgen]
pub fn engine_info() -> String {
    json!({"scope":SCOPE,"request_bytes":MAX_REQUEST_BYTES,"document_bytes":MAX_DOCUMENT_BYTES,
        "report_bytes":MAX_REPORT_BYTES,"species":256,"habitats":1024,"behaviors":1024,
        "pressures":1024,"evidence_refs":4096,"identifier_utf8_bytes":256,"other_string_utf8_bytes":16384,"ignored_fields":1024})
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
