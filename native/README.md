# Marginalia for Windows

The Tauri branch uses the existing React and EPUB.js reader with a Rust backend. See [setup instructions](../README.md) and [performance results](PERFORMANCE.md). Earlier Electron notes in docs/ describe the legacy backend.

## Boundaries

The Tauri build prepares a separate frontend in test-results/native. The bridge exposes the desktop reader API, admits EPUBs through a native file chooser and returns binary book responses. Managed paths use checked SHA-256 identifiers. The backend checks archive sizes, relative package paths, required chapters, XML and thumbnail limits. The reader blocks embedded scripts. External searches accept text and construct a Google HTTPS URL. The automation build captures this URL in a test profile instead of sending selected text.

The ordinary preview uses %LOCALAPPDATA%\com.atharvgoel.marginalialab\Library. An existing early Lab library takes precedence. The stable build uses %LOCALAPPDATA%\MarginaliaTauri\Library. Neither replaces the Electron source at %APPDATA%\epub-reader. Use Preview for testing and keep important reading data in the original library until cutover. Preview-only edits do not transfer to the stable build automatically.

Only Electron SQLite versions 1–3 are accepted. Copying is read-only at the source, with a disk-space check, book hashes, record checks and staged publication. Close Electron first. A missing book, corrupt database or insufficient disk space stops the copy and allows retry. A per-profile lock blocks simultaneous launches. SQLite snapshots in Library\backups precede schema upgrades. These snapshots exclude EPUB bytes. For a complete backup close the app and copy the entire Library folder. Recover by preserving the existing folder separately and restoring a known-good complete copy with the app closed.

## Testing

- Run `npm run test:native` to generate fixtures and test the Rust library, WebView2 rendering, restart and migration. Then run `node native/picker.cjs` on an interactive Windows desktop for the generated-book file picker test.
- `node native/migration.cjs --local-library` is an explicit local-only test. It creates a temporary SQLite snapshot and disposable book copies. It is excluded from CI. It does not change the primary library.
- `npm run dist` rebuilds without the automation feature. `npm run test:setup` tests the installer in a separate validation directory and registry key. Add `-OnlineFonts` to the PowerShell validation command to exercise optional downloads.
- `npm test`, `npm run electron:test:desktop`, `npm run electron:dev` and `npm run electron:start` retain the original Node and Electron workflows. Use the original checkout for shipping the legacy app.
- The 1,000-record test exercises shelf listing and metadata lookup, not the memory cost of rendering 1,000 image covers.

## Release

The native version lives in native/tauri.conf.json and native/Cargo.toml. Keep them and native/Cargo.lock aligned. The package.json version tracks the legacy Electron shell. Manual workflow runs produce preview artifacts only. Stable builds require a matching vMAJOR.MINOR.PATCH tag on a tested commit already reachable from main. Only after approval and merge should a maintainer create that tag. The workflow runs native tests, builds a non-automation installer, verifies installation under a disposable identity and uploads Marginalia-Setup-x64.exe. The README link remains stable. Signing and Store submission remain future work.
