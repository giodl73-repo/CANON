use std::io::{Read, Write};

fn main() {
    let mut bytes = Vec::new();
    let result = std::io::stdin()
        .take((canon_identity_workbench::MAX_REQUEST_BYTES + 1) as u64)
        .read_to_end(&mut bytes);
    let response = match result {
        Err(_) => canon_identity_workbench::refusal("Could not read request"),
        Ok(_) => match std::str::from_utf8(&bytes) {
            Ok(text) => canon_identity_workbench::evaluate(text),
            Err(_) => canon_identity_workbench::refusal("Request is not UTF-8"),
        },
    };
    std::io::stdout().write_all(response.as_bytes()).unwrap();
}
