param([switch]$Validate,[switch]$Stable,[switch]$OnlineFonts)
$ErrorActionPreference='Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$nsis=(Get-Command makensis.exe -ErrorAction SilentlyContinue).Source
if(!$nsis -and (Test-Path 'C:\Program Files (x86)\NSIS\makensis.exe')){$nsis='C:\Program Files (x86)\NSIS\makensis.exe'}
if(!$nsis){
 $nsis=Get-ChildItem "$env:LOCALAPPDATA\electron-builder\Cache" -Filter makensis.exe -Recurse | Sort-Object {$_.FullName.Length} | Select-Object -First 1 -ExpandProperty FullName
}
if(!$nsis){throw 'Install NSIS 3 and add makensis.exe to PATH.'}
$version=(Get-Content native/tauri.conf.json -Raw | ConvertFrom-Json).version
if($version -notmatch '^\d+\.\d+\.\d+$'){throw 'Invalid version'}
function Build-Setup([string]$out,[string]$number,[string[]]$flags){
 & $nsis /V2 "/DVERSION=$number" "/DOUTPUT=$out" @flags native\installer.nsi
 if($LASTEXITCODE -or !(Test-Path -LiteralPath $out)){throw 'Installer build failed'}
}
if($Validate){
 $test=Join-Path $env:TEMP ("Marginalia-Setup-Test-"+[guid]::NewGuid())
 $key='HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\MarginaliaTauriValidation'
 $link=Join-Path ([Environment]::GetFolderPath('Programs')) 'Marginalia Installer Test.lnk'
 if((Test-Path $key) -or (Test-Path $link)){throw 'An existing validation install must be removed before testing.'}
 $out="$PWD\test-results\validate-setup.exe"
 $options=@('/DVALIDATION')
 if($OnlineFonts){$options+='/DCHECKFONTS'}
 function Install-Check([string]$number){
  Build-Setup $out $number $options
  $proc=Start-Process -FilePath $out -WindowStyle Hidden -ArgumentList "/S /D=$test" -PassThru -Wait
  $info=Get-ItemProperty -LiteralPath $key
  if($proc.ExitCode -or $info.InstallLocation -ne $test -or $info.DisplayVersion -ne $number -or !(Test-Path $link)){throw 'Installation failed'}
  if((Get-FileHash "$test\Marginalia.exe").Hash -ne (Get-FileHash probe\target\release\marginalia-lab.exe).Hash){throw 'Binary mismatch'}
  if($OnlineFonts -and (!(Test-Path "$test\Fonts\Lora.ttf") -or !(Test-Path "$test\Fonts\Literata.ttf"))){throw 'Optional fonts missing'}
  if(!$OnlineFonts -and (Test-Path "$test\Fonts")){throw 'Unexpected font download'}
 }
 function Uninstall-Check {
  if((Get-ItemProperty -LiteralPath $key).InstallLocation -ne $test){throw 'Unrecognised validation folder'}
  $proc=Start-Process -FilePath "$test\Uninstall.exe" -WindowStyle Hidden -ArgumentList "/S _?=$test" -Wait -PassThru
  if($proc.ExitCode -or (Test-Path $link) -or (Test-Path $key) -or (Test-Path "$test\Marginalia.exe") -or (Test-Path "$test\Fonts")){throw 'Uninstall failed'}
  if(Test-Path "$test\Uninstall.exe"){Remove-Item -LiteralPath "$test\Uninstall.exe"}
 }
 try{
  Install-Check '0.4.99'
  Install-Check $version
  Uninstall-Check
  Install-Check $version
  Uninstall-Check
  Write-Host 'PASS separate registration, Start shortcut, upgrade, uninstall and reinstall'
 }finally{
  if((Test-Path $key) -and (Test-Path "$test\Uninstall.exe")){Uninstall-Check}
  if((Test-Path $test) -and !(Get-ChildItem -LiteralPath $test -Force)){[IO.Directory]::Delete($test)}
 }
 exit 0
}
$flags=@()
if($Stable){$flags+='/DSTABLE'}
$release=New-Item -ItemType Directory -Path "$PWD\release" -Force
if($release.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Unexpected release path'}
$out="$PWD\test-results\Marginalia-Setup-x64.exe"
Build-Setup $out $version $flags
$app=New-Item -ItemType Directory -Path "$release\win-unpacked" -Force
if($app.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Unexpected unpacked path'}
Copy-Item -LiteralPath probe\target\release\marginalia-lab.exe -Destination "$app\Marginalia.exe" -Force
Copy-Item -LiteralPath $out -Destination "$release\Marginalia-Setup-x64.exe" -Force
Get-ChildItem -LiteralPath $release -File | Where-Object { $_.Name -match '^Marginalia( Preview)? Setup \d+\.\d+\.\d+\.exe(\.blockmap)?$' -and !($_.Attributes -band [IO.FileAttributes]::ReparsePoint) } | ForEach-Object {Remove-Item -LiteralPath $_.FullName}
Get-FileHash "$release\Marginalia-Setup-x64.exe"
