"""Build and qualify the private native/WASM core; browser delivery is separate."""
import argparse,hashlib,json,os,subprocess
from pathlib import Path

p=argparse.ArgumentParser();p.add_argument('--bindgen',required=True,type=Path);p.add_argument('--native-profile',default='dev',choices=['dev','fauna-replay']);a=p.parse_args()
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';C.mkdir(exist_ok=True)
env=os.environ.copy();target=Path(env.get('CARGO_TARGET_DIR',R/'target/cargo')).resolve();env['CARGO_TARGET_DIR']=str(target)
env['CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS']='-C link-arg=--max-memory=67108864'
def run(argv):subprocess.run(list(map(str,argv)),cwd=R,env=env,check=True)
assert subprocess.check_output([str(a.bindgen.resolve()),'--version']).decode().strip()=='wasm-bindgen 0.2.127'
run(['python',B/'verify-foundation.py'])
native_profile=[] if a.native_profile=='dev' else ['--config','profile.fauna-replay.inherits="dev"','--profile','fauna-replay']
run(['cargo','+1.95.0','build','-p','fauna-cli','--locked',*native_profile])
for extra in [[],['--lib','--target','wasm32-unknown-unknown']]:run(['cargo','+1.95.0','build','--manifest-path',B/'Cargo.toml','--release','--locked',*extra])
suffix='.exe' if os.name=='nt' else ''
binary=target/'release'/('fauna-workbench-control'+suffix)
run(['python',B/'qualify-native.py','--binary',binary,'--original',target/('debug' if a.native_profile=='dev' else a.native_profile)/('fauna-cli'+suffix)])
run(['python',B/'qualify-admission.py',binary])
for binding,out in [('nodejs',C/'node'),('web',C/'web')]:
    run([a.bindgen.resolve(),target/'wasm32-unknown-unknown/release/fauna_animal_workbench.wasm','--target',binding,'--out-dir',out])
    (out/'package.json').write_text(json.dumps({'type':'commonjs' if binding=='nodejs' else 'module'})+'\n',encoding='utf-8',newline='\n')
for controls,receipt in [('native-controls.json','wasm-parity.json'),('admission-controls.json','wasm-admission.json')]:
    run(['node',B/'qualify-wasm.cjs',C/controls,C/receipt])
wasm=C/'web/fauna_animal_workbench_bg.wasm'
def leb(data,index):
    value=shift=0
    while True:
        byte=data[index];index+=1;value|=(byte&127)<<shift
        if not byte&128:return value,index
        shift+=7
data=wasm.read_bytes();index=8;memories=[]
while index<len(data):
    section=data[index];index+=1;length,index=leb(data,index);end=index+length
    if section==5:
        count,index=leb(data,index)
        for _ in range(count):
            flags,index=leb(data,index);minimum,index=leb(data,index);maximum,index=leb(data,index) if flags&1 else (None,index);memories.append((flags,minimum,maximum))
    index=end
assert len(memories)==1 and memories[0][0]==1 and memories[0][2]==1024,memories
record=dict(status='core qualified; browser/private artifact gates remain open',native_wasm_reports=64,admission_reports=12,wasm_bytes=wasm.stat().st_size,wasm_sha256=hashlib.sha256(data).hexdigest(),actual_memory_max_bytes=67108864,rust='1.95.0',wasm_bindgen='0.2.127')
(C/'core-qualification.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(record))
