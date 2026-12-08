use flora_core::{has_errors, validate_document, FindingSeverity, FloraDocument};
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

pub const MAX_REQUEST_BYTES: usize = 1_048_576;
const MAX_DOCUMENT_BYTES: usize = 262_144;
const MAX_REPORT_BYTES: usize = 2_097_152;
const SCOPE: &str = "Original native structural plant-record checks only. Evidence contents, botanical/biological claims and habitat fit remain supplied and unverified. No farming/forest/botany/medicine/disease simulation, medicinal guidance, rubric score, capability promotion, source authentication, consumer-fit/adoption, downstream mechanics/prices/geography/cultural interpretation or publication approval follows. Extra fields retain native ignored semantics and remain in original source.";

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

fn admit_document(document: &FloraDocument) -> Result<(), Value> {
    let habitats: usize = document.plants.iter().map(|s| s.habitats.len()).sum();
    let cycles: usize = document.plants.iter().map(|s| s.cycles.len()).sum();
    let uses_or_threats: usize = document
        .plants
        .iter()
        .map(|s| s.uses_or_threats.len())
        .sum();
    let evidence: usize = document.plants.iter().map(|s| s.evidence_refs.len()).sum();
    if document.plants.len() > 256
        || habitats > 1024
        || cycles > 1024
        || uses_or_threats > 1024
        || evidence > 4096
    {
        return Err(issue(
            "refused",
            "admission",
            "Limits: 256 plants, 1024 habitats/cycles/uses_or_threats, 4096 evidence references",
        ));
    }
    let mut ids = vec![document.document_id.as_str()];
    let mut scalars = Vec::new();
    for plant in &document.plants {
        ids.push(plant.plant_id.as_str());
        scalars.push(plant.label.as_str());
        for habitat in &plant.habitats {
            ids.push(habitat.habitat_id.as_str());
            scalars.push(habitat.label.as_str());
            scalars.extend(habitat.constraint.as_deref());
        }
        for behavior in &plant.cycles {
            ids.push(behavior.cycle_id.as_str());
            scalars.push(behavior.description.as_str());
        }
        for pressure in &plant.uses_or_threats {
            ids.push(pressure.use_id.as_str());
            scalars.push(pressure.downstream_effect.as_str());
        }
        for reference in &plant.evidence_refs {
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
    let parsed: Result<FloraDocument, serde_json::Error> =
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
        "plants":document.plants.len(),
        "habitats":document.plants.iter().map(|s|s.habitats.len()).sum::<usize>(),
        "cycles":document.plants.iter().map(|s|s.cycles.len()).sum::<usize>(),
        "uses_or_threats":document.plants.iter().map(|s|s.uses_or_threats.len()).sum::<usize>(),
        "evidence_refs":document.plants.iter().map(|s|s.evidence_refs.len()).sum::<usize>()}),
    )
}

#[wasm_bindgen]
pub fn engine_info() -> String {
    json!({"scope":SCOPE,"request_bytes":MAX_REQUEST_BYTES,"document_bytes":MAX_DOCUMENT_BYTES,
        "report_bytes":MAX_REPORT_BYTES,"plants":256,"habitats":1024,"cycles":1024,
        "uses_or_threats":1024,"evidence_refs":4096,"identifier_utf8_bytes":256,"other_string_utf8_bytes":16384,"ignored_fields":1024})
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
