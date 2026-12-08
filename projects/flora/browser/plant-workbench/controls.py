"""Freeze every original fixture and each original native validation branch."""
import copy,json
from pathlib import Path

def cases(root: Path):
    seed=json.loads((root/'fixtures/seed-flora.json').read_text(encoding='utf-8'))
    result=[('fixture/'+p.relative_to(root/'fixtures').as_posix(),p.read_bytes())
            for p in sorted((root/'fixtures').rglob('*.json'))]
    def add(name,change):
        value=copy.deepcopy(seed);change(value);result.append((name,json.dumps(value,ensure_ascii=False).encode('utf-8')))
    add('empty-document-id',lambda d:d.update(document_id='  '))
    add('empty-plants-id',lambda d:d['plants'][0].update(plant_id=''))
    add('empty-label',lambda d:d['plants'][0].update(label=''))
    add('duplicate-plants',lambda d:d['plants'].append(copy.deepcopy(d['plants'][0])))
    for field in ['habitats','cycles','uses_or_threats','evidence_refs']:
        add('missing-'+field,lambda d,field=field:d['plants'][0].update({field:[]}))
    for group,field in [('habitats','habitat_id'),('habitats','label'),('cycles','cycle_id'),('cycles','description'),('uses_or_threats','use_id'),('uses_or_threats','downstream_effect')]:
        add('empty-'+group+'-'+field,lambda d,group=group,field=field:d['plants'][0][group][0].update({field:'  '}))
    add('empty-plants',lambda d:d.update(plants=[]))
    add('all-warnings',lambda d:d.update(plants=[{'plant_id':'plant:supplied','label':'Supplied','role':'crop'}]))
    add('ignored-large-integer',lambda d:d.update(unvalidated=123456789012345678901234567890))
    add('ignored-plants-metadata',lambda d:d['plants'][0].update(ecologically_approved=True))
    add('ignored-reference-metadata',lambda d:d['plants'][0]['evidence_refs'][0].update(authenticated=True))
    add('empty-evidence-fields-native-unchecked',lambda d:d['plants'][0].update(evidence_refs=[{'source_id':'','path':'','anchor':''}]))
    add('duplicate-nested-ids-native-unchecked',lambda d:d['plants'][0]['habitats'].append(copy.deepcopy(d['plants'][0]['habitats'][0])))
    add('invalid-role',lambda d:d['plants'][0].update(role='invented'))
    add('invalid-behavior-kind',lambda d:d['plants'][0]['cycles'][0].update(kind='invented'))
    add('invalid-pressure-category',lambda d:d['plants'][0]['uses_or_threats'][0].update(category='invented'))
    add('missing-document-id',lambda d:d.pop('document_id'))
    add('unicode',lambda d:d['plants'][0].update(plant_id='plant:柳',label='柳 · Δ'))
    for field,values in [('role',['crop','tree','orchard','herb','fiber','fuel','medicine','invasive','woodland']),('kind',['planting','fruiting','harvest','dormancy','coppice','succession','blight','regrowth']),('category',['food','fuel','timber','medicine','fiber','dye','soil_repair','blight_risk','invasive_pressure'])]:
        for value in values:
            def change(d,field=field,value=value):
                row=d['plants'][0]
                if field=='kind':row['cycles'][0][field]=value
                elif field=='category':row['uses_or_threats'][0][field]=value
                else:row[field]=value
            add('enum-'+field+'-'+value,change)
    result.extend([('malformed',b'{oops'),('trailing',json.dumps(seed).encode()+b' {}'),
        ('bom',b'\xef\xbb\xbf'+json.dumps(seed).encode()),('empty',b''),('whitespace',b' \n\r\n'),
        ('array',b'[]'),('null',b'null'),('duplicate-json-field',b'{"document_id":"a","document_id":"b"}'),
        ('wrong-plants-type',b'{"document_id":"a","plants":123}')])
    return result
