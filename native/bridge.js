// Tauri-only entry. Run before React imports desktop.ts.
(()=>{
 const invoke=(name,args)=>window.__TAURI_INTERNALS__.invoke(name,args).catch(error=>{throw new Error(String(error))});
 const call=(op,id='',value=null)=>invoke('library',{op,id,value});
 const listeners=new Set();
 async function full(mode){
  const state=await invoke('fullscreen',{mode});
  for(const cb of listeners)cb(state);
  return state;
 }
 window.reader={
  list:()=>call('list'),importBooks:()=>call('import'),inspectBook:id=>call('inspect',id),
  read:async id=>new Uint8Array(await invoke('read_book',{id})),
  update:(id,v)=>call('update',id,v),remove:id=>call('remove',id),
  listAnnotations:id=>call('notes',id),saveAnnotation:(id,v)=>call('save',id,v),
  removeAnnotation:(id,key)=>call('delete',id,key),
  searchWeb:text=>invoke('search',{text}),
  getPreferences:()=>call('get'),setPreferences:p=>call('prefs','',p),migratePreferences:p=>call('migrate','',p),
  toggleFullscreen:()=>full('toggle'),setFullscreen:v=>full(v?'on':'off'),getFullscreen:()=>full('get'),
  onFullscreen:cb=>{listeners.add(cb);return ()=>listeners.delete(cb)}
 };
})();
