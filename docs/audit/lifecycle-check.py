import os, subprocess, tempfile, pathlib, time, urllib.request, urllib.error, json, shutil
base=pathlib.Path(tempfile.mkdtemp(prefix='sb15-lifecycle-')); docs=base/'docs'; docs.mkdir(); cache=base/'cache'; full=base/'full'
(docs/'alpha.md').write_text('# Assembly\n\nSPEC-482 valve leak inspection and repair.\n')
(docs/'beta.md').write_text('# Shipping\n\nPART-77 packaging and dispatch guidance.\n')
binpath=os.path.abspath('backend/target/release/semanticbench'); hf=os.path.abspath('reference-python/.cache/huggingface')
def run(mode, directory):
 env=os.environ.copy(); env.update(HF_HOME=hf,HF_HUB_OFFLINE='1',DOCUMENT_SOURCE='directory',DOCUMENT_ROOT=str(docs),DATASET_NAME='audit-synthetic',DIRECTORY_INDEX_DIR=str(directory),DIRECTORY_INDEX_MODE=mode,PORT='18081')
 p=subprocess.Popen([binpath],cwd=os.path.dirname(binpath),env=env,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
 try:
  for i in range(150):
   if p.poll() is not None: raise RuntimeError('backend exited: '+p.stderr.read().decode()[-700:])
   try:
    info=json.load(urllib.request.urlopen('http://127.0.0.1:18081/api/info',timeout=1)); break
   except (OSError,urllib.error.URLError): time.sleep(.1)
  else: raise RuntimeError('startup timeout')
  results=[]
  for q in ['SPEC-482','SPEC-999','valve repair','PART-77']:
   for method in ['semantic','bm25','hybrid']:
    req=urllib.request.Request('http://127.0.0.1:18081/api/search/'+method,data=json.dumps({'query':q,'top_k':5}).encode(),headers={'Content-Type':'application/json'})
    d=json.load(urllib.request.urlopen(req)); results.append((q,method,d))
  return info,results
 finally:
  p.terminate()
  try: p.wait(timeout=5)
  except subprocess.TimeoutExpired: p.kill(); p.wait()
def clean(x):
 if isinstance(x,dict): return {k:clean(v) for k,v in x.items() if k not in ('timings','total_ms','query_embedding_ms','ranking_ms','query_processing_ms')}
 if isinstance(x,list): return [clean(v) for v in x]
 return x
try:
 a,_=run('auto',cache); b,_=run('cache-only',cache)
 (docs/'alpha.md').write_text('# Assembly\n\nSPEC-482 revised valve inspection and calibration.\n')
 (docs/'beta.md').rename(docs/'renamed.md'); (docs/'gamma.md').write_text('# Service\n\nPART-88 replace sealing ring.\n')
 i,ir=run('incremental',cache); f,fr=run('rebuild',full)
 print('initial',a['document_count'],a['passage_count'],a['index_lifecycle']['initialization_mode'])
 print('cache-only',b['index_lifecycle']['initialization_mode'])
 print('updated',i['document_count'],i['passage_count'],i['index_lifecycle']['initialization_mode'])
 for (q,m,x),(_,_,y) in zip(ir,fr):
  xx=clean(x); yy=clean(y)
  print(q,m,'equal',xx==yy)
  if xx != yy: print('difference keys',set(xx)^set(yy))
 equal=all(clean(x)==clean(y) for (_,_,x),(_,_,y) in zip(ir,fr))
 print('all_equal',equal)
 assert equal, 'incremental and full responses differ'
finally: shutil.rmtree(base)
