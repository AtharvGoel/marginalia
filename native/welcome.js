const invoke=window.__TAURI_INTERNALS__.invoke;
const root=document.getElementById('root');
async function start(action){
 let timer;
 try{
  if(action==='copy'){
   root.querySelectorAll('button').forEach(el=>el.disabled=true);
   const status=root.querySelector('[role=status]');
   status.textContent='Checking storage and library integrity…';
   timer=setInterval(async()=>{
    const [done,total]=await invoke('migration_status');
    if(total){
     status.textContent=done===total?'Checking notes and preferences…':'Copying book '+(done+1)+' of '+total;
     const bar=root.querySelector('progress');
     if(bar){bar.hidden=false;bar.max=total;bar.value=done;}
    }
   },350);
  }
  if(await invoke('initialize',{action})){
   window.marginaliaFonts=await invoke('extra_fonts');
   root.replaceChildren();
   await import('./reader-entry');
  }else if(action!=='later')welcome();
 }catch(error){welcome(String(error));}
 finally{clearInterval(timer);}
}
function welcome(error=''){
 root.innerHTML=`<main style="max-width:560px;margin:10vh auto;padding:36px;line-height:1.6;background:#fffdf8;color:#203125;border-radius:16px">
 <h1 style="font:34px Georgia">Welcome to Marginalia</h1>
 <p role="alert"></p><p class="intro">Bring your books, notes, highlights, bookmarks and settings into this edition? Close the earlier app before copying. Your existing library stays separate and unchanged.</p>
 <p class="intro">Starting fresh creates an empty library and skips this offer on future launches.</p>
 <progress hidden style="width:100%"></progress><p role="status"></p>
 <div style="display:flex;gap:12px;flex-wrap:wrap"><button class="primary" data-choice="copy">Import existing library</button>
 <button data-choice="fresh">Start fresh</button><button data-choice="later">Decide later</button></div></main>`;
 root.querySelector('[role=alert]').textContent=error;
 if(error&&!error.includes('Copy stopped')){
  root.querySelectorAll('.intro,[data-choice=fresh]').forEach(el=>el.remove());
  const retry=root.querySelector('[data-choice=copy]');retry.dataset.choice='check';retry.textContent='Retry';
 }
 for(const button of root.querySelectorAll('button'))button.onclick=()=>start(button.dataset.choice);
 root.querySelector('button').focus();
}
await start('check');
