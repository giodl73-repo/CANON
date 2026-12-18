"""Preserve the original validator, CLI, fixtures, pins, policy and grants."""
import hashlib,json
from pathlib import Path

B=Path(__file__).resolve().parent;R=B.parents[1]
record=json.loads((B/'native-foundation.json').read_text(encoding='utf-8'))
for file in record['files']:
    # Canonical Git text may have CRLF checkout bytes on Windows. This guards
    # source content; opened caller input bytes are retained independently.
    data=(R/file['path']).read_bytes().replace(b'\r\n',b'\n')
    if 'bick_metadata_sha256' in file:
        assert hashlib.sha256(data).hexdigest() == file['bick_metadata_sha256'], file['path']
        roles = {'-cli/Cargo.toml': 'binary', '-core/Cargo.toml': 'implementation'}
        role = next((role for ending, role in roles.items() if file['path'].endswith(ending)), None)
        assert role is not None, file['path']
        suffix = f'\n[package.metadata.bick]\nrole = "{role}"\n'.encode()
        assert data.endswith(suffix), file['path']
        data = data[:-len(suffix)]
    assert hashlib.sha256(data).hexdigest() == file['sha256'], file['path']
assert hashlib.sha256((B/'original-cli-controls.json').read_bytes()).hexdigest()==record['frozen_cli_sha256']
print(f"{len(record['files'])} original source/fixture/pin/grant entries and frozen CLI custody match")
