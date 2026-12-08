"""Package exact complete tracked source and original notices from clean Git."""
import hashlib,html,json,shutil,subprocess,zipfile
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];P=R/'target/kinship-prototype/GENES';S=R/'target/kinship-release/GENES'
def run(*argv):return subprocess.check_output([str(x) for x in argv],cwd=R)
def sha(data):return hashlib.sha256(data).hexdigest()
def write(path,value):path.parent.mkdir(parents=True,exist_ok=True);path.write_text(json.dumps(value,indent=2)+'\n',encoding='utf-8',newline='\n')
def copy(source,dest):
    assert source.is_file() and not source.is_symlink(),source
    dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(source,dest)
assert not run('git','status','--porcelain').strip(),'Package only clean committed source'
run('python',B/'verify-foundation.py');head=run('git','rev-parse','HEAD').decode().strip();
prototype=json.loads((P/'build.json').read_text(encoding='utf-8'));assert prototype['commit']==head and not prototype['dirty']
assert prototype['wasm_sha256']==sha((P/'pkg/genes_kinship_workbench_bg.wasm').read_bytes())
core=json.loads((B/'.cache/core-qualification.json').read_text(encoding='utf-8'))
assert core['actual_memory_max_bytes']==67108864 and core['wasm_sha256']==prototype['wasm_sha256']
if S.exists():
    assert S.resolve().is_relative_to(R.resolve()/'target');shutil.rmtree(S)
S.mkdir(parents=True)
runtime=['index.html','style.css','app.js','worker.js','pkg/genes_kinship_workbench.js','pkg/genes_kinship_workbench_bg.wasm','pkg/package.json']
for name in runtime:
    if not name.startswith('pkg/'):assert run('git','show',head+':browser/kinship-workbench/web/'+name)==(P/name).read_bytes(),('Stale/non-Git web source',name)
    copy(P/name,S/name)
examples=[]
for path in sorted((P/'examples').rglob('*.json')):
    name=path.relative_to(P).as_posix();copy(path,S/name);examples.append(name)
assert len(examples)==4
source=[]
with zipfile.ZipFile(S/'source.zip','w',compression=zipfile.ZIP_DEFLATED,compresslevel=9) as archive:
    archive.comment=head.encode()
    entries=[]
    for item in run('git','ls-tree','-rz','--full-tree',head).split(b'\0'):
        if not item:continue
        info,path=item.split(b'\t',1);mode,kind,oid=info.decode().split();path=path.decode()
        assert kind=='blob' and mode in ['100644','100755'],path
        entries.append((mode,oid,path))
    batch=subprocess.run(['git','cat-file','--batch'],input=('\n'.join(oid for _,oid,_ in entries)+'\n').encode(),cwd=R,capture_output=True,check=True).stdout
    offset=0
    for mode,oid,path in entries:
        end=batch.index(b'\n',offset);header=batch[offset:end].split();assert header[0].decode()==oid and header[1]==b'blob'
        size=int(header[2]);data=batch[end+1:end+1+size];offset=end+size+2
        member=zipfile.ZipInfo('GENES-source/'+path,date_time=(1980,1,1,0,0,0));member.compress_type=zipfile.ZIP_DEFLATED;member.external_attr=int(mode,8)<<16;archive.writestr(member,data)
        source.append({'path':path,'mode':mode,'bytes':len(data),'sha256':sha(data)})
    assert offset==len(batch)
    member=zipfile.ZipInfo('GENES-source/.source-record.json',date_time=(1980,1,1,0,0,0));member.compress_type=zipfile.ZIP_DEFLATED;member.external_attr=0o100644<<16
    archive.writestr(member,json.dumps({'commit':head,'files':source},indent=2)+'\n')
write(S/'source-files.json',source)
for name,path in [('LICENSE','LICENSE'),('BUILD.md','browser/kinship-workbench/BUILD.md'),('SOURCE-SCOPE.md','browser/kinship-workbench/SOURCE-SCOPE.md')]:
    (S/name).write_bytes(run('git','show',head+':'+path))
metadata=json.loads(run('cargo','+1.95.0','metadata','--manifest-path','browser/kinship-workbench/Cargo.toml','--locked','--format-version','1','--filter-platform','wasm32-unknown-unknown'))
native_metadata=json.loads(run('cargo','+1.95.0','metadata','--locked','--format-version','1'))
merged={package['id']:package for package in metadata['packages']+native_metadata['packages']}
packages=[]
for package in sorted(merged.values(),key=lambda x:(x['name'],x['version'])):
    folder=Path(package['manifest_path']).parent;root=R if not package.get('source') else folder;notices=[];current=folder
    while True:
        notices.extend(p for p in current.iterdir() if p.is_file() and p.name.upper().startswith(('LICENSE','NOTICE','COPYRIGHT','UNLICENSE')))
        if current==root or root not in current.parents:break
        current=current.parent
    if package.get('license_file'):
        declared=folder/package['license_file'];assert declared.is_file(),declared;notices.append(declared)
    assert notices,('Missing original legal notice',package['name'])
    records=[]
    for index,notice in enumerate(sorted(set(notices))):
        dest=S/'licenses/dependencies'/(package['name']+'-'+package['version'])/(str(index)+'-'+notice.name)
        if notice.resolve().is_relative_to(R.resolve()):
            dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(run('git','show',head+':'+notice.relative_to(R).as_posix()))
        else:copy(notice,dest)
        records.append({'path':dest.relative_to(S).as_posix(),'sha256':sha(dest.read_bytes())})
    packages.append({'name':package['name'],'version':package['version'],'source':package.get('source') or 'GENES tracked source; software MIT, original non-software content CC BY-NC 4.0; see original split LICENSE','license_metadata_for_software':package['license'],'notices':records})
