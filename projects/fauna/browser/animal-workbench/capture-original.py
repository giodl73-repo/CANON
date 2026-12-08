"""Freeze stdout/stderr/exit behavior before introducing the browser adapter."""
import argparse,hashlib,json
from pathlib import Path
import subprocess,tempfile
from controls import cases

p=argparse.ArgumentParser();p.add_argument('--binary',required=True,type=Path);p.add_argument('--output',required=True,type=Path);a=p.parse_args()
root=Path(__file__).resolve().parents[2];results=[]
with tempfile.TemporaryDirectory(prefix='fauna original controls ') as tmp:
    for index,(name,data) in enumerate(cases(root)):
        file=Path(tmp)/f'{index}.json';file.write_bytes(data)
        def run():return subprocess.run([str(a.binary.resolve()),'validate',str(file)],capture_output=True,timeout=15)
        first=run();second=run();assert (first.returncode,first.stdout,first.stderr)==(second.returncode,second.stdout,second.stderr),name
        results.append(dict(name=name,document=data.decode('utf-8'),exit=first.returncode,stdout=first.stdout.decode('utf-8'),stderr=first.stderr.decode('utf-8')))
record=dict(baseline='445c16fdfee3b58a8a63d89d78c7418211bff1dc',native_binary_sha256=hashlib.sha256(a.binary.read_bytes()).hexdigest(),controls=results)
a.output.parent.mkdir(parents=True,exist_ok=True);a.output.write_text(json.dumps(record,ensure_ascii=True,indent=2)+'\n',encoding='utf-8',newline='\n');print(f'{len(results)} original CLI controls captured twice')
