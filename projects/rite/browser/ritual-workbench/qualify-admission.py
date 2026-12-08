"""Qualify browser-only admission failures independently of native validity."""
import copy,json,subprocess,sys
from pathlib import Path
B=Path(__file__).resolve().parent;C=B/'.cache';cases=[]
seed={'document_id':'limits','rites':[{'rite_id':'r','label':'Supplied','kind':'oath'}]}
def add(name,doc,message):cases.append(dict(name=name,request=json.dumps({'document':json.dumps(doc,separators=(',',':'))}),message=message))
cases.append(dict(name='request-bytes',request='x'*1048577,message='Request exceeds'))
cases.append(dict(name='document-bytes',request=json.dumps({'document':'x'*262145}),message='Document exceeds'))
doc=copy.deepcopy(seed);doc['rites']*=257;add('rite-count',doc,'Limits: 256 rites')
items={'obligations':{'obligation_id':'o','category':'required_action','description':'x'},'taboos':{'taboo_id':'t','boundary':'x'},'sacred_places':{'place_id':'p','label':'x'},'calendar_events':{'event_id':'e','timing':'x','activates':'x'},'evidence_refs':{'source_id':'s','path':'x'}}
for field,item in items.items():
 doc=copy.deepcopy(seed);doc['rites'][0][field]=[item]*(4097 if field=='evidence_refs' else 1025);add('count:'+field,doc,'Limits: 256 rites')
doc=copy.deepcopy(seed);doc['rites'][0]['rite_id']='界'*86;add('identifier-utf8',doc,'Limits: 256 UTF-8')
doc=copy.deepcopy(seed);doc['rites'][0]['label']='x'*16385;add('scalar-bytes',doc,'Limits: 256 UTF-8')
doc=copy.deepcopy(seed);doc.update({f'ignored{i}':True for i in range(1025)});add('ignored-count',doc,'Ignored metadata')
doc=copy.deepcopy(seed);doc['x'*4097]=True;add('ignored-path',doc,'Ignored metadata')
doc=copy.deepcopy(seed);doc['rites'][0]['rite_id']='\x01'*256;doc['rites'][0]['obligations']=[{'obligation_id':'','category':'required_action','description':''}]*1024;add('whole-report',doc,'Report exceeds')
assert len(cases)==13
for case in cases:
 raw=subprocess.check_output([str(Path(sys.argv[1]).resolve())],input=case['request'].encode(),timeout=15).decode();report=json.loads(raw)
 assert report['kind']=='refused' and case['message'] in report['message'],(case['name'],report)
 assert not any(k in report for k in ['findings','findings_json','rites','obligations']),case['name']
 case.pop('message');case['native']=raw
(C/'admission-controls.json').write_text(json.dumps(cases,ensure_ascii=True)+'\n',encoding='utf-8',newline='\n')
print('13 native refusal responses retain no partial findings')
