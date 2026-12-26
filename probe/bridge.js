// Generated book only. No OS or personal library access.
const get=(key,fallback)=>JSON.parse(localStorage.getItem(key))??fallback;
function put(key,value){localStorage.setItem(key,JSON.stringify(value));return value;}
const entry=()=>get('book',{id:'fixture',title:'A Quiet Beginning',author:'Reader Test',added:1});
const notes=()=>get('notes',[]);
window.reader={
 list:async()=>[entry()],inspectBook:async()=>({entry:entry(),cover:null}),
 read:async()=>Uint8Array.from(atob(sample),c=>c.charCodeAt(0)),
 update:async(_,patch)=>put('book',{...entry(),...patch}),
 getPreferences:async()=>get('prefs',null),migratePreferences:async p=>p,
 setPreferences:async p=>put('prefs',p),
 getFullscreen:async()=>false,onFullscreen:()=>()=>{},
 listAnnotations:async()=>notes(),
 saveAnnotation:async(bookId,item)=>{
  const all=notes(), old=all.find(a=>a.cfi===item.cfi);
  const record={id:crypto.randomUUID(),bookId,createdAt:Date.now(),...old,...item,updatedAt:Date.now()};
  return put('notes',[...all.filter(a=>a!==old),record]);
 },
 removeAnnotation:async(_,id)=>put('notes',notes().filter(a=>a.id!==id))
};
