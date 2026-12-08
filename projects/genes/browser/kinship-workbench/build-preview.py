"""Stage a local private preview; final authenticated artifact custody is separate."""
import argparse,copy,hashlib,json,os,shutil,subprocess,zipfile
from pathlib import Path

p=argparse.ArgumentParser();p.add_argument('--bindgen',required=True,type=Path);p.add_argument('--native-profile',default='dev',choices=['dev','genes-replay']);a=p.parse_args()
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';S=R/'target/kinship-prototype/GENES'
subprocess.run(['python',str(B/'build-core.py'),'--bindgen',str(a.bindgen.resolve()),'--native-profile',a.native_profile],cwd=R,check=True)
if S.exists():
    assert S.resolve().is_relative_to(R.resolve()/'target');shutil.rmtree(S)
shutil.copytree(B/'web',S);shutil.copytree(C/'web',S/'pkg')
reference={'source_id':'synthetic:register','path':'illustration-only.txt','anchor':'example'}
example={'document_id':'demo:kinship-records',
 'subjects':[{'subject_id':identifier,'label':label,'kind':kind,'evidence_refs':[reference]} for identifier,label,kind in [('subject:a','Subject A','person'),('subject:b','Subject B','person'),('house:example','Example house','house')]],
 'inheritance_systems':[
  {'system_id':'system:affiliation','label':'Supplied affiliation system','kind':'adoption','rules':[{'rule_id':'rule:affiliation','description':'Illustrative recorded rule; no legal interpretation.','precedence':65535}],'evidence_refs':[reference]},
  {'system_id':'system:ritual','label':'Supplied ritual system','kind':'ritual','rules':[{'rule_id':'rule:ritual','description':'Separate illustrative system, without a global rank.','precedence':0}],'evidence_refs':[reference]}],
 'relationships':[
  {'relationship_id':'relationship:example-adoption','from_subject':'subject:a','to_subject':'subject:b','kind':'adoptive_parent','active_under':['system:affiliation'],'evidence_refs':[reference]},
  {'relationship_id':'relationship:example-membership','from_subject':'subject:b','to_subject':'house:example','kind':'house_membership','active_under':['system:affiliation','system:ritual'],'evidence_refs':[reference]}],
 'succession_claims':[
  {'claim_id':'claim:recorded-recognized','claimant_subject':'subject:b','target_subject':'house:example','system_id':'system:affiliation','status':'recognized','basis_relationships':['relationship:example-membership'],'consequence':'Supplied consequence text; this status is not a legal ruling.','evidence_refs':[reference]},
  {'claim_id':'claim:recorded-contested','claimant_subject':'subject:b','target_subject':'house:example','system_id':'system:ritual','status':'contested','basis_relationships':['relationship:example-membership'],'consequence':'Competing supplied claim retained without selecting a winner.','evidence_refs':[reference]}]}
examples={'example':example}
warnings=copy.deepcopy(example)
for group in ['subjects','relationships','succession_claims']:warnings[group][0]['evidence_refs']=[]
warnings['inheritance_systems'][0]['rules']=[];examples['warnings']=warnings
unknown=copy.deepcopy(example);unknown['relationships'][0]['to_subject']='subject:missing';examples['unknown-ref']=unknown
metadata=copy.deepcopy(example);metadata['adjudicated']=True;metadata['succession_claims'][0]['verified_legal_status']=True;examples['metadata']=metadata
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
        (S/name).write_bytes(subprocess.check_output(['git','show',commit+':browser/kinship-workbench/web/'+name],cwd=R))
    (S/'LICENSE').write_bytes(subprocess.check_output(['git','show',commit+':LICENSE'],cwd=R))
shutil.copyfile(B/'SOURCE-SCOPE.md',S/'SOURCE-SCOPE.md')
(S/'licenses.html').write_text('<!doctype html><html lang="en"><meta charset="utf-8"><title>GENES preview notices status</title><h1>Development preview</h1><p>Complete original dependency/runtime notices are added by package-private.py before final artifact admission.</p><a href="LICENSE">Original split grants</a></html>',encoding='utf-8',newline='\n')
with zipfile.ZipFile(S/'source.zip','w',zipfile.ZIP_DEFLATED) as archive:
    for name in sorted(filter(None,paths)):
        if (R/name).is_file():archive.write(R/name,'GENES/'+name)
record=dict(commit=commit,
    dirty=dirty,
    status='private local preview; full demo/source/notices/authenticated delivery qualification remains open',
    access='GENES repository authentication required for distribution; no public deployment',
    wasm_bytes=(S/'pkg/genes_kinship_workbench_bg.wasm').stat().st_size,
    wasm_sha256=hashlib.sha256((S/'pkg/genes_kinship_workbench_bg.wasm').read_bytes()).hexdigest(),
    source_sha256=hashlib.sha256((S/'source.zip').read_bytes()).hexdigest(),rust='1.95.0',wasm_bindgen='0.2.127')
(S/'build.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(dict(site=str(S),**record)))
