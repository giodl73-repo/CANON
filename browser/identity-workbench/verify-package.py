"""Verify a packaged or authenticated-downloaded private demo, including all bytes."""
import argparse, hashlib, io, json, urllib.parse, urllib.request, zipfile
from html.parser import HTMLParser
from pathlib import Path

B = Path(__file__).resolve().parent
p = argparse.ArgumentParser()
p.add_argument('--site', type=Path, default=B.parents[1]/'target/identity-release/CANON')
p.add_argument('--base-url')
a = p.parse_args()
site = a.site.resolve()
inventory = json.loads((site/'inventory.json').read_text(encoding='utf-8'))
expected = {x['path']: x for x in inventory['files']}
assert len(expected) == len(inventory['files'])
assert {x.relative_to(site).as_posix() for x in site.rglob('*') if x.is_file()} == set(expected)|{'inventory.json'}
def read(name):
    assert (site/name).resolve().is_relative_to(site), name
    data = (site/name).read_bytes()
    if a.base_url:
        with urllib.request.urlopen(urllib.parse.urljoin(a.base_url, name), timeout=15) as response:
            assert response.status == 200
            assert response.read() == data, ('Served byte mismatch', name)
    return data
def sha(data): return hashlib.sha256(data).hexdigest()
read('inventory.json')
for name, row in expected.items():
    data = read(name)
    assert len(data) == row['bytes'] and sha(data) == row['sha256'], name
build = json.loads(read('build.json'))
assert build['commit'] == inventory['commit']
assert sha(read('source.zip')) == build['source_zip_sha256']
assert sha(read('pkg/canon_identity_workbench_bg.wasm')) == build['wasm_sha256']
source = json.loads(read('source-files.json'))
with zipfile.ZipFile(io.BytesIO(read('source.zip'))) as archive:
    assert archive.comment.decode() == build['commit']
    assert len(archive.namelist()) == len(source)+1
    record = json.loads(archive.read('CANON-source/.source-record.json'))
    assert record == {'commit': build['commit'], 'files': source}
    for row in source:
        name = 'CANON-source/'+row['path']
        data = archive.read(name)
        assert len(data) == row['bytes'] and sha(data) == row['sha256'], name
        info = archive.getinfo(name)
        assert info.date_time == (1980, 1, 1, 0, 0, 0)
        assert info.external_attr >> 16 == int(row['mode'], 8)
    assert archive.read('CANON-source/LICENSE') == read('LICENSE')
    foundation = json.loads(archive.read('CANON-source/browser/identity-workbench/native-foundation.json'))
    assert sha(read('LICENSE')) == next(x['git_sha256'] for x in foundation['files'] if x['path']=='LICENSE')
for package in json.loads(read('dependencies.json')):
    assert package['notices']
    for notice in package['notices']:
        assert sha(read(notice['path'])) == notice['sha256']
runtime = json.loads(read('rust/provenance.json'))
for notice in runtime['notices']:
    assert sha(read(notice['path'])) == notice['sha256']
assert sha(read('rust/COPYRIGHT-library.html')) == runtime['copyright_sha256']
class Links(HTMLParser):
    def handle_starttag(self, tag, attrs):
        for key, value in attrs:
            if key not in ('href', 'src') or urllib.parse.urlparse(value).scheme or value.startswith('#'):
                continue
            assert urllib.parse.unquote(value.split('#')[0]) in expected, ('Missing artifact route', value)
for page in ('index.html', 'licenses.html'):
    Links().feed(read(page).decode('utf-8'))
result = dict(commit=build['commit'], files=len(expected)+1, bytes=inventory['bytes_excluding_inventory'],
              source_files=len(source), dependencies=build['dependency_groups'], rust_notices=build['rust_notice_files'],
              served_all_bytes=bool(a.base_url), source_license_git_bytes_exact=True)
(B/'.cache').mkdir(exist_ok=True)
(B/'.cache/package-qualification.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8',newline='\n')
print(json.dumps(result))
