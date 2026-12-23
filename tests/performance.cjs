const { _electron, expect } = require('@playwright/test');
const { execFile } = require('node:child_process');
const fs = require('node:fs/promises');
const path = require('node:path');
const os = require('node:os');
const { setTimeout: wait } = require('node:timers/promises');
const { fixture } = require('./fixture.cjs');
const seconds = Number(process.env.READING_SECONDS || 60);
if (!Number.isInteger(seconds) || seconds < 10) throw Error('Use at least 10 seconds');
const batches=Number(process.env.TURN_BATCHES || 1);
if(!Number.isInteger(batches)||batches<1)throw Error('Use one or more page-turn batches');
const executablePath = path.resolve(process.env.EPUB_TEST_EXECUTABLE || 'release/win-unpacked/Marginalia.exe');

async function telemetry() {
 const script = `
 $battery = Get-CimInstance -Namespace root/wmi BatteryStatus -ErrorAction SilentlyContinue | Select-Object -First 1
 $ids = (Get-Process -Name Marginalia | Where-Object Path -eq $env:BENCH_EXE).Id -join '|'
 $gpu = (Get-Counter '\\GPU Engine(*)\\Utilization Percentage' -ErrorAction SilentlyContinue).CounterSamples |
   Where-Object { $_.InstanceName -match "^pid_($ids)_" -and $_.Status -le 1 } |
   Measure-Object CookedValue -Maximum
 [pscustomobject]@{timeMs=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds(); online=$battery.PowerOnline; capacity=$battery.RemainingCapacity; discharge=$(if ($battery.DischargeRate -gt 0 -and $battery.DischargeRate -lt 2147483647) { $battery.DischargeRate }); peakEngine=$gpu.Maximum} | ConvertTo-Json -Compress`;
 return new Promise(resolve => execFile('powershell.exe', ['-NoProfile','-Command',script],
  {windowsHide:true,env:{...process.env,BENCH_EXE:executablePath}}, (err,out)=>{
   try {
    const sample=JSON.parse(out);
    if(!Number.isFinite(sample.discharge))sample.discharge=null;
    resolve(sample);
   } catch {resolve(null);}
  }));
}
async function run(){
 const dir=await fs.mkdtemp(path.join(os.tmpdir(),'marginalia-perf-'));
 let app;
 try {
  const file=path.join(dir,'sample.epub');
  await fs.writeFile(file,await fixture());
  const env={...process.env,NODE_ENV:'test',EPUB_READER_TEST_DATA:path.join(dir,'data')};
  delete env.ELECTRON_RUN_AS_NODE;
  const start=performance.now();
  app=await _electron.launch({executablePath,args:[],env});
  const page=await app.firstWindow();
  await page.getByRole('heading',{name:'My library.'}).waitFor();
  console.log('Startup ms',Math.round(performance.now()-start));
  async function sample(label,duration,action){
   const metrics=()=>app.evaluate(({app})=>app.getAppMetrics().map(p=>({
    pid:p.pid, cpu:p.cpu.cumulativeCPUUsage, kb:p.memory.workingSetSize
   })));
   const before=await metrics(), t=performance.now();
   const readings=[];
   const monitor=(async()=>{
    do {
     readings.push(await telemetry());
     if(performance.now()-t+5000>=duration*1000) break;
     await wait(3000);
    } while(performance.now()-t<duration*1000);
   })();
   if(action)await action();
   await wait(Math.max(0,duration*1000-(performance.now()-t)));
   const after=await metrics(), elapsed=(performance.now()-t)/1000;
   const cpu=after.reduce((n,p)=>n+p.cpu-(before.find(q=>q.pid===p.pid)?.cpu??0),0);
   console.log(label,JSON.stringify({elapsed,oneCorePercent:100*cpu/elapsed,
    workingMiB:after.reduce((n,p)=>n+p.kb,0)/1024, processes:after.length}));
   await monitor;
   console.log('Windows samples',JSON.stringify(readings));
  }
  await wait(2000);
  await sample('shelf',10);
  await app.evaluate(({dialog},file)=>{dialog.showOpenDialog=async()=>({canceled:false,filePaths:[file]});},file);
  await page.getByRole('button',{name:'Add books'}).click();
  const read=page.getByRole('button',{name:'Read A Quiet Beginning',exact:true});
  await read.waitFor();
  const open=performance.now();
  await read.click();
  await expect(page.frameLocator('iframe').getByRole('heading',{name:'The beginning',exact:true})).toBeVisible();
  console.log('Open ms',Math.round(performance.now()-open));
  await wait(2000);
  await sample('reading',seconds);
  const cdp=await page.context().newCDPSession(page);
  const heap=async()=>{
   await cdp.send('HeapProfiler.collectGarbage');
   console.log('Renderer heap bytes', (await cdp.send('Runtime.getHeapUsage')).usedSize);
  };
  await heap();
  for(let batch=0;batch<batches;batch++){
   await sample('turns',15,async()=>{
    for(let i=0;i<40;i++){
     await page.getByRole('button',{name:i%2?'← Previous':'Next →',exact:true}).click();
     await wait(300);
    }
   });
   await wait(1000);
   await heap();
  }
  await app.evaluate(({BrowserWindow})=>BrowserWindow.getAllWindows()[0].minimize());
  await wait(2000);
  await sample('minimized',10);
 } finally {
  await app?.close();
  await fs.rm(dir,{recursive:true,force:true,maxRetries:4});
 }
}
run().catch(e=>{console.error(e);process.exitCode=1;});
