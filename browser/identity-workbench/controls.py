"""Original fixtures and focused source cases for the complete native validator."""
import copy,json
from pathlib import Path

def cases(root: Path):
    seed=json.loads((root/'fixtures/seed-canon.json').read_text(encoding='utf-8'))
    result=[('fixture/'+p.relative_to(root/'fixtures').as_posix(),p.read_bytes())
            for p in sorted((root/'fixtures').rglob('*.json'))]
    def add(name,change):
        value=copy.deepcopy(seed);change(value);result.append((name,json.dumps(value,ensure_ascii=False).encode('utf-8')))
    add('empty-document-id',lambda d:d.update(document_id='  '))
    add('empty-entity-id',lambda d:d['entities'][0].update(canon_id=''))
    add('empty-entity-label',lambda d:d['entities'][0].update(label=''))
    add('duplicate-entity-id',lambda d:d['entities'].append(copy.deepcopy(d['entities'][0])))
    add('empty-alias',lambda d:d['entities'][0]['aliases'][0].update(value=''))
    add('entity-without-evidence',lambda d:d['entities'][0].update(evidence_refs=[]))
    add('distinct-alias-without-evidence',lambda d:d['entities'][0]['aliases'][1].update(evidence_refs=[]))
    add('empty-event-id',lambda d:d['events'][0].update(event_id=''))
    add('empty-event-title',lambda d:d['events'][0].update(title=''))
    add('empty-event-consequence',lambda d:d['events'][0].update(consequence=''))
    add('duplicate-event-id',lambda d:d['events'].append(copy.deepcopy(d['events'][0])))
    add('unknown-participant',lambda d:d['events'][0].update(participants=['missing:entity']))
    add('event-without-evidence',lambda d:d['events'][0].update(evidence_refs=[]))
    add('unknown-root-field',lambda d:d.update(extra={'unvalidated_integer':123456789012345678901234567890}))
    add('unknown-entity-field',lambda d:d['entities'][0].update(confidence='unverified'))
    add('unknown-reference-field',lambda d:d['entities'][0]['evidence_refs'][0].update(authenticated=False))
    add('bad-entity-kind',lambda d:d['entities'][0].update(kind='not-a-native-kind'))
    add('bad-alias-scope',lambda d:d['entities'][0]['aliases'][0].update(scope='guessed'))
    add('bad-event-kind',lambda d:d['events'][0].update(event_kind='consumer-approval'))
    add('missing-document-id',lambda d:d.pop('document_id'))
    def unicode(value):
        value['entities'][0]['canon_id']='person:柳';value['entities'][0]['label']='柳 · Δ';value['events'][0]['participants']=['person:柳']
    add('unicode-identifiers',unicode)
    result.extend([('malformed-json',b'{oops'),('trailing-json',json.dumps(seed).encode()+b' {}'),
                   ('utf8-bom',b'\xef\xbb\xbf'+json.dumps(seed).encode()),('empty',b''),
                   ('whitespace',b' \n\r\n'),('top-array',b'[]'),('null',b'null'),
                   ('duplicate-json-field',b'{"document_id":"a","document_id":"b"}'),
                   ('wrong-entities-type',b'{"document_id":"a","entities":123}')])
    return result
