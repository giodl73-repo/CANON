"""Freeze unchanged original CLI behavior before adapter implementation."""
import argparse,copy,json,subprocess,tempfile
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--binary',required=True,type=Path);a=p.parse_args()
B=Path(__file__).resolve().parent;R=B.parents[1];cases=[]
def raw(name,text):cases.append(dict(name=name,document=text))
def case(name,doc):raw(name,json.dumps(doc,ensure_ascii=False,separators=(',',':')))
ref={'source_id':'synthetic:register','path':'illustration-only.txt','anchor':'example'}
seed={'document_id':'demo:hazard-records','weather_systems':[{'system_id':'weather:example','label':'Synthetic weather record','kind':'heavy_rain','seasonality':'Illustrative season label','signals':[{'signal_id':'signal:example','description':'Illustrative supplied signal, not a forecast','lead_time':'Unverified scenario timing'}],'evidence_refs':[ref]}],
'hazard_events':[{'event_id':'hazard:example','label':'Synthetic exposure record','weather_system':'weather:example','hazard_kind':'route_closure','exposure':'Illustrative fictional exposure','consequence':'Supplied scenario consequence, not a predicted outcome','affected_systems':[{'repo':'porto','handoff':'Illustrative ownership label; PORTO owns route behavior'}],'evidence_refs':[ref]}],
'preparedness_profiles':[{'profile_id':'profile:example','label':'Synthetic tradeoff record','target_hazard':'hazard:example','preparation':'Supplied fictional preparation description, not action guidance','tradeoff':'Illustrative cost; no effectiveness claim','evidence_refs':[ref]}],
'recovery_windows':[{'window_id':'window:example','hazard_event':'hazard:example','timing':'Supplied scenario timing, not a deadline','recovery_action':'Illustrative recovery description, not action guidance','downstream_decision':'Consumer owns decisions; no safety approval','evidence_refs':[ref]}]}
for file in sorted((R/'fixtures').rglob('*.json')):raw('fixture:'+file.relative_to(R).as_posix(),file.read_text(encoding='utf-8'))
case('complete-synthetic',seed);case('default-arrays',{'document_id':'defaults'});case('empty-arrays',{'document_id':'empty','weather_systems':[],'hazard_events':[],'preparedness_profiles':[],'recovery_windows':[]})
for kind in ['heatwave','cold_snap','drought','heavy_rain','flood','windstorm','snowstorm','hail','lightning','fog','coastal_storm','wildfire_weather']:
 d=copy.deepcopy(seed);d['weather_systems'][0]['kind']=kind;case('weather-kind:'+kind,d)
for kind in ['crop_loss','route_closure','shelter_stress','disease_risk','fire_risk','flood_damage','fuel_shock','water_shortage','visibility_loss','infrastructure_damage']:
 d=copy.deepcopy(seed);d['hazard_events'][0]['hazard_kind']=kind;case('hazard-kind:'+kind,d)
for repo in ['porto','ceres','fauna','flora','rite','banish','canon','lucia','tracker']:
 d=copy.deepcopy(seed);d['hazard_events'][0]['affected_systems'][0]['repo']=repo;case('downstream-repo:'+repo,d)
paths=[['document_id']]
for group,fields in [('weather_systems',['system_id','label','seasonality']),('hazard_events',['event_id','label','exposure','consequence']),('preparedness_profiles',['profile_id','preparation','tradeoff']),('recovery_windows',['window_id','timing','recovery_action','downstream_decision'])]:paths += [[group,0,field] for field in fields]
paths += [['weather_systems',0,'signals',0,'signal_id'],['weather_systems',0,'signals',0,'description'],['hazard_events',0,'affected_systems',0,'handoff']]
for path in paths:
 d=copy.deepcopy(seed);obj=d
 for key in path[:-1]:obj=obj[key]
 obj[path[-1]]=' \t\n';case('required:'+'.'.join(map(str,path)),d)
for group in ['weather_systems','hazard_events','preparedness_profiles','recovery_windows']:
 d=copy.deepcopy(seed);d[group].append(copy.deepcopy(d[group][0]));case('duplicate:'+group,d)
 d=copy.deepcopy(seed);d[group][0]['evidence_refs']=[];case('empty-evidence:'+group,d)
 d=copy.deepcopy(seed);del d[group][0]['evidence_refs'];case('default-evidence:'+group,d)
for group,field in [('hazard_events','weather_system'),('preparedness_profiles','target_hazard'),('recovery_windows','hazard_event')]:
 for value in ['missing:reference','']:
  d=copy.deepcopy(seed);d[group][0][field]=value;case('unknown:'+group+':'+repr(value),d)
