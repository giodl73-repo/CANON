"""Original CLI controls for the complete plural-system GENES validator."""
import copy,json
from pathlib import Path

def cases(root: Path):
    seed=json.loads((root/'fixtures/seed-genes.json').read_text(encoding='utf-8'))
    result=[('fixture/'+p.relative_to(root/'fixtures').as_posix(),p.read_bytes()) for p in sorted((root/'fixtures').rglob('*.json'))]
    def add(name,change):
        value=copy.deepcopy(seed);change(value);result.append((name,json.dumps(value,ensure_ascii=False).encode('utf-8')))
    add('empty-document-id',lambda d:d.update(document_id='  '))
    for group,identifier in [('subjects','subject_id'),('inheritance_systems','system_id'),('relationships','relationship_id'),('succession_claims','claim_id')]:
        add('empty-'+identifier,lambda d,g=group,i=identifier:d[g][0].update({i:''}))
        add('duplicate-'+identifier,lambda d,g=group:d[g].append(copy.deepcopy(d[g][0])))
    for group,field in [('subjects','label'),('inheritance_systems','label'),('succession_claims','consequence')]:
        add('empty-'+group+'-'+field,lambda d,g=group,f=field:d[g][0].update({f:'  '}))
    for group in ['subjects','relationships','succession_claims']:
        add('without-evidence-'+group,lambda d,g=group:d[g][0].update(evidence_refs=[]))
    add('system-without-rules',lambda d:d['inheritance_systems'][0].update(rules=[]))
    for field in ['rule_id','description']:
        add('empty-rule-'+field,lambda d,f=field:d['inheritance_systems'][0]['rules'][0].update({f:''}))
    for group,field in [('relationships','from_subject'),('relationships','to_subject'),('succession_claims','claimant_subject'),('succession_claims','target_subject')]:
        add('unknown-'+group+'-'+field,lambda d,g=group,f=field:d[g][0].update({f:'subject:missing'}))
        add('empty-'+group+'-'+field,lambda d,g=group,f=field:d[g][0].update({f:'  '}))
    add('unknown-relationship-system',lambda d:d['relationships'][0].update(active_under=['system:missing']))
    add('unknown-claim-system',lambda d:d['succession_claims'][0].update(system_id='system:missing'))
    add('unknown-basis-relationship',lambda d:d['succession_claims'][0].update(basis_relationships=['relationship:missing']))
    add('empty-all-collections',lambda d:d.update(subjects=[],relationships=[],inheritance_systems=[],succession_claims=[]))
    add('ignored-root-large-integer',lambda d:d.update(unvalidated=123456789012345678901234567890))
    add('ignored-claim-adjudication',lambda d:d['succession_claims'][0].update(legally_approved=True))
    add('evidence-contents-native-unchecked',lambda d:d['subjects'][0].update(evidence_refs=[{'source_id':'','path':'','anchor':''}]))
    add('system-evidence-absence-native-unchecked',lambda d:d['inheritance_systems'][0].update(evidence_refs=[]))
    add('duplicate-rule-ids-native-unchecked',lambda d:d['inheritance_systems'][0]['rules'].append(copy.deepcopy(d['inheritance_systems'][0]['rules'][0])))
    add('self-relationship-native-unchecked',lambda d:d['relationships'][0].update(to_subject=d['relationships'][0]['from_subject']))
    add('empty-basis-native-unchecked',lambda d:d['succession_claims'][0].update(basis_relationships=[]))
    add('unscoped-relationship-native-unchecked',lambda d:d['relationships'][0].update(active_under=[]))
    def competing(d):
        claim=copy.deepcopy(d['succession_claims'][0]);claim.update(claim_id='claim:competing',status='contested');d['succession_claims'].append(claim)
    add('competing-claim-no-winner',competing)
    for value in [None,0,65535,65536,-1,1.5]:
        add('precedence-'+str(value),lambda d,v=value:d['inheritance_systems'][0]['rules'][0].update(precedence=v))
    enums=[('subjects','kind',['person','household','house','clan','lineage','institution']),
      ('relationships','kind',['biological_parent','adoptive_parent','foster_parent','affinal_spouse','sibling','house_membership','clan_membership','legal_ward','ritual_kin','mentor_line','patronage','contested_parentage']),
      ('inheritance_systems','kind',['bloodline','adoption','affinity','house','clan','legal','ritual','mentorship','mixed']),
      ('succession_claims','status',['candidate','recognized','contested','excluded','superseded'])]
    for group,field,values in enums:
        for value in values:add('enum-'+group+'-'+value,lambda d,g=group,f=field,v=value:d[g][0].update({f:v}))
        add('invalid-enum-'+group,lambda d,g=group,f=field:d[g][0].update({f:'invented'}))
    add('unicode-label',lambda d:d['subjects'][0].update(label='柳 · Δ'))
    add('missing-document-id',lambda d:d.pop('document_id'))
    result.extend([('malformed',b'{oops'),('trailing',json.dumps(seed).encode()+b' {}'),('bom',b'\xef\xbb\xbf'+json.dumps(seed).encode()),
       ('empty',b''),('whitespace',b' \n\r\n'),('array',b'[]'),('null',b'null'),
       ('duplicate-json-field',b'{"document_id":"a","document_id":"b"}'),('wrong-subjects-type',b'{"document_id":"a","subjects":123}')])
    return result
