use genes_core::{has_errors, validate_document, FindingSeverity, GenesDocument};
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

pub const MAX_REQUEST_BYTES: usize = 1_048_576;
const MAX_DOCUMENT_BYTES: usize = 262_144;
const MAX_REPORT_BYTES: usize = 2_097_152;
const SCOPE: &str = "Original native structural kinship/claim checks only. Multiple inheritance systems coexist without a universal biological tree or global ranking. Recognized/contested status and precedence are supplied, not legal inheritance, ritual legitimacy, genealogical truth, narrative/game/economic/geographic outcome, evidence authentication or consumer adoption approval. Declared records are parsed display data in input order, not normalized source or adjudication. Extra fields retain native ignored semantics and remain in original source.";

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

fn admit_document(document: &GenesDocument) -> Result<(), Value> {
    if document.subjects.len() > 256
        || document.relationships.len() > 256
        || document.inheritance_systems.len() > 256
        || document.succession_claims.len() > 256
    {
        return Err(issue(
            "refused",
            "admission",
            "Limits: 256 each subjects, relationships, inheritance systems and claims",
        ));
    }
    let rules: usize = document
        .inheritance_systems
        .iter()
        .map(|s| s.rules.len())
        .sum();
    let notes: usize = document
        .subjects
        .iter()
        .map(|s| s.notes.len())
        .sum::<usize>()
        + document
            .relationships
            .iter()
            .map(|r| r.notes.len())
            .sum::<usize>();
    let active: usize = document
        .relationships
        .iter()
        .map(|r| r.active_under.len())
        .sum();
    let basis: usize = document
        .succession_claims
        .iter()
        .map(|c| c.basis_relationships.len())
        .sum();
    let evidence: Vec<_> = document
        .subjects
        .iter()
        .flat_map(|s| s.evidence_refs.iter())
        .chain(
            document
                .relationships
                .iter()
                .flat_map(|r| r.evidence_refs.iter()),
        )
        .chain(
            document
                .inheritance_systems
                .iter()
                .flat_map(|s| s.evidence_refs.iter()),
        )
        .chain(
            document
                .succession_claims
                .iter()
                .flat_map(|c| c.evidence_refs.iter()),
        )
        .collect();
    if rules > 1024 || notes > 1024 || active > 2048 || basis > 2048 || evidence.len() > 4096 {
        return Err(issue("refused","admission","Limits: 1024 rules/notes, 2048 active-system/basis references, 4096 evidence references"));
    }
    let mut ids = vec![document.document_id.as_str()];
    let mut scalars = Vec::new();
    for s in &document.subjects {
        ids.push(s.subject_id.as_str());
        scalars.push(s.label.as_str());
        scalars.extend(s.notes.iter().map(String::as_str));
    }
    for s in &document.inheritance_systems {
        ids.push(s.system_id.as_str());
        scalars.push(s.label.as_str());
        for r in &s.rules {
            ids.push(r.rule_id.as_str());
            scalars.push(r.description.as_str());
        }
    }
    for r in &document.relationships {
        ids.extend([
            r.relationship_id.as_str(),
            r.from_subject.as_str(),
            r.to_subject.as_str(),
        ]);
        ids.extend(r.active_under.iter().map(String::as_str));
        scalars.extend(r.notes.iter().map(String::as_str));
    }
    for c in &document.succession_claims {
        ids.extend([
            c.claim_id.as_str(),
            c.claimant_subject.as_str(),
            c.target_subject.as_str(),
            c.system_id.as_str(),
        ]);
        ids.extend(c.basis_relationships.iter().map(String::as_str));
        scalars.push(c.consequence.as_str());
    }
    for e in evidence {
        ids.push(e.source_id.as_str());
        scalars.extend([e.path.as_str()]);
        scalars.extend(e.anchor.as_deref());
    }
    if ids.iter().any(|s| s.len() > 256) || scalars.iter().any(|s| s.len() > 16384) {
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
    let parsed: Result<GenesDocument, serde_json::Error> =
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
        "subjects":document.subjects.len(),"relationships":document.relationships.len(),
        "systems":document.inheritance_systems.len(),"claims":document.succession_claims.len(),
        "declared_systems":&document.inheritance_systems,"declared_claims":&document.succession_claims}),
    )
}

#[wasm_bindgen]
pub fn engine_info() -> String {
    json!({"scope":SCOPE,"request_bytes":MAX_REQUEST_BYTES,"document_bytes":MAX_DOCUMENT_BYTES,
        "report_bytes":MAX_REPORT_BYTES,"subjects":256,"relationships":256,"systems":256,"claims":256,
        "rules":1024,"notes":1024,"active_system_references":2048,"basis_references":2048,
        "evidence_refs":4096,"ignored_fields":1024,"identifier_utf8_bytes":256,"other_string_utf8_bytes":16384})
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