write(S/'dependencies.json',packages)
rust=Path(run('rustc','+1.95.0','--print','sysroot').decode().strip())/'share/doc/rust';copy(rust/'COPYRIGHT-library.html',S/'rust/COPYRIGHT-library.html');rust_notices=[]
for path in sorted((rust/'licenses').rglob('*')):
    if path.is_file():
        dest=S/'rust/licenses'/path.relative_to(rust/'licenses');copy(path,dest);rust_notices.append({'path':dest.relative_to(S).as_posix(),'sha256':sha(path.read_bytes())})
assert rust_notices
write(S/'rust/provenance.json',{'rustc':run('rustc','+1.95.0','-vV').decode().strip(),'notices':rust_notices,'copyright_sha256':sha((S/'rust/COPYRIGHT-library.html').read_bytes())})
full_archive='https://github.com/giodl73-repo/GENES/archive/'+head+'.zip'
legal=['<h1>GENES kinship-record workbench notices</h1><p>GENES, by Gio Della-Libera. Original software and ordinary technical documentation: MIT. Original non-software content: CC BY-NC 4.0. Prior grants and third-party terms remain intact. This artifact and complete source remain private; synthetic examples do not authenticate evidence or adjudicate kinship or inheritance.</p><p><a href="LICENSE">Exact original split grants</a> · <a href="SOURCE-SCOPE.md">Source and access scope</a> · <a href="source-files.json">Exact tracked source</a> · <a href="dependencies.json">Dependency record</a> · <a href="rust/COPYRIGHT-library.html">Rust runtime notices</a> · <a href="rust/provenance.json">Runtime provenance</a></p>']
for package in packages:
    legal.append('<h2>'+html.escape(package['name']+' '+package['version'])+'</h2><p>'+html.escape(package['license_metadata_for_software'] or 'See original notices')+'</p>')
    for notice in package['notices']:legal.append('<p><a href="'+html.escape(notice['path'])+'">'+html.escape(notice['path'])+'</a></p>')
(S/'licenses.html').write_text('<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>GENES kinship-record workbench licenses</title><body>'+''.join(legal)+'</body></html>',encoding='utf-8')
write(S/'build.json',{'schema':'genes.kinship-workbench.v1','commit':head,'repository':'https://github.com/giodl73-repo/GENES','full_git_archive':full_archive,'source_scope':'SOURCE-SCOPE.md','source_files':len(source),'source_zip_sha256':sha((S/'source.zip').read_bytes()),'wasm_sha256':sha((S/'pkg/genes_kinship_workbench_bg.wasm').read_bytes()),'rustc':run('rustc','+1.95.0','-vV').decode().strip(),'wasm_bindgen':'0.2.127','native_cli_controls':94,'native_wasm_reports':94,'admission_reports':16,'browser_cases':31,'runtime_files':runtime,'example_files':examples,'fixture_count':4,'actual_wasm_memory_max_bytes':67108864,'limits_and_semantics':'BUILD.md','dependency_groups':len(packages),'rust_notice_files':len(rust_notices),'access':'Private authenticated GitHub artifact; bind local serving to 127.0.0.1; no public deployment','scope':'Original structural subjects/relationships/systems/claims checks over supplied GENES JSON. No universal biological tree, global precedence ranking, heir selection, genealogical truth, legal inheritance, ritual legitimacy, source authentication, consumer adoption or publishing approval.'})
files=[{'path':p.relative_to(S).as_posix(),'bytes':p.stat().st_size,'sha256':sha(p.read_bytes())} for p in sorted(S.rglob('*')) if p.is_file() and p.name!='inventory.json']
runtime_bytes=sum((S/name).stat().st_size for name in runtime)
assert runtime_bytes<=1048576 and (S/'source.zip').stat().st_size<=4194304 and sum(x['bytes'] for x in files)<=16777216
write(S/'inventory.json',{'commit':head,'runtime_bytes':runtime_bytes,'files':files,'bytes_excluding_inventory':sum(x['bytes']for x in files)})
print(json.dumps({'site':str(S),'commit':head,'files':len(files)+1,'runtime_bytes':runtime_bytes,'source_files':len(source),'dependency_groups':len(packages),'rust_notices':len(rust_notices)}))
