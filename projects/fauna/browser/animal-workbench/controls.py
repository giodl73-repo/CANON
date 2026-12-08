"""Freeze every original fixture and each original native validation branch."""
import copy,json
from pathlib import Path

def cases(root: Path):
    seed=json.loads((root/'fixtures/seed-fauna.json').read_text(encoding='utf-8'))
    result=[('fixture/'+p.relative_to(root/'fixtures').as_posix(),p.read_bytes())
            for p in sorted((root/'fixtures').rglob('*.json'))]
    def add(name,change):
        value=copy.deepcopy(seed);change(value);result.append((name,json.dumps(value,ensure_ascii=False).encode('utf-8')))
    add('empty-document-id',lambda d:d.update(document_id='  '))
    add('empty-species-id',lambda d:d['species'][0].update(species_id=''))
    add('empty-label',lambda d:d['species'][0].update(label=''))
    add('duplicate-species',lambda d:d['species'].append(copy.deepcopy(d['species'][0])))
    for field in ['habitats','behaviors','pressures','evidence_refs']:
        add('missing-'+field,lambda d,field=field:d['species'][0].update({field:[]}))
    for group,field in [('habitats','habitat_id'),('habitats','label'),('behaviors','behavior_id'),('behaviors','description'),('pressures','pressure_id'),('pressures','downstream_effect')]:
        add('empty-'+group+'-'+field,lambda d,group=group,field=field:d['species'][0][group][0].update({field:'  '}))
    add('empty-species',lambda d:d.update(species=[]))
    add('all-warnings',lambda d:d.update(species=[{'species_id':'species:supplied','label':'Supplied','role':'pest'}]))
    add('ignored-large-integer',lambda d:d.update(unvalidated=123456789012345678901234567890))
    add('ignored-species-metadata',lambda d:d['species'][0].update(ecologically_approved=True))
    add('ignored-reference-metadata',lambda d:d['species'][0]['evidence_refs'][0].update(authenticated=True))
    add('empty-evidence-fields-native-unchecked',lambda d:d['species'][0].update(evidence_refs=[{'source_id':'','path':'','anchor':''}]))
    add('duplicate-nested-ids-native-unchecked',lambda d:d['species'][0]['habitats'].append(copy.deepcopy(d['species'][0]['habitats'][0])))
    add('invalid-role',lambda d:d['species'][0].update(role='invented'))
    add('invalid-behavior-kind',lambda d:d['species'][0]['behaviors'][0].update(kind='invented'))
    add('invalid-pressure-category',lambda d:d['species'][0]['pressures'][0].update(category='invented'))
    add('missing-document-id',lambda d:d.pop('document_id'))
    add('unicode',lambda d:d['species'][0].update(species_id='species:柳',label='柳 · Δ'))
    for field,values in [('role',['wild_herd','livestock','predator','pest','pollinator','scavenger','disease_vector','draft_animal']),('kind',['migration','grazing','predation','breeding','nesting','pest_outbreak','domestication','disease_transmission']),('category',['food','labor','material','route_risk','crop_loss','disease','fear','soil'])]:
        for value in values:
            def change(d,field=field,value=value):
                row=d['species'][0]
                if field=='kind':row['behaviors'][0][field]=value
                elif field=='category':row['pressures'][0][field]=value
                else:row[field]=value
            add('enum-'+field+'-'+value,change)
    result.extend([('malformed',b'{oops'),('trailing',json.dumps(seed).encode()+b' {}'),
        ('bom',b'\xef\xbb\xbf'+json.dumps(seed).encode()),('empty',b''),('whitespace',b' \n\r\n'),
        ('array',b'[]'),('null',b'null'),('duplicate-json-field',b'{"document_id":"a","document_id":"b"}'),
        ('wrong-species-type',b'{"document_id":"a","species":123}')])
    return result
