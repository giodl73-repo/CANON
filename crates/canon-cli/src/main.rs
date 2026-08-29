use canon_core::{has_errors, validate_document, CanonDocument};
use std::{env, error::Error, fs, io, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let args = env::args().collect::<Vec<_>>();
    match args.as_slice() {
        [_, command, path] if command == "validate" => run_validate(Path::new(path))?,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: canon validate <canon-document.json>",
            )
            .into());
        }
    }
    Ok(())
}

fn run_validate(path: &Path) -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    let document = serde_json::from_str::<CanonDocument>(&text)?;
    let findings = validate_document(&document);
    println!("{}", serde_json::to_string_pretty(&findings)?);
    if has_errors(&findings) {
        std::process::exit(1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture_path(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("fixtures")
            .join(name)
    }

    #[test]
    fn cli_validation_reports_accepted_seed_fixture() {
        // CANON-PF-03: a fixture can prove a bounded consumer/probe shape,
        // but it is not a downstream adoption contract.
        let text = fs::read_to_string(fixture_path("seed-canon.json")).unwrap();
        let document = serde_json::from_str::<CanonDocument>(&text).unwrap();
        let findings = validate_document(&document);

        assert_eq!(serde_json::to_string_pretty(&findings).unwrap(), "[]");
        assert!(!has_errors(&findings));
    }

    #[test]
    fn cli_validation_reports_structured_failure() {
        let text = fs::read_to_string(fixture_path("fail-unknown-participant.json")).unwrap();
        let document = serde_json::from_str::<CanonDocument>(&text).unwrap();
        let findings = validate_document(&document);

        assert!(has_errors(&findings));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code, "unknown_event_participant");
        assert_eq!(findings[0].location, "dangling-event");
        assert_eq!(findings[0].severity, canon_core::FindingSeverity::Error);
    }
}
