const $=id=>document.getElementById(id);
const encoder=new TextEncoder(),decoder=new TextDecoder('utf-8',{fatal:true,ignoreBOM:true});
const MAX_BYTES=262144;
let source='',label='synthetic example',undo=null,opened=null,rejected=null,reading=false,sourceEpoch=0;
let worker,ready=false,busy=false,job=0,workerTimer,rawReport='',findingsRaw='';
function update(){
  $('check').disabled=!ready||busy||reading;$('cancel').disabled=!busy;
  $('undo').disabled=undo===null;$('restore').disabled=!opened;
  $('save-original').disabled=!opened;$('save-rejected').disabled=!rejected;
  $('save-findings').disabled=!findingsRaw;$('save-report').disabled=!rawReport;
  $('document-label').textContent=label;
}
function clearResults(message='Input changed. Check the current JSON to refresh findings.'){
  rawReport=findingsRaw='';$('summary').replaceChildren();$('findings').replaceChildren();$('ignored-fields').replaceChildren();$('ignored-section').hidden=true;$('declared-section').hidden=true;$('systems-body').replaceChildren();$('claims-body').replaceChildren();
  $('raw').textContent='No report yet.';$('result-status').textContent=message;update();
}
function stopWorker(message){job++;clearTimeout(workerTimer);worker?.terminate();ready=busy=false;$('engine-status').textContent=message;update();}
function engineFailure(message){stopWorker('Rust engine unavailable. Restart to retry.');clearResults(message);}
function restart(){
  stopWorker('Loading Rust engine…');const current=new Worker(new URL('./worker.js',import.meta.url),{type:'module'});worker=current;
  workerTimer=setTimeout(()=>{if(worker===current)engineFailure('Engine startup timed out. Current/original input and source downloads remain available.');},15000);
  current.onerror=()=>{if(worker===current)engineFailure('Rust worker failed. Inputs are retained; restart or use the native CLI.');};
  current.onmessage=({data})=>{
    if(worker!==current)return;
    if(data.type==='ready'){clearTimeout(workerTimer);ready=true;$('engine-status').textContent='Rust engine ready · input stays in this tab';update();return;}
    if(data.type==='failed'&&(data.id===undefined||data.id===job)){engineFailure(data.message||'Rust worker failed.');return;}
    if(data.type==='result'&&data.id===job){clearTimeout(workerTimer);busy=false;render(data.report);update();}
  };
}
function invalidateSource(){sourceEpoch++;reading=false;if(busy){stopWorker('Cancelling older computation…');restart();}clearResults();return sourceEpoch;}
function setSource(text,name,{remember=true}={}){
  if(remember)undo={source,label};source=text;label=name;const area=$('document');area.value=text;area.setSelectionRange(0,0);area.scrollTop=0;update();
}
function count(value,label){return `${value} ${label}${value===1?'':'s'}`;}
function text(tag,value,className){const el=document.createElement(tag);el.textContent=value;if(className)el.className=className;return el;}
function navigate(location){
  const area=$('document');let needle=JSON.stringify(location),index=area.value.indexOf(needle);
  if(index<0){const field={'document.document_id':'document_id','subject.subject_id':'subject_id','inheritance_system.system_id':'system_id','relationship.relationship_id':'relationship_id','succession_claim.claim_id':'claim_id'}[location];if(field){needle=JSON.stringify(field);index=area.value.indexOf(needle);}}
  area.focus();if(index>=0){area.setSelectionRange(index,index+needle.length);area.scrollIntoView({block:'center',behavior:'smooth'});}
}
function addRow(body,values){const row=document.createElement('tr');for(const value of values)row.append(text('td',value));body.append(row);}
function showDeclared(report){
  $('declared-section').hidden=false;
  for(const system of report.declared_systems){
    const rules=system.rules.map(rule=>`${rule.rule_id} · supplied precedence: ${rule.precedence===null?'not supplied':rule.precedence} · ${rule.description}`).join('\n');
    addRow($('systems-body'),[`${system.system_id}\n${system.label}`,system.kind,rules||'No rules supplied']);
  }
  for(const claim of report.declared_claims){
    addRow($('claims-body'),[claim.claim_id,`${claim.claimant_subject} → ${claim.target_subject}`,claim.system_id,`${claim.status} (supplied)`,claim.basis_relationships.join('\n')||'No basis supplied',claim.consequence]);
  }
  $('systems-empty').hidden=report.declared_systems.length!==0;$('claims-empty').hidden=report.declared_claims.length!==0;
}
function render(raw){
  let report;try{report=JSON.parse(raw);}catch{engineFailure('Rust returned an unreadable report.');return;}
  clearResults();rawReport=raw;$('raw').textContent=raw;
  if(report.kind!=='report'){$('result-status').textContent=`${report.kind==='refused'?'Browser limit':'Native input error'}: ${report.message}`;update();return;}
  findingsRaw=report.findings_json;
  $('result-status').textContent=`${report.errors} native errors · ${report.warnings} native warnings. Structural checks only; genealogical, legal, ritual, evidence and consumer claims remain supplied and unverified.`;
  $('summary').append(text('span',report.has_errors?'ERRORS FOUND':'NO NATIVE ERRORS',`badge ${report.has_errors?'error':''}`),text('p',`${report.document_id} · ${count(report.subjects,'subject')} · ${count(report.relationships,'relationship')} · ${count(report.systems,'system')} · ${count(report.claims,'claim')}`));
  if(!report.findings.length)$('findings').append(text('li','No findings under the current native rules. This does not validate extra metadata or establish genealogical truth, decide inheritance or approve consumer adoption.','empty'));
  for(const finding of report.findings){
    const row=text('li','',finding.severity);row.append(text('span',finding.severity.toUpperCase(),`badge ${finding.severity}`),text('strong',finding.code),text('p',finding.message),text('p',`Native location: ${finding.location}`));
    const button=text('button','Find first matching location','find-location');button.onclick=()=>navigate(finding.location);row.append(button);$('findings').append(row);
  }
  if(report.ignored_fields.length){$('ignored-section').hidden=false;for(const field of report.ignored_fields)$('ignored-fields').append(text('li',field));}
  showDeclared(report);update();$('findings-title').focus();
}
$('document').oninput=()=>{invalidateSource();undo={source,label};source=$('document').value;label='edited current JSON';update();};
$('document').onkeydown=event=>{if((event.ctrlKey||event.metaKey)&&event.key==='Enter'){event.preventDefault();$('check').click();}};
$('check').onclick=()=>{
  if(!ready||busy||reading)return;clearResults('Running native Rust checks…');
  if(encoder.encode(source).length>MAX_BYTES){$('result-status').textContent='Browser limit: document exceeds 256 KiB. Current input is retained; use the native CLI for larger documents.';return;}
  busy=true;const id=++job;update();workerTimer=setTimeout(()=>{if(job===id&&busy)engineFailure('Computation timed out. Inputs retained; restart the engine or use the native CLI.');},10000);
  worker.postMessage({id,request:JSON.stringify({document:source})});
};
$('cancel').onclick=()=>{stopWorker('Computation cancelled.');clearResults('Computation cancelled; no result from that run is shown.');restart();};
$('restart').onclick=()=>{clearResults('Engine restarted. Check the current JSON to refresh findings.');restart();};
$('undo').onclick=()=>{if(!undo)return;invalidateSource();const old=undo;undo=null;setSource(old.source,old.label,{remember:false});};
$('restore').onclick=()=>{if(!opened)return;invalidateSource();setSource(opened.text,opened.name);};
$('file').onchange=async event=>{
  const file=event.target.files[0];event.target.value='';if(!file)return;
  const epoch=invalidateSource();reading=true;rejected=null;$('file-status').textContent=`Reading ${file.name}…`;update();let timer;
  try{
    if(file.size>MAX_BYTES)throw new Error('File exceeds 256 KiB. Use the native CLI for larger documents.');
    const bytes=await Promise.race([file.arrayBuffer(),new Promise((_,reject)=>{timer=setTimeout(()=>reject(new Error('File read timed out.')),8000);})]);
    if(epoch!==sourceEpoch)return;const value=decoder.decode(bytes);
    opened={name:file.name,file,text:value};setSource(value,file.name);$('original-status').textContent=`Original file: ${file.name} · ${file.size} exact bytes, retained independently of edits.`;
    $('file-status').textContent=`Opened ${file.name}. Check its current JSON.`;
  }catch(error){if(epoch!==sourceEpoch)return;rejected=file;$('file-status').textContent=`Could not open ${file.name}: ${error.message} Previous document retained. Rejected bytes remain downloadable.`;}
  finally{clearTimeout(timer);if(epoch===sourceEpoch){reading=false;update();}}
};
async function loadExample(initial=false){
  const epoch=invalidateSource();reading=true;update();const name=$('example').value;
  const controller=new AbortController(),timeout=setTimeout(()=>controller.abort(),8000);
  try{const response=await fetch(`examples/${name}.json`,{cache:'no-store',signal:controller.signal});if(!response.ok)throw new Error('Example could not be loaded.');const bytes=await response.arrayBuffer();if(bytes.byteLength>MAX_BYTES)throw new Error('Example exceeds 256 KiB.');const value=decoder.decode(bytes);if(epoch!==sourceEpoch)return;setSource(value,`synthetic example · ${name}`,{remember:!initial});$('file-status').textContent='Synthetic example loaded. References are illustrative; no external files are fetched.';}
  catch(error){if(epoch===sourceEpoch)$('file-status').textContent=`Could not load example: ${error.message}. Previous document retained.`;}
  finally{clearTimeout(timeout);if(epoch===sourceEpoch){reading=false;update();}}
}
$('load-example').onclick=()=>loadExample();
function download(body,name,type='application/json'){
  const url=URL.createObjectURL(body instanceof Blob?body:new Blob([body],{type}));const link=document.createElement('a');link.href=url;link.download=name;link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
}
$('save-current').onclick=()=>download(encoder.encode(source),'current-genes.json');
$('save-original').onclick=()=>opened&&download(opened.file,opened.name,'application/octet-stream');
$('save-rejected').onclick=()=>rejected&&download(rejected,rejected.name,'application/octet-stream');
$('save-findings').onclick=()=>findingsRaw&&download(findingsRaw,'genes-findings.json');
$('save-report').onclick=()=>rawReport&&download(rawReport,'genes-workbench-report.json');
restart();loadExample(true);update();
