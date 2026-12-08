"""Compare complete adapter outcomes to independently frozen original CLI bytes."""
import argparse,json
from pathlib import Path
import subprocess

p=argparse.ArgumentParser();p.add_argument('--binary',required=True,type=Path);p.add_argument('--original',required=True,type=Path);a=p.parse_args()
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';C.mkdir(exist_ok=True)
frozen=json.loads((B/'original-cli-controls.json').read_text(encoding='utf-8'))['controls'];responses=[]
for case in frozen:
    request=json.dumps({'document':case['document']},ensure_ascii=True)
    try:
        raw=subprocess.check_output([str(a.binary.resolve())],input=request.encode('utf-8'),timeout=15).decode('utf-8')
    except subprocess.TimeoutExpired as error:
        raise AssertionError(f"Native control timed out for {case['name']}") from error
    report=json.loads(raw)
    if case['stdout']:
        assert report['kind']=='report',(case['name'],report)
        assert report['findings_json']+'\n'==case['stdout'],case['name']
        assert report['has_errors']==(case['exit']==1),case['name']
    else:
        assert case['exit']==1,case['name']
        assert report['kind']=='error' and report['phase']=='document',(case['name'],report)
        assert 'Error: '+report['native_error_debug']+'\n'==case['stderr'],(case['name'],report['native_error_debug'],case['stderr'])
    responses.append(dict(name=case['name'],request=request,native=raw))
# Re-run the unchanged executable to prove the original native byte controls too.
import tempfile
with tempfile.TemporaryDirectory(prefix='genes current controls ') as tmp:
    for i,case in enumerate(frozen):
        path=Path(tmp)/f'{i}.json';path.write_text(case['document'],encoding='utf-8',newline='')
        try:
            actual=subprocess.run([str(a.original.resolve()),'validate',str(path)],capture_output=True,timeout=15)
        except subprocess.TimeoutExpired as error:
            raise AssertionError(f"Original CLI timed out for {case['name']}") from error
        assert (actual.returncode,actual.stdout.decode('utf-8'),actual.stderr.decode('utf-8'))==(case['exit'],case['stdout'],case['stderr']),case['name']
(C/'native-controls.json').write_text(json.dumps(responses,ensure_ascii=True)+'\n',encoding='utf-8',newline='\n')
print(f'{len(responses)} complete reports match original CLI findings/errors; all frozen stdout/stderr/exit bytes retained')
