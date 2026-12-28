const fs=require('node:fs/promises');
const {fixture}=require('../tests/fixture.cjs');
const {openLibraryService}=require('../electron/library-service.cjs');
(async()=>{
 await fs.mkdir('test-results',{recursive:true});
 const file='test-results/sample.epub';
 await fs.writeFile(file,await fixture());
 const lib=await openLibraryService('test-results/electron-source');
 try{
 const [book]=await lib.importFiles([file]);
 const pos='epubcfi(/6/2!/4/2/1:2)';
 await lib.update(book.id,{location:pos,bookmarks:[pos]});
 await lib.setPreferences({...require('../shared/reading-defaults.json'),theme:'dark'});
 await lib.saveAnnotation(book.id,{text:'word',cfi:'epubcfi(/6/2!/4/2,/1:0,/1:4)',color:'green',note:'Migrated'});
 }finally{await lib.close();}
})();
