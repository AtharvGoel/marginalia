$ErrorActionPreference='Stop'
$root=Join-Path (Split-Path $PSScriptRoot) 'test-results'
$env:PATH="$root\wv\runtimes\win-x64\native;$env:PATH"
Add-Type -AssemblyName System.Windows.Forms
foreach ($name in 'Core','WinForms') {
 Add-Type -Path "$root\wv\lib\net462\Microsoft.Web.WebView2.$name.dll"
}
$form=New-Object Windows.Forms.Form
$form.ClientSize=New-Object Drawing.Size(1200,800)
$view=New-Object Microsoft.Web.WebView2.WinForms.WebView2
$view.Dock='Fill'
$form.Controls.Add($view)
$view.add_CoreWebView2InitializationCompleted({
 param($sender,$event)
 if (!$event.IsSuccess) {Write-Host $event.InitializationException; $form.Close(); return}
 $view.CoreWebView2.SetVirtualHostNameToFolderMapping('probe.example',"$root\site",[Microsoft.Web.WebView2.Core.CoreWebView2HostResourceAccessKind]::DenyCors)
 $view.CoreWebView2.Navigate('https://probe.example/index.html')
})
$form.add_Shown({$null=$view.EnsureCoreWebView2Async($null)})
[Windows.Forms.Application]::Run($form)
