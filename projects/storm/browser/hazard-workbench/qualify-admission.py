"""Qualify browser admission refusals, separate from native validity."""
import copy,json,subprocess,sys
from pathlib import Path
B=Path(__file__).resolve().parent;C=B/'.cache';cases=[]
seed=json.loads(next(c['document'] for c in json.loads((B/'original-cli-controls.json').read_text(encoding='utf-8'))['controls'] if c['name']=='complete-synthetic'))
def add(name,doc,message):cases.append(dict(name=name,request=json.dumps({'document':json.dumps(doc,separators=(',',':'))}),message=message))
cases.append(dict(name='request-bytes',request='x'*1048577,message='Request exceeds'));cases.append(dict(name='document-bytes',request=json.dumps({'document':'x'*262145}),message='Document exceeds'))
for group in ['weather_systems','hazard_events','preparedness_profiles','recovery_windows']:
 d=copy.deepcopy(seed);item=d[group][0];d[group]=[item]*257
 # Minimal records keep byte admission distinct from count admission.
 for row in d[group]:
  for key,value in list(row.items()):
   if isinstance(value,str):row[key]=value if key in ['kind','hazard_kind'] else 'x'
 add('count:'+group,d,'Limits: 256 each')
for group,field,item,limit in [('weather_systems','signals',{'signal_id':'s','description':'x'},1024),('hazard_events','affected_systems',{'repo':'porto','handoff':'x'},1024),('weather_systems','evidence_refs',{'source_id':'s','path':'x'},4096)]:
 d=copy.deepcopy(seed);d[group][0][field]=[item]*(limit+1);add('count:'+field,d,'Limits: 256 each')
d=copy.deepcopy(seed);d['weather_systems'][0]['system_id']='界'*86;add('identifier-utf8',d,'Limits: 256 UTF-8')
d=copy.deepcopy(seed);d['hazard_events'][0]['exposure']='x'*16385;add('scalar-bytes',d,'Limits: 256 UTF-8')
d=copy.deepcopy(seed);d.update({f'ignored{i}':True for i in range(1025)});add('ignored-count',d,'Ignored metadata')
d=copy.deepcopy(seed);d['x'*4097]=True;add('ignored-path',d,'Ignored metadata')
d=copy.deepcopy(seed);d['weather_systems'][0]['system_id']='\x01'*256;d['weather_systems'][0]['signals']=[{'signal_id':'','description':''}]*1024;add('whole-report',d,'Report exceeds')
assert len(cases)==14
for case in cases:
 raw=subprocess.check_output([str(Path(sys.argv[1]).resolve())],input=case['request'].encode(),timeout=15).decode();report=json.loads(raw)
 assert report['kind']=='refused' and case['message'] in report['message'],(case['name'],report)
 assert not any(k in report for k in ['findings','findings_json','weather_systems']),case['name']
 case.pop('message');case['native']=raw
(C/'admission-controls.json').write_text(json.dumps(cases,ensure_ascii=True)+'\n',encoding='utf-8',newline='\n');print('14 native refusal responses retain no partial findings')
