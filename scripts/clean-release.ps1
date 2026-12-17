$ErrorActionPreference = 'Stop'
$project = Split-Path -Parent $PSScriptRoot
$root = Join-Path $project 'release'
$version = (Get-Content -LiteralPath (Join-Path $project 'package.json') -Raw | ConvertFrom-Json).version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Expected a stable release version.' }
$installer = "Marginalia Setup $version.exe"
$folder = Get-Item -LiteralPath $root -Force
if (!$folder.PSIsContainer -or $folder.FullName -ne $root -or ($folder.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Unexpected release directory.' }
foreach ($name in @($installer, 'win-unpacked\Marginalia.exe','win-unpacked\resources\app.asar')) {
    $file = Get-Item -LiteralPath (Join-Path $root $name)
    if ($file.PSIsContainer -or !$file.Length) { throw "Missing build output $name" }
}
$targets = @(Get-ChildItem -LiteralPath $root -Force | Where-Object { $_.Name -notin @($installer,'win-unpacked') })
foreach ($item in $targets) {
    $resolved = (Resolve-Path -LiteralPath $item.FullName).ProviderPath
    if ((Split-Path -Parent $resolved) -ne $root -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw "Unexpected release path $resolved" }
    if ($item.PSIsContainer) {
        if ($item.Name -notmatch '^validation-\d+\.\d+\.\d+$') { throw "Review unexpected folder $resolved" }
        if (Get-ChildItem -LiteralPath $resolved -Recurse -Force -Attributes ReparsePoint) { throw "Linked entry in $resolved" }
    } elseif ($item.Name -notmatch '^(?:(?:Marginalia|EPUB Reader) Setup \d+\.\d+\.\d+\.exe(?:\.blockmap)?|Marginalia-Setup-x64\.exe|builder-(?:debug|effective-config)\.ya?ml|latest\.yml|installer-sample\.epub|installer-validation-first-run\.sqlite|github\.cjs)$') {
        throw "Review unexpected file $resolved"
    }
}
foreach ($item in $targets) {
    Remove-Item -LiteralPath $item.FullName -Recurse -Force
}
Get-ChildItem -LiteralPath $root -Force -Name
