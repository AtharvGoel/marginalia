# EPUB.js in WebView2

This branch is a compatibility experiment. The original React reader, EPUB.js adapter and styles are built unchanged. The test supplies a generated two-chapter book through a small stand-in for the Electron bridge. It uses browser storage in a temporary profile. It cannot open personal books, migrate the library or test SQLite. Do not package it as the production reader.

## Windows x64

Use Node 22.12 or newer, WebView2, Rust stable x64 MSVC and Visual Studio C++ Build Tools with the Windows SDK. Run from the repository root in PowerShell.

```powershell
npm ci --ignore-scripts
npm run build
node probe/prepare.cjs
cargo build --locked --manifest-path probe/Cargo.toml
node probe/check.cjs --tauri
```

Each run opens a new profile, attaches Playwright via a temporary local debugging port and closes the test process afterwards. The automated test takes a screenshot in test-results/reflow.png. The Tauri host embeds the prepared files, so repeat the build steps after frontend changes. The GitHub workflow runs these checks on Windows without creating a release.

## WebView2 comparison without Rust

After the same frontend preparation, run these commands once in PowerShell to fetch the managed Microsoft WebView2 controls for the comparison window. The installed browser runtime still does the rendering.

```powershell
$v='1.0.2903.40'
Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/$v/microsoft.web.webview2.$v.nupkg" -OutFile test-results/wv.zip
Expand-Archive test-results/wv.zip test-results/wv
node probe/check.cjs
```

Local WebView2 159.0.4402.78 passed chapter rendering, image loading, page turns, page-two restoration, mouse selection, a yellow highlight with a note, font and scroll reflow, second-chapter restoration and returning to the passage after reload. This covers a generated reflowable EPUB and page reloads. It does not establish pixel parity across devices or persistence through a real library migration.

## Visual check

The probe captures the highlighted passage before leaving the first chapter and after reloading the second chapter and returning via Notes. It checks the marker position against the paragraph, then compares the two cropped images for size, visible yellow coverage and text differences. It allows two pixels of rounding and small antialiasing differences. Inspect before.png, after.png and reflow.png in test-results or the workflow artifacts. Each run establishes its own reference, so this detects changes during restoration, not general UI changes across releases.
