// Run from the experimental repository with ELECTRON_BASELINE pointing at win-unpacked/Marginalia.exe.
const {chromium,_electron,expect}=require('@playwright/test');
const {spawn,execFile}=require('node:child_process');
const {promisify}=require('node:util');
const fs=require('node:fs/promises'),path=require('node:path'),os=require('node:os');
const wait=ms=>new Promise(r=>setTimeout(r,ms));
const seconds=Number(process.env.READING_SECONDS||60);
const sample=path.resolve('test-results/sample.epub');
async function metrics(pid){
 const script=`
 $all=Get-CimInstance Win32_Process
 $ids=@(${pid})
 do {$more=@($all | Where-Object {$_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids} | ForEach-Object ProcessId); $ids+=$more}while($more.Count)
 $battery=Get-CimInstance -Namespace root/wmi BatteryStatus -ErrorAction SilentlyContinue | Select-Object -First 1
 $processes=Get-Process -Id $ids -ErrorAction SilentlyContinue
 [pscustomobject]@{time=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds(); workingMiB=($processes|Measure-Object WorkingSet64 -Sum).Sum/1MB; cpu=($processes|Measure-Object CPU -Sum).Sum; processes=$processes.Count; capacity=$battery.RemainingCapacity; plugged=$battery.PowerOnline} | ConvertTo-Json -Compress`;
 const r=await promisify(execFile)('powershell.exe',['-NoProfile','-Command',script],{windowsHide:true});
 const data=JSON.parse(r.stdout);
 expect(data.processes).toBeGreaterThan(1);
 return data;
}
async function native(root){
 const server=require('node:net').createServer();
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 const port=server.address().port;
 await new Promise(resolve=>server.close(resolve));
 const child=spawn('probe/target/release/marginalia-lab.exe',[],{env:{...process.env,MARGINALIA_LAB_TEST:root,MARGINALIA_LAB_PORT:String(port)}});
 const endpoint='http://127.0.0.1:'+port;
 try{
 for(let i=0;i<300&&child.exitCode===null;i++){
  if(await fetch(endpoint+'/json/version').then(r=>r.ok).catch(()=>false))break;
  await wait(100);
 }
 const browser=await chromium.connectOverCDP(endpoint);
 const ctx=browser.contexts()[0];
 const page=ctx.pages()[0]||await ctx.waitForEvent('page',{timeout:15000});
 return {page,pid:child.pid,close:async()=>{await browser.close();child.kill();await wait(1000);}};
 }catch(e){child.kill();throw e;}
}
async function electron(root){
 const env={...process.env,NODE_ENV:'test',EPUB_READER_TEST_DATA:root};
 delete env.ELECTRON_RUN_AS_NODE;
 const app=await _electron.launch({args:[],executablePath:process.env.ELECTRON_BASELINE,env});
 return {page:await app.firstWindow(),pid:app.process().pid,close:()=>app.close(),app};
}
async function run(host){
 const root=await fs.mkdtemp(path.join(os.tmpdir(),'marginalia-compare-'));
 let session;
 try{
 // Seed a book, then restart so neither startup measurement includes import.
 if(host===native)await fs.copyFile(sample,path.join(root,'sample.epub'));
 session=await host(root);
 const p=session.page;
 if(host===electron){
  await session.app.evaluate(({dialog},file)=>{dialog.showOpenDialog=async()=>({canceled:false,filePaths:[file]});},sample);
  await p.getByRole('button',{name:'Add books'}).click();
 }
 const book=page=>page.getByRole('button',{name:'Read A Quiet Beginning',exact:true});
 await book(p).waitFor();
 if(host===native)await fs.unlink(path.join(root,'sample.epub'));
 await session.close();session=null;
 const start=performance.now();
 session=await host(root);
 const {page,pid}=session;
 await book(page).waitFor();
 const startup=performance.now()-start;
 const t=performance.now();
 await book(page).click();
 await expect(page.frameLocator('iframe').first().locator('h1')).toBeInViewport({timeout:15000});
 const open=performance.now()-t;
 console.log(host.name,{startup,open});
 await wait(3000);
 const idle=await metrics(pid);
 await wait(seconds*1000);
 const reading=await metrics(pid);
 for(let i=0;i<40;i++){
 await page.getByRole('button',{name:i%2?'← Previous':'Next →',exact:true}).click();
 await wait(300);
 }
 const turns=await metrics(pid);
 const cpu=(a,b)=>(b.cpu-a.cpu)*100000/(b.time-a.time);
 const result={host:host.name,startup,open,idle,reading,turns,readingCPU:cpu(idle,reading),turnCPU:cpu(reading,turns)};
 console.log(JSON.stringify(result));
 await fs.writeFile('test-results/'+host.name+(process.argv.includes('--reverse')?'-reverse':'')+'.json',JSON.stringify(result,null,2));
 }finally{await session?.close();await fs.rm(root,{recursive:true,force:true,maxRetries:10,retryDelay:300});}
}
module.exports={native};
if(require.main===module)(async()=>{
 if(!process.env.ELECTRON_BASELINE)throw Error('Set ELECTRON_BASELINE to the unpacked Electron executable');
 for(const host of process.argv.includes('--reverse')?[electron,native]:[native,electron])await run(host);
})().catch(e=>{console.error(e);process.exitCode=1});
