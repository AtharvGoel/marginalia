const {spawnSync,spawn}=require('node:child_process');
const path=require('node:path'),fs=require('node:fs');
const mode=process.argv[2];
const target=path.resolve('probe/target');
process.env.CARGO_TARGET_DIR=target;
const bin=path.join(target,mode==='dev'?'debug':'release','marginalia-lab.exe');
function run(file,...args){
 const p=spawnSync(file,args,{stdio:'inherit'});
 if(p.error)throw p.error;
 if(p.status!==0)process.exit(p.status??1);
}
const node=(...args)=>run(process.execPath,...args);
if(!['dev','start','check','dist'].includes(mode))throw Error('Unknown build mode');
if(mode==='start'){
 const exe=path.resolve('release/win-unpacked/Marginalia.exe');
 if(!fs.existsSync(exe))throw Error('Run npm run dist first.');
 spawn(exe,[],{detached:true,stdio:'ignore'}).unref();
}else{
 node(process.env.npm_execpath,'run','build');
 node('native/prepare.cjs');
 const flags=['--manifest-path','native/Cargo.toml','--locked'];
 if(mode!=='dev')flags.push('--release');
 if(mode==='check'){
  node('native/fixture.cjs');
  run('cargo','test',...flags,'--lib');
  flags.push('--features','automation');
 }
 if(mode==='dist'&&process.env.MARGINALIA_STABLE==='1')flags.push('--features','stable');
 run('cargo','build',...flags);
 if(mode==='dev')run(bin);
 if(mode==='check'){
  node('probe/check.cjs','--native');
  node('native/restart.cjs');
  node('native/migration.cjs');
 }
 if(mode==='dist')run('pwsh.exe','-NoProfile','-NonInteractive','-File','native/package.ps1',...(process.env.MARGINALIA_STABLE==='1'?['-Stable']:[]));
}
