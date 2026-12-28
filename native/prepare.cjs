const fs=require('node:fs');
const out='test-results/native';
fs.cpSync('dist',out,{recursive:true});
const template=fs.readFileSync('dist/index.html','utf8');
const entry=template.match(/<script type="module"[^>]*src="([^"]+)"/)?.[1];
if(!entry)throw Error('Missing Vite entry');
const html=template.replace("style-src 'self'","style-src 'self' blob:").replace("connect-src 'self' ws://127.0.0.1:5173","connect-src 'self' ipc: http://ipc.localhost")
 .replace('<title>Marginalia</title>','<title>Marginalia</title><script src="./lab.js"></script>')
 .replace(entry,'./welcome.js');
fs.writeFileSync(out+'/welcome.js',fs.readFileSync('native/welcome.js','utf8').replace('./reader-entry',entry));
if(!html.includes('lab.js'))throw Error('Missing reader entry point');
fs.writeFileSync(out+'/index.html',html);
fs.copyFileSync('native/bridge.js',out+'/lab.js');
