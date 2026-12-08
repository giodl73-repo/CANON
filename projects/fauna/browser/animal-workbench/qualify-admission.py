"""Browser refusal outcomes are not new native validity findings."""
import json,subprocess,sys
from pathlib import Path

B=Path(__file__).resolve().parent;binary=Path(sys.argv[1]).resolve();result=[]
def doc(name,value):return name,json.dumps({'document':json.dumps(value)},ensure_ascii=True)
def species(**fields):return dict(species_id='species:x',label='Example',role='pest',**fields)
base={'document_id':'example'}
cases=[('request-bytes',' '*(1_048_576+1)),('document-bytes',json.dumps({'document':' '*262_145})),
       doc('species-count',dict(base,species=[species()]*257)),
       doc('unicode-identifier',dict(base,species=[dict(species(),species_id='柳'*86)]))]
for group,item,limit in [('habitats',{'habitat_id':'h','label':'x'},1024),('behaviors',{'behavior_id':'b','kind':'grazing','description':'x'},1024),('pressures',{'pressure_id':'p','category':'food','downstream_effect':'x'},1024),('evidence_refs',{'source_id':'s','path':'p'},4096)]:
    cases.append(doc(group+'-count',dict(base,species=[species(**{group:[item]*(limit+1)})])))
cases.extend([doc('string-budget',dict(base,species=[dict(species(),label='x'*16385)])),
       doc('ignored-count',dict(base,**{f'extra{i}':True for i in range(1025)})),
       doc('ignored-path',dict(base,**{'x'*4097:True})),
       doc('whole-report-cap',dict(base,species=[dict(species(habitats=[{'habitat_id':'','label':''}]*1024),species_id='\x01'*256)]))])
assert len(cases)==12
for name,request in cases:
    raw=subprocess.check_output([str(binary)],input=request.encode('utf-8'),timeout=15).decode('utf-8');report=json.loads(raw)
    assert report['kind']=='refused' and 'findings_json' not in report,(name,report)
    if name=='whole-report-cap':assert 'Report exceeds' in report['message'],report
    result.append(dict(name=name,request=request,native=raw))
(B/'.cache/admission-controls.json').write_text(json.dumps(result,ensure_ascii=True)+'\n',encoding='utf-8',newline='\n')
print(f'{len(result)} native admission cases retain explicit refusal without partial findings')
