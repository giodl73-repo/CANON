"""Stage a local private preview; final authenticated artifact custody is separate."""
import argparse,copy,hashlib,json,os,shutil,subprocess,zipfile
from pathlib import Path

p=argparse.ArgumentParser();p.add_argument('--bindgen',required=True,type=Path);p.add_argument('--native-profile',default='dev',choices=['dev','canon-replay']);a=p.parse_args()
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';S=R/'target/identity-prototype/CANON'
subprocess.run(['python',str(B/'build-core.py'),'--bindgen',str(a.bindgen.resolve()),'--native-profile',a.native_profile],cwd=R,check=True)
if S.exists():
    assert S.resolve().is_relative_to(R.resolve()/'target');shutil.rmtree(S)
shutil.copytree(B/'web',S);shutil.copytree(C/'web',S/'pkg')
reference={'source_id':'synthetic:register','path':'illustration-only.txt','anchor':'example'}
example={'document_id':'demo:harbor-ledger','entities':[
    {'canon_id':'place:harbor','kind':'place','label':'North Harbor','aliases':[{'value':'Old Harbor','scope':'historical_name','evidence_refs':[reference]}],'evidence_refs':[reference],'notes':['Synthetic example; no external source is resolved.']},
    {'canon_id':'project:beacon','kind':'project','label':'Beacon Catalog','evidence_refs':[reference]}],
    'events':[{'event_id':'event:catalog-name','title':'Earlier label retained','event_kind':'project_decision','time_label':'illustrative date','participants':['place:harbor','project:beacon'],'evidence_refs':[reference],'consequence':'The ledger records a descriptive naming decision; consumers retain interpretation.'}]}
examples={'example':example}
warnings=copy.deepcopy(example);warnings['entities'][0]['evidence_refs']=[];warnings['entities'][0]['aliases'][0].update(scope='related_but_distinct',evidence_refs=[]);examples['warnings']=warnings
dangling=copy.deepcopy(example);dangling['events'][0]['participants'].append('place:missing');examples['dangling']=dangling
metadata=copy.deepcopy(example);metadata['publisher_approved']=True;metadata['entities'][0]['unvalidated_confidence']='supplied';examples['metadata']=metadata
for name,data in examples.items():
    path=S/'examples'/f'{name}.json';path.parent.mkdir(exist_ok=True);path.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n',encoding='utf-8',newline='\n')
for source,dest in [(R/'LICENSE',S/'LICENSE'),(B/'BUILD.md',S/'BUILD.md')]:shutil.copyfile(source,dest)
source_record=R/'.source-record.json'
if source_record.exists():
    snapshot=json.loads(source_record.read_text(encoding='utf-8'));paths=[x['path'] for x in snapshot['files']]+['.source-record.json']
    for item in snapshot['files']:
        assert (R/item['path']).resolve().is_relative_to(R.resolve())
        assert hashlib.sha256((R/item['path']).read_bytes()).hexdigest()==item['sha256'],item['path']
    commit=snapshot['commit'];dirty=False
else:
    paths=subprocess.check_output(['git','ls-files','--cached','--others','--exclude-standard','-z'],cwd=R).decode('utf-8').split('\0')
    commit=subprocess.check_output(['git','rev-parse','HEAD'],cwd=R).decode().strip()
    dirty=bool(subprocess.check_output(['git','status','--porcelain'],cwd=R))
if not dirty and not source_record.exists():
    for name in ['index.html','style.css','app.js','worker.js']:
        (S/name).write_bytes(subprocess.check_output(['git','show',commit+':browser/identity-workbench/web/'+name],cwd=R))
    (S/'LICENSE').write_bytes(subprocess.check_output(['git','show',commit+':LICENSE'],cwd=R))
shutil.copyfile(B/'SOURCE-SCOPE.md',S/'SOURCE-SCOPE.md')
(S/'licenses.html').write_text('<!doctype html><html lang="en"><meta charset="utf-8"><title>CANON preview notices status</title><h1>Development preview</h1><p>Complete original dependency/runtime notices are added by package-private.py before final artifact admission.</p><a href="LICENSE">Original split grants</a></html>',encoding='utf-8',newline='\n')
with zipfile.ZipFile(S/'source.zip','w',zipfile.ZIP_DEFLATED) as archive:
    for name in sorted(filter(None,paths)):
        if (R/name).is_file():archive.write(R/name,'CANON/'+name)
record=dict(commit=commit,
    dirty=dirty,
    status='private local preview; full demo/source/notices/authenticated delivery qualification remains open',
    access='CANON repository authentication required for distribution; no public deployment',
    wasm_bytes=(S/'pkg/canon_identity_workbench_bg.wasm').stat().st_size,
    wasm_sha256=hashlib.sha256((S/'pkg/canon_identity_workbench_bg.wasm').read_bytes()).hexdigest(),
    source_sha256=hashlib.sha256((S/'source.zip').read_bytes()).hexdigest(),rust='1.95.0',wasm_bindgen='0.2.127')
(S/'build.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(dict(site=str(S),**record)))