for group,field in [('weather_systems','signals'),('hazard_events','affected_systems')]:
 d=copy.deepcopy(seed);d[group][0][field]=[];case('empty:'+field,d)
 d=copy.deepcopy(seed);del d[group][0][field];case('default:'+field,d)
 d=copy.deepcopy(seed);d[group][0][field].append(copy.deepcopy(d[group][0][field][0]));case('unchecked-duplicates:'+field,d)
d=copy.deepcopy(seed);d['weather_systems'][0]['signals']=[];d['weather_systems'][0]['evidence_refs']=[];d['hazard_events'][0]['affected_systems']=[];case('warning-only',d)
for value in [None,'','not a duration']:
 d=copy.deepcopy(seed);d['weather_systems'][0]['signals'][0]['lead_time']=value;case('unchecked-lead-time:'+str(value),d)
d=copy.deepcopy(seed);del d['weather_systems'][0]['signals'][0]['lead_time'];case('default-lead-time',d)
d=copy.deepcopy(seed);d['preparedness_profiles'][0]['label']='';case('unchecked-empty-profile-label',d)
d=copy.deepcopy(seed)
for group in ['weather_systems','hazard_events','preparedness_profiles','recovery_windows']:d[group][0]['evidence_refs']=[{'source_id':'','path':'','anchor':''}]
case('unchecked-evidence-fields',d)
d=copy.deepcopy(seed);d['recovery_windows'][0]['timing']='not a date';d['weather_systems'][0]['seasonality']='not a season';case('unchecked-timing-semantics',d)
d=copy.deepcopy(seed);d['weather_systems'][0]['evidence_refs'][0].pop('anchor');case('default-anchor',d)
d=copy.deepcopy(seed);d['weather_systems'][0]['evidence_refs'][0]['anchor']=None;case('null-anchor',d)
d=copy.deepcopy(seed);d['forecast_verified']=True;d['hazard_events'][0]['confidence']=1000000;d['weather_systems'][0]['signals'][0]['certainty']=True;case('ignored-metadata',d)
raw('ignored-huge-integer','{"document_id":"extra","unknown":'+('9'*1000)+'}')
d=copy.deepcopy(seed);d['weather_systems'][0]['label']='風 🌧\r\n"<script>"';case('unicode-and-inert-text',d)
for name,text in [('empty',''),('object','{}'),('null','null'),('array','[]'),('number','1'),('boolean','true'),('string','"x"'),('truncated','{"document_id":'),('trailing','{"document_id":"x"} false'),('bom','\ufeff{"document_id":"x"}'),('duplicate-document-field','{"document_id":"a","document_id":"b"}'),('wrong-document-id','{"document_id":1}')]:raw('parse:'+name,text)
for group in ['weather_systems','hazard_events','preparedness_profiles','recovery_windows']:
 d=copy.deepcopy(seed);d[group]=None;case('parse-null-array:'+group,d)
 d=copy.deepcopy(seed);d[group]=[{}];case('parse-missing-fields:'+group,d)
for group,field in [('weather_systems','kind'),('hazard_events','hazard_kind')]:
 d=copy.deepcopy(seed);d[group][0][field]='unknown';case('parse-invalid-enum:'+group,d)
d=copy.deepcopy(seed);d['hazard_events'][0]['affected_systems'][0]['repo']='unknown';case('parse-invalid-repo',d)
raw('crlf-input',json.dumps(seed,indent=2).replace('\n','\r\n'))
assert len({c['name'] for c in cases})==len(cases)
with tempfile.TemporaryDirectory(prefix='storm original controls ') as tmp:
 for i,c in enumerate(cases):
  path=Path(tmp)/f'{i}.json';path.write_text(c['document'],encoding='utf-8',newline='')
  result=subprocess.run([str(a.binary.resolve()),'validate',str(path)],capture_output=True,timeout=15)
  c.update(exit=result.returncode,stdout=result.stdout.decode('utf-8'),stderr=result.stderr.decode('utf-8'))
record={'scope':'Unchanged original storm CLI controls captured before adapter. Exit1 may be findings or parse errors; exact stdout/stderr/exit retained independently.','controls':cases}
text=json.dumps(record,ensure_ascii=True,indent=2)+'\n';dest=B/'original-cli-controls.json'
if dest.exists():assert dest.read_text(encoding='utf-8')==text,'Original CLI drift'
else:dest.write_text(text,encoding='utf-8',newline='\n')
print('Original CLI controls:',len(cases))
