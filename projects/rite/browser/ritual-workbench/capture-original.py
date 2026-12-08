"""Capture original CLI behavior before implementing the adapter; reruns must match."""
import argparse,copy,json,subprocess,tempfile
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--binary',required=True,type=Path);a=p.parse_args()
B=Path(__file__).resolve().parent;R=B.parents[1];cases=[]
def raw(name,text):cases.append(dict(name=name,document=text))
def case(name,doc):raw(name,json.dumps(doc,ensure_ascii=False,separators=(',',':')))
seed={'document_id':'demo:ritual-records','rites':[{'rite_id':'rite:example','label':'Illustrative obligation record','kind':'oath','obligations':[{'obligation_id':'obligation:example','category':'required_action','description':'Illustrative supplied action; no prescription.'}],'taboos':[{'taboo_id':'taboo:example','boundary':'Illustrative supplied boundary.'}],'sacred_places':[{'place_id':'place:example','label':'Illustrative place','access_note':'Supplied access note; not a route rule.'}],'calendar_events':[{'event_id':'calendar:example','timing':'Supplied timing, not a parsed date','activates':'Supplied description; no runtime effect.'}],'evidence_refs':[{'source_id':'synthetic:register','path':'illustration-only.txt','anchor':'example'}]}]}
for file in sorted((R/'fixtures').rglob('*.json')):raw('fixture:'+file.relative_to(R).as_posix(),file.read_text(encoding='utf-8'))
case('complete-synthetic',seed);case('empty-rites',{'document_id':'empty','rites':[]});case('default-rites',{'document_id':'defaults'})
for kind in ['funeral','festival','oath','pilgrimage','mourning','harvest','legitimacy','protection']:
 doc=copy.deepcopy(seed);doc['rites'][0]['kind']=kind;case('kind:'+kind,doc)
for category in ['required_action','forbidden_action','costly_offering','mourning_duty','access_rule','status_change']:
 doc=copy.deepcopy(seed);doc['rites'][0]['obligations'][0]['category']=category;case('category:'+category,doc)
paths=[['document_id'],['rites',0,'rite_id'],['rites',0,'label'],['rites',0,'obligations',0,'obligation_id'],['rites',0,'obligations',0,'description'],['rites',0,'taboos',0,'taboo_id'],['rites',0,'taboos',0,'boundary'],['rites',0,'sacred_places',0,'place_id'],['rites',0,'sacred_places',0,'label'],['rites',0,'calendar_events',0,'event_id'],['rites',0,'calendar_events',0,'timing'],['rites',0,'calendar_events',0,'activates']]
for path in paths:
 doc=copy.deepcopy(seed);obj=doc
 for key in path[:-1]:obj=obj[key]
 obj[path[-1]]=' \t\n';case('required:'+'.'.join(map(str,path)),doc)
doc=copy.deepcopy(seed);doc['rites'].append(copy.deepcopy(doc['rites'][0]));case('duplicate-rite',doc)
for field in ['obligations','taboos','sacred_places','calendar_events','evidence_refs']:
 doc=copy.deepcopy(seed);doc['rites'][0][field]=[];case('empty:'+field,doc)
 doc=copy.deepcopy(seed);del doc['rites'][0][field];case('default:'+field,doc)
 if field!='evidence_refs':
  doc=copy.deepcopy(seed);doc['rites'][0][field].append(copy.deepcopy(doc['rites'][0][field][0]));case('native-unchecked-duplicate:'+field,doc)
doc=copy.deepcopy(seed);doc['rites'][0]['obligations']=[];doc['rites'][0]['evidence_refs']=[];case('warning-only',doc)
for access in [None,'',' supplied ']:
 doc=copy.deepcopy(seed);doc['rites'][0]['sacred_places'][0]['access_note']=access;case('access:'+str(access),doc)
doc=copy.deepcopy(seed);del doc['rites'][0]['sacred_places'][0]['access_note'];case('default-access',doc)
doc=copy.deepcopy(seed);doc['rites'][0]['evidence_refs']=[{'source_id':'','path':'','anchor':''}];case('unchecked-empty-reference-fields',doc)
doc=copy.deepcopy(seed);doc['rites'][0]['evidence_refs'][0].pop('anchor');case('default-evidence-anchor',doc)
doc=copy.deepcopy(seed);doc['rites'][0]['evidence_refs'][0]['anchor']=None;case('null-evidence-anchor',doc)
doc=copy.deepcopy(seed);doc['rites'][0]['label']='儀式 🌿\r\n"<script>"';case('unicode-and-inert-text',doc)
doc=copy.deepcopy(seed);doc['rites'][0]['calendar_events'][0]['timing']='not a date';doc['rites'][0]['calendar_events'][0]['activates']='missing:target';case('unchecked-calendar-semantics',doc)
doc=copy.deepcopy(seed);doc['truth_verified']=True;doc['rites'][0]['approved']=True;doc['rites'][0]['obligations'][0]['mechanic']=1;case('ignored-metadata',doc)
raw('ignored-huge-integer','{"document_id":"extra","unknown":'+('9'*1000)+'}')
for name,text in [('empty',''),('object','{}'),('null','null'),('array','[]'),('number','1'),('boolean','true'),('string','"x"'),('truncated','{"document_id":'),('trailing','{"document_id":"x"} false'),('bom','\ufeff{"document_id":"x"}'),('bad-kind','{"document_id":"x","rites":[{"rite_id":"r","label":"x","kind":"unknown"}]}'),('null-rites','{"document_id":"x","rites":null}'),('duplicate-document-field','{"document_id":"a","document_id":"b"}'),('wrong-document-id','{"document_id":1}'),('missing-kind','{"document_id":"x","rites":[{"rite_id":"r","label":"x"}]}')]:raw('parse:'+name,text)
for field in ['obligations','taboos','sacred_places','calendar_events','evidence_refs']:
 doc=copy.deepcopy(seed);doc['rites'][0][field]=[{}];case('missing-nested-fields:'+field,doc)
raw('crlf-input',json.dumps(seed,indent=2).replace('\n','\r\n'))
assert len({c['name'] for c in cases})==len(cases)
with tempfile.TemporaryDirectory(prefix='rite original controls ') as tmp:
 for i,c in enumerate(cases):
  path=Path(tmp)/f'{i}.json';path.write_text(c['document'],encoding='utf-8',newline='')
  result=subprocess.run([str(a.binary.resolve()),'validate',str(path)],capture_output=True,timeout=15)
  c.update(exit=result.returncode,stdout=result.stdout.decode('utf-8'),stderr=result.stderr.decode('utf-8'))
record={'scope':'Original unmodified rite-cli executable controls, captured before adapter implementation. Exit1 can be native findings or parse error; stdout/stderr retained independently.','controls':cases}
output=json.dumps(record,ensure_ascii=True,indent=2)+'\n';dest=B/'original-cli-controls.json'
if dest.exists():assert dest.read_text(encoding='utf-8')==output,'Original CLI controls drift'
else:dest.write_text(output,encoding='utf-8',newline='\n')
print('Original CLI controls:',len(cases))
