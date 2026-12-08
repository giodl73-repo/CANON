"""Complete browser refusal controls, separate from native validity findings."""
import copy,json,subprocess,sys
from pathlib import Path
B=Path(__file__).resolve().parent;binary=Path(sys.argv[1]).resolve();out=[]
base={'document_id':'x','subjects':[{'subject_id':'s','label':'Subject','kind':'person'}],
 'relationships':[{'relationship_id':'r','from_subject':'s','to_subject':'s','kind':'ritual_kin','active_under':['sys']}],
 'inheritance_systems':[{'system_id':'sys','label':'System','kind':'ritual','rules':[{'rule_id':'rule','description':'Supplied','precedence':65535}]}],
 'succession_claims':[{'claim_id':'c','claimant_subject':'s','target_subject':'s','system_id':'sys','status':'contested','consequence':'Supplied','basis_relationships':['r']}]}
def doc(name,change):
 value=copy.deepcopy(base);change(value);return name,json.dumps({'document':json.dumps(value)},ensure_ascii=True)
cases=[('request-bytes',' '*(1048576+1)),('document-bytes',json.dumps({'document':' '*262145}))]
for group in ['subjects','relationships','inheritance_systems','succession_claims']:
 cases.append(doc(group+'-count',lambda d,g=group:d.update({g:d[g]*257})))
for name,group,field,item,count in [('rules','inheritance_systems','rules',{'rule_id':'r','description':'x'},1025),('notes','subjects','notes','x',1025),('active-systems','relationships','active_under','sys',2049),('basis','succession_claims','basis_relationships','r',2049),('evidence','subjects','evidence_refs',{'source_id':'s','path':'p'},4097)]:
 cases.append(doc(name+'-count',lambda d,g=group,f=field,v=item,n=count:d[g][0].update({f:[v]*n})))
cases.extend([doc('identifier-bytes',lambda d:d['subjects'][0].update(subject_id='柳'*86)),
 doc('string-bytes',lambda d:d['subjects'][0].update(label='x'*16385)),
 doc('ignored-count',lambda d:d.update({f'extra{i}':True for i in range(1025)})),
 doc('ignored-path',lambda d:d.update({'x'*4097:True})),
 doc('whole-report-cap',lambda d:d['succession_claims'][0].update(claim_id='\x01'*256,basis_relationships=['missing']*2048))])
assert len(cases)==16
for name,request in cases:
 raw=subprocess.check_output([str(binary)],input=request.encode('utf-8'),timeout=15).decode('utf-8');value=json.loads(raw)
 assert value['kind']=='refused' and 'findings_json' not in value and 'declared_claims' not in value,(name,value)
 if name=='whole-report-cap':assert 'Report exceeds' in value['message'],value
 out.append(dict(name=name,request=request,native=raw))
(B/'.cache/admission-controls.json').write_text(json.dumps(out,ensure_ascii=True)+'\n',encoding='utf-8',newline='\n')
print(f'{len(out)} native refusal responses retain no partial findings or declared records')
