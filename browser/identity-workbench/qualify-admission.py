"""Admitted-native validity and browser resource refusals are separate contracts."""
import json
from pathlib import Path
import subprocess,sys

B=Path(__file__).resolve().parent;binary=Path(sys.argv[1]).resolve();result=[]
def document(name,value):return name,json.dumps({'document':json.dumps(value)},ensure_ascii=True)
base={'document_id':'example'}
cases=[('oversized-request',' '*(1_048_576+1)),('oversized-document',json.dumps({'document':' '*262_145})),
       document('too-many-entities',dict(base,entities=[{'canon_id':'x','kind':'concept','label':'x'}]*257)),
       document('unicode-id-byte-limit',dict(base,entities=[{'canon_id':'柳'*86,'kind':'concept','label':'x'}])),
       document('too-many-participants',dict(base,events=[{'event_id':'event:e','title':'x','event_kind':'project_decision','consequence':'x','participants':['missing']*2049}])),
       document('ignored-field-budget',dict(base,**{f'extra{i}':True for i in range(1025)})),
       document('whole-report-cap',dict(base,events=[{'event_id':'\x01'*256,'title':'x','event_kind':'project_decision','consequence':'x','participants':['missing']*2048}]))]
for name,request in cases:
    native=subprocess.check_output([str(binary)],input=request.encode('utf-8'),timeout=15).decode('utf-8');report=json.loads(native)
    assert report['kind']=='refused' and 'findings_json' not in report,(name,report)
    result.append(dict(name=name,request=request,native=native))
(B/'.cache/admission-controls.json').write_text(json.dumps(result,ensure_ascii=True)+'\n',encoding='utf-8',newline='\n')
print(f'{len(result)} native admission cases retain explicit refusal without partial findings')
