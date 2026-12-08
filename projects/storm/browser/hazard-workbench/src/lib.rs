use serde::Deserialize;
use serde_json::{json, Value};
use storm_core::{has_errors, validate_document, FindingSeverity, StormDocument};
use wasm_bindgen::prelude::*;
pub const MAX_REQUEST_BYTES: usize = 1_048_576;
const MAX_DOCUMENT_BYTES: usize = 262_144;
const MAX_REPORT_BYTES: usize = 2_097_152;
const SCOPE:&str="Original native structural weather/hazard/preparedness/recovery record checks only. No forecast certainty, climate prediction, emergency advice, safety approval, universal preparedness, source authentication, rubric score, capability promotion, consumer adoption or publication approval follows. Timing, evidence, preparation effectiveness and downstream handoffs remain supplied and unverified. Native-unchecked nested IDs, profile label and non-weather evidence presence remain unchecked. Extra fields retain native ignored semantics and original source.";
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
    json!({"kind":"error","phase":"document","message":error.to_string(),"native_error_debug":format!("{error:?}"),"scope":SCOPE})
}
fn admit_document(d: &StormDocument) -> Result<(), Value> {
    let signals: usize = d.weather_systems.iter().map(|r| r.signals.len()).sum();
    let affected: usize = d
        .hazard_events
        .iter()
        .map(|r| r.affected_systems.len())
        .sum();
    let evidence: usize = d
        .weather_systems
        .iter()
        .map(|r| r.evidence_refs.len())
        .sum::<usize>()
        + d.hazard_events
            .iter()
            .map(|r| r.evidence_refs.len())
            .sum::<usize>()
        + d.preparedness_profiles
            .iter()
            .map(|r| r.evidence_refs.len())
            .sum::<usize>()
        + d.recovery_windows
            .iter()
            .map(|r| r.evidence_refs.len())
            .sum::<usize>();
    if [
        d.weather_systems.len(),
        d.hazard_events.len(),
        d.preparedness_profiles.len(),
        d.recovery_windows.len(),
    ]
    .iter()
    .any(|&n| n > 256)
        || signals > 1024
        || affected > 1024
        || evidence > 4096
    {
        return Err(issue("refused","admission","Limits: 256 each weather systems/hazards/profiles/windows; 1024 signals/affected handoffs; 4096 evidence references"));
    }
    let mut ids = vec![d.document_id.as_str()];
    let mut scalars = Vec::new();
    let mut refs = Vec::new();
    for r in &d.weather_systems {
        ids.push(r.system_id.as_str());
        scalars.extend([r.label.as_str(), r.seasonality.as_str()]);
        refs.extend(&r.evidence_refs);
        for signal in &r.signals {
            ids.push(signal.signal_id.as_str());
            scalars.push(signal.description.as_str());
            scalars.extend(signal.lead_time.as_deref());
        }
    }
    for r in &d.hazard_events {
        ids.extend([r.event_id.as_str(), r.weather_system.as_str()]);
        scalars.extend([
            r.label.as_str(),
            r.exposure.as_str(),
            r.consequence.as_str(),
        ]);
        refs.extend(&r.evidence_refs);
        for handoff in &r.affected_systems {
            scalars.push(handoff.handoff.as_str());
        }
    }
    for r in &d.preparedness_profiles {
        ids.extend([r.profile_id.as_str(), r.target_hazard.as_str()]);
        scalars.extend([
            r.label.as_str(),
            r.preparation.as_str(),
            r.tradeoff.as_str(),
        ]);
        refs.extend(&r.evidence_refs);
    }
    for r in &d.recovery_windows {
        ids.extend([r.window_id.as_str(), r.hazard_event.as_str()]);
        scalars.extend([
            r.timing.as_str(),
            r.recovery_action.as_str(),
            r.downstream_decision.as_str(),
        ]);
        refs.extend(&r.evidence_refs);
    }
    for reference in refs {
        ids.push(reference.source_id.as_str());
        scalars.push(reference.path.as_str());
        scalars.extend(reference.anchor.as_deref());
    }
    if ids.iter().any(|id| id.len() > 256) || scalars.iter().any(|text| text.len() > 16384) {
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
    let parsed: Result<StormDocument, serde_json::Error> =
        serde_ignored::deserialize(&mut deserializer, |path| {
            let path = path.to_string();
            if ignored_fields.len() >= 1024 || path.len() > 4096 {
                ignored_overflow = true;
            } else {
                ignored_fields.push(path);
            }
        });
    let d = parsed.map_err(native_error)?;
    deserializer.end().map_err(native_error)?;
    if ignored_overflow {
        return Err(issue(
            "refused",
            "admission",
            "Ignored metadata exceeds 1024 fields or 4096 bytes per path",
        ));
    }
    admit_document(&d)?;
    let findings = validate_document(&d);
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
        json!({"kind":"report","scope":SCOPE,"has_errors":has_errors(&findings),"errors":errors,"warnings":warnings,"findings":findings,"findings_json":findings_json,"ignored_fields":ignored_fields,"document_id":d.document_id,
 "weather_systems":d.weather_systems.len(),"hazard_events":d.hazard_events.len(),"preparedness_profiles":d.preparedness_profiles.len(),"recovery_windows":d.recovery_windows.len(),"signals":d.weather_systems.iter().map(|r|r.signals.len()).sum::<usize>(),"affected_systems":d.hazard_events.iter().map(|r|r.affected_systems.len()).sum::<usize>(),
 "evidence_refs":d.weather_systems.iter().map(|r|r.evidence_refs.len()).sum::<usize>()+d.hazard_events.iter().map(|r|r.evidence_refs.len()).sum::<usize>()+d.preparedness_profiles.iter().map(|r|r.evidence_refs.len()).sum::<usize>()+d.recovery_windows.iter().map(|r|r.evidence_refs.len()).sum::<usize>()}),
    )
}
#[wasm_bindgen]
pub fn engine_info() -> String {
    json!({"scope":SCOPE,"request_bytes":MAX_REQUEST_BYTES,"document_bytes":MAX_DOCUMENT_BYTES,"report_bytes":MAX_REPORT_BYTES,"weather_systems":256,"hazard_events":256,"preparedness_profiles":256,"recovery_windows":256,"signals":1024,"affected_systems":1024,"evidence_refs":4096,"identifier_utf8_bytes":256,"other_string_utf8_bytes":16384,"ignored_fields":1024}).to_string()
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
