const fs=require('node:fs');
const out='test-results/native';
fs.cpSync('dist',out,{recursive:true});
const html=fs.readFileSync('dist/index.html','utf8')
 .replace("connect-src 'self' ws://127.0.0.1:5173","connect-src 'self' ipc: http://ipc.localhost")
 .replace('<title>Marginalia</title>','<title>Marginalia Lab</title><script src="./lab.js"></script>');
if(!html.includes('lab.js'))throw Error('Missing reader entry point');
fs.writeFileSync(out+'/index.html',html);
fs.copyFileSync('native/bridge.js',out+'/lab.js');
