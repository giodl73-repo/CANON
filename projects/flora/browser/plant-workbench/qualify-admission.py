"""Browser refusal outcomes are not new native validity findings."""
import json,subprocess,sys
from pathlib import Path

B=Path(__file__).resolve().parent;binary=Path(sys.argv[1]).resolve();result=[]
def doc(name,value):return name,json.dumps({'document':json.dumps(value)},ensure_ascii=True)
def plant(**fields):return dict(plant_id='plant:x',label='Example',role='crop',**fields)
base={'document_id':'example'}
cases=[('request-bytes',' '*(1_048_576+1)),('document-bytes',json.dumps({'document':' '*262_145})),
       doc('plants-count',dict(base,plants=[plant()]*257)),
       doc('unicode-identifier',dict(base,plants=[dict(plant(),plant_id='柳'*86)]))]
for group,item,limit in [('habitats',{'habitat_id':'h','label':'x'},1024),('cycles',{'cycle_id':'b','kind':'planting','description':'x'},1024),('uses_or_threats',{'use_id':'p','category':'food','downstream_effect':'x'},1024),('evidence_refs',{'source_id':'s','path':'p'},4096)]:
    cases.append(doc(group+'-count',dict(base,plants=[plant(**{group:[item]*(limit+1)})])))
cases.extend([doc('string-budget',dict(base,plants=[dict(plant(),label='x'*16385)])),
       doc('ignored-count',dict(base,**{f'extra{i}':True for i in range(1025)})),
       doc('ignored-path',dict(base,**{'x'*4097:True})),
       doc('whole-report-cap',dict(base,plants=[dict(plant(habitats=[{'habitat_id':'','label':''}]*1024),plant_id='\x01'*256)]))])
assert len(cases)==12
for name,request in cases:
    raw=subprocess.check_output([str(binary)],input=request.encode('utf-8'),timeout=15).decode('utf-8');report=json.loads(raw)
    assert report['kind']=='refused' and 'findings_json' not in report,(name,report)
    if name=='whole-report-cap':assert 'Report exceeds' in report['message'],report
    result.append(dict(name=name,request=request,native=raw))
(B/'.cache/admission-controls.json').write_text(json.dumps(result,ensure_ascii=True)+'\n',encoding='utf-8',newline='\n')
print(f'{len(result)} native admission cases retain explicit refusal without partial findings')
