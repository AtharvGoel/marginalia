const {native}=require('./compare.cjs');
const {expect}=require('@playwright/test');
const fs=require('node:fs/promises'),path=require('node:path'),os=require('node:os');
const {DatabaseSync,backup}=require('node:sqlite');
(async()=>{
 const root=await fs.mkdtemp(path.join(os.tmpdir(),'marginalia-migrate-'));
 let app;
 try{
  const personal=process.argv.includes('--local-library');
  const source=personal?path.join(process.env.APPDATA,'epub-reader'):path.join('test-results',await fs.readFile('test-results/source-name','utf8'));
  const dest=path.join(root,'electron-source');
  await fs.mkdir(path.join(dest,'books'),{recursive:true});
  const db=new DatabaseSync(path.join(source,'library.sqlite'),{readOnly:true});
  const ids=db.prepare('SELECT id FROM books').all();
  const notes=db.prepare('PRAGMA user_version').get().user_version<3?0:db.prepare('SELECT count(*) AS n FROM annotations').get().n;
  const marks=db.prepare('SELECT count(*) AS n FROM bookmarks').get().n;
  await backup(db,path.join(dest,'library.sqlite'));db.close();
  for(const {id} of ids){
   expect(id).toMatch(/^[a-f0-9]{64}$/);
   await fs.copyFile(path.join(source,'books',id+'.epub'),path.join(dest,'books',id+'.epub'));
  }
  app=await native(root);
  const {page}=app;
  const copy=page.getByRole('button',{name:'Import existing library'});
  await copy.waitFor();
  if(!personal){
   const file=path.join(dest,'books',ids[0].id+'.epub');
   await fs.rename(file,file+'.missing');
   await copy.click();
   await expect(page.getByRole('alert')).toContainText('Copy stopped');
   await fs.rename(file+'.missing',file);
  }
  await copy.click();
  await expect(page.getByRole('heading',{name:'My library.'})).toBeVisible({timeout:180000});
  const counts=await page.evaluate(async()=>{
   const books=await window.reader.list();
   let notes=0,marks=0;
   for(const b of books){notes+=(await window.reader.listAnnotations(b.id)).length;marks+=b.bookmarks.length}
   return {books:books.length,notes,marks};
  });
  expect(counts).toEqual({books:ids.length,notes,marks});
  console.log('PASS copied library, bookmark and annotation totals',ids.length,'books');
  let failed=0;const seen=new Set();await expect(page.locator('.book-title')).toHaveCount(ids.length);
  for(let i=0;i<ids.length;i++){
   try{
    const titles=await page.locator('.book-title').allTextContents();
    const index=titles.findIndex(t=>!seen.has(t));
    if(index<0)throw Error('Duplicate titles');
    seen.add(titles[index]);
    await page.locator('.book-title').nth(index).click();
    await expect(page.locator('.epub-host')).toHaveAttribute('data-layout',/paginated|scroll/,{timeout:25000});
    await expect(page.locator('iframe').first()).toBeVisible();
    await expect(page.getByRole('alert')).toHaveCount(0);
   }catch(e){
    failed++;console.log('Failed to render sample',i+1,e.message.slice(0,100));
    if(process.argv.includes('--diagnose'))break;
   }
   await page.reload();
   await expect(page.locator('.book-title')).toHaveCount(ids.length);
  }
  expect(failed).toBe(0);console.log('PASS all opening positions rendered');
 }finally{
  await app?.close();
  await fs.rm(root,{recursive:true,force:true,maxRetries:10,retryDelay:300});
 }
})().catch(e=>{console.error(e.message.slice(0,250));process.exitCode=1});
