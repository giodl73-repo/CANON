import init,{evaluate,engine_info} from './pkg/flora_plant_workbench.js';
let ready=false;
self.onmessage=({data})=>{
  if(!ready||!Number.isSafeInteger(data?.id)||typeof data.request!=='string')return;
  try{self.postMessage({type:'result',id:data.id,report:evaluate(data.request)});}
  catch(error){self.postMessage({type:'failed',id:data.id,message:String(error)});}
};
try{
  await init();
  const document=JSON.stringify({document_id:'demo:readiness',plants:[]});
  const probe=JSON.parse(evaluate(JSON.stringify({document})));
  if(probe.kind!=='report'||probe.document_id!=='demo:readiness'||probe.errors!==0){
    throw new Error('Rust validator startup check failed.');
  }
  ready=true;
  self.postMessage({type:'ready',info:engine_info()});
}
catch(error){self.postMessage({type:'failed',message:String(error)});}
