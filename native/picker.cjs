const {native}=require('./compare.cjs');
const {expect}=require('@playwright/test');
const fs=require('node:fs/promises'),path=require('node:path'),os=require('node:os');
const exec=require('node:util').promisify(require('node:child_process').execFile);
(async()=>{
 const root=await fs.mkdtemp(path.join(os.tmpdir(),'marginalia-picker-'));
 let app;
 try{
  app=await native(root);
  const {page,pid}=app;
  await page.getByRole('button',{name:'Add books'}).click();
  await exec('powershell.exe',['-NoProfile','-STA','-Command',`
  $ErrorActionPreference='Stop'
  Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
  $condition=[Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ProcessIdProperty,${pid})
  for($i=0;$i -lt 30;$i++){
   $dialogs=[Windows.Automation.AutomationElement]::RootElement.FindAll([Windows.Automation.TreeScope]::Children,$condition)
   $dialog=$dialogs | Where-Object {$_.Current.ClassName -eq '#32770'} | Select-Object -First 1
   if($dialog){break}
   Start-Sleep -Milliseconds 250
  }
  if(!$dialog){throw 'Test app file dialog missing'}
  Start-Sleep -Milliseconds 700
  $controls=$dialog.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition)
  $edit=$controls | Where-Object {$_.Current.AutomationId -eq '1148' -and $_.Current.ClassName -eq 'Edit'} | Select-Object -First 1
  $open=$controls | Where-Object {$_.Current.AutomationId -eq '1' -and $_.Current.ClassName -eq 'Button'} | Select-Object -First 1
  if(!$edit -or !$open){throw 'Missing file controls'}
  Add-Type -Name Dialog -Namespace Lab -MemberDefinition '[System.Runtime.InteropServices.DllImport("user32.dll", CharSet=System.Runtime.InteropServices.CharSet.Unicode)]
public static extern System.IntPtr SendMessage(System.IntPtr control,int message,System.IntPtr w,string text);'
  $set=[Lab.Dialog]::SendMessage($edit.Current.NativeWindowHandle,12,[IntPtr]::Zero,(Resolve-Path 'test-results/sample.epub').Path)
  if($set -eq [IntPtr]::Zero){throw 'Cannot set test filename'}
  [Lab.Dialog]::SendMessage($open.Current.NativeWindowHandle,245,[IntPtr]::Zero,$null)
  `],{timeout:20000,windowsHide:true});
  await expect(page.locator('.book-title')).toHaveText('A Quiet Beginning',{timeout:10000});
  console.log('PASS native picker imported the generated book');
 }finally{
  await app?.close();
  await fs.rm(root,{recursive:true,force:true,maxRetries:10,retryDelay:300});
 }
})().catch(e=>{console.error(e.stderr||e.message);process.exitCode=1});
