# Marginalia Lab for Windows x64

A separate experimental application. Do not publish it through the Electron release workflow.
It uses the existing React reader, EPUB.js, WebView2 and a Rust backend. It expects the Evergreen WebView2 runtime on the computer. The Lab installer is unsigned, per-user, and has a separate uninstall entry. Uninstalling preserves the library.

## Build and verify

Use Node 22, Rust stable MSVC, Windows SDK and C++ Build Tools from the repository root in PowerShell. The output directory deliberately reuses the WebView2 probe build cache.

```powershell
$env:CARGO_TARGET_DIR="$PWD\probe\target"
npm ci --ignore-scripts
npm run build
node native/prepare.cjs
node native/fixture.cjs
cargo test --locked --release --manifest-path native/Cargo.toml --lib
cargo build --locked --release --manifest-path native/Cargo.toml
node probe/check.cjs --native
makensis native/installer.nsi
```

Run `probe/target/release/marginalia-lab.exe` directly or use `test-results/Marginalia-Lab-Setup.exe`. Repeat frontend preparation and compilation after changes. The app embeds the frontend at compile time.

## Library isolation

Normal launches start with an independent library under the Windows local application data directory in com.atharvgoel.marginalialab/Library. The experimental database uses its own SQLite schema. The only supported transfer is a one-way copy of an Electron schema 3 library. Close Electron first and allow enough space for a second copy of every book. To opt in, **before first normal launch** run:

```powershell
.\probe\target\release\marginalia-lab.exe --copy-electron
```

The source is opened read-only and book hashes are verified. A failed copy leaves the destination unpublished. An existing Lab library prevents copying. There is no reverse sync. New annotations and reading progress stay in Lab. The automatic checks use disposable books and profiles. The test environment variables are only for the local test runner.

See [benchmark results and reproduction steps](PERFORMANCE.md) for the comparison with Electron.

## Scope

The Tauri bridge implements the desktop reader interface. The existing renderer handles layout, search within the book, selection, highlights and note editing. Rust handles file selection, ZIP/XML inspection, thumbnails, hashed managed copies, SQLite, window controls and opening explicitly requested Google searches. The renderer receives book bytes through a binary response. File dialogs and web searches require manual review before a public release. Test complex/large books and external display scaling before considering migration.
