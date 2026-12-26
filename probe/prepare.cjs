const fs=require('node:fs');
const {fixture}=require('../tests/fixture.cjs');
(async()=>{
 fs.cpSync('dist','test-results/site',{recursive:true});
 const file='test-results/site/index.html';
 fs.writeFileSync(file,fs.readFileSync(file,'utf8').replace('<head>','<head><script src="./probe.js"></script>'));
 const book=(await fixture()).toString('base64');
 fs.writeFileSync('test-results/site/probe.js', 'const sample="'+book+'";\n'+fs.readFileSync('probe/bridge.js','utf8'));
})();
