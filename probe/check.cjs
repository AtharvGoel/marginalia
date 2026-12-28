const {chromium,expect}=require('@playwright/test');
const {spawn}=require('node:child_process');
const fs=require('node:fs/promises'),path=require('node:path'),os=require('node:os');
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const native=process.argv.includes('--native');
const tauri=process.argv.includes('--tauri');
(async()=>{
 const profile=await fs.mkdtemp(path.join(os.tmpdir(),'marginalia-webview-'));
 const server=require('node:net').createServer();
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 const {port}=server.address();
 await new Promise(resolve=>server.close(resolve));
 if(native)await fs.copyFile('test-results/sample.epub',path.join(profile,'sample.epub'));
 const child=spawn(native?'probe/target/release/marginalia-lab.exe':tauri?'probe/target/debug/marginalia-probe.exe':'powershell.exe',
  (native||tauri)?[]:['-NoProfile','-STA','-Command',await fs.readFile('probe/host.ps1','utf8').then(s=>s.replace('$PSScriptRoot',"(Resolve-Path 'probe').Path"))],
  {windowsHide:true,stdio:'inherit',env:{...process.env,MARGINALIA_LAB_TEST:profile,MARGINALIA_LAB_PORT:String(port),WEBVIEW2_USER_DATA_FOLDER:profile,
   WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-port='+port}});
 let browser,page;
 try {
  const endpoint='http://127.0.0.1:'+port;
  for(let i=0;i<200&&child.exitCode===null;i++){
   if(await fetch(endpoint+'/json/version').then(r=>r.ok).catch(()=>false))break;
   await sleep(200);
  }
  if(child.exitCode!==null)throw Error('Host exited with '+child.exitCode);
  browser=await chromium.connectOverCDP(endpoint);
  const context=browser.contexts()[0];
  page=context.pages()[0]||await context.waitForEvent('page',{timeout:10000});
  page.setDefaultTimeout(9000);
  const errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  const button=name=>page.getByRole('button',{name,exact:true});
  const frame=()=>page.frameLocator('iframe').first();
  const read=async()=>{
   await button('Read A Quiet Beginning').click();
   await expect(page.locator('.epub-host')).toHaveAttribute('data-layout',/paginated|scroll/,{timeout:12000});
  };
  const position=()=>page.evaluate(async()=>(await window.reader.list())[0].location);
  const mark=page.locator('.marginalia-highlight');
  const aligned=async()=>{
   await expect(page.locator('.loading')).toHaveCount(0);
   await expect(mark).toBeInViewport();
   await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(true)))));
   await expect(mark).toBeVisible();
   await expect.poll(async()=>{
    const a=await mark.boundingBox(),b=await frame().locator('p').first().boundingBox();
    return !!(a&&b&&a.width>100&&a.y>=b.y-5&&a.y<b.y+b.height+5);
   }).toBe(true);
  };
  await read();
  console.log('Host',page.url(),browser.version());
  await expect(frame().getByText('The beginning',{exact:true})).toBeVisible();
  expect(await page.evaluate(()=>!!window.compromised)).toBe(false);
  await expect.poll(position).toMatch(/^epubcfi/);
  const initial=await position();
  if(native){
   await page.getByRole('button',{name:'＋ Bookmark',exact:true}).click();
   await expect.poll(()=>page.evaluate(async()=>(await window.reader.list())[0].bookmarks)).toContain(initial);
   await page.keyboard.press('F11');
   await expect.poll(()=>page.evaluate(()=>window.reader.getFullscreen())).toBe(true);
   await page.keyboard.press('Escape');
   await expect.poll(()=>page.evaluate(()=>window.reader.getFullscreen())).toBe(false);
   await expect(page.locator('.loading')).toHaveCount(0);
  }
  await button('Next →').click();
  await expect.poll(position).not.toBe(initial);
  const pageTwo=await position();
  await page.reload();
  await read();
  expect(await position()).toBe(pageTwo);
  await expect(frame().locator('h1')).not.toBeInViewport();
  await button('← Previous').click();
  await expect(frame().locator('h1')).toBeVisible();
  console.log('PASS pagination and rendering');
  await frame().locator('p').first().click({clickCount:3});
  await button('Highlight yellow').click();
  await aligned();
  await button('Notes').click();
  await button('Edit annotation').click();
  await button('Add note').click();
  await page.getByLabel('Your note').fill('Preserve this thought');
  await button('Save note').click();
  await expect(page.locator('.annotation-preview')).toContainText('Preserve this thought');
  await button('Reading settings').click();
  await page.getByLabel('Reading font',{exact:true}).selectOption('sans');
  await page.getByLabel('Reading mode',{exact:true}).selectOption('scroll');
  await button('Close reading settings').click();
  await expect(page.locator('.epub-host')).toHaveAttribute('data-layout','scroll');
  await aligned();
  const before=await mark.screenshot({path:'test-results/before.png',scale:'css'});
  await page.screenshot({path:'test-results/reflow.png'});
  console.log('PASS mouse selection, highlight, note and scroll reflow');
  await button('Chapters').click();
  await button('A second chapter').click();
  const chapter=page.getByRole('button',{name:'A second chapter',exact:true});
  await expect(chapter).toHaveAttribute('aria-current','location');
  await expect.poll(position).not.toBe(initial);
  const saved=await position();
  if(native)await expect.poll(()=>page.evaluate(async()=>(await window.reader.list())[0].bookmarks)).toContain(initial);
  await page.reload();
  await read();
  await expect(chapter).toHaveAttribute('aria-current','location');
  expect(await position()).toBe(saved);
  const second=page.frames().find(f=>f!==page.mainFrame()&&f.url().includes('two.xhtml')) ||
    (await Promise.all(page.frames().slice(1).map(async f=>await f.locator('#note').count()?f:null))).find(Boolean);
  expect(second).toBeTruthy();
  await expect(second.locator('#note')).toBeInViewport();
  await expect.poll(()=>second.locator('img').evaluate(el=>el.naturalWidth)).toBe(1);
  await button('Notes').click();
  await expect(page.locator('.annotation-preview')).toContainText('Preserve this thought');
  await button('Go to passage').click();
  await aligned();
  const after=await mark.screenshot({path:'test-results/after.png',scale:'css'});
  await require('./visual.cjs').comparePassage(page,before,after);
  await expect(page.getByRole('alert')).toHaveCount(0);
  expect(errors).toEqual([]);
  console.log('PASS saved chapter CFI, note and highlight after reload');
 }catch(e){
  if(page){console.log(page.url(),(await page.locator('body').innerText().catch(()=>'' )).slice(0,400));await page.screenshot({path:'test-results/failure.png'}).catch(()=>{});}
  throw e;
 }finally{
  await browser?.close();
  if(child.exitCode===null)child.kill();
  await fs.rm(profile,{recursive:true,force:true,maxRetries:10,retryDelay:300}).catch(()=>console.warn('Temporary profile still in use',profile));
 }
})().catch(e=>{console.error(e);process.exitCode=1;});
