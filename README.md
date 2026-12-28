# Marginalia

[![Download for Windows](https://img.shields.io/badge/Download_for_Windows-x64-37553e?style=for-the-badge)](https://github.com/AtharvGoel/marginalia/releases/latest/download/Marginalia-Setup-x64.exe) · [All releases](https://github.com/AtharvGoel/marginalia/releases)

An offline Windows desktop reader for DRM-free, reflowable EPUB books.

**Review future features and priorities in [ROADMAP.md](ROADMAP.md).** This includes the personal bookshelf redesign, linked folders with automatic importing, annotations, and free ebook catalogue browsing.

## Test the Windows preview

The download button above points to the latest public release. This branch builds a separate, unsigned **Marginalia Preview** for Windows x64. The preview installer and executable are local build outputs. Users do not need Rust or Node.js.

- Run `release/win-unpacked/Marginalia.exe` directly, or install `release/Marginalia-Setup-x64.exe` for a Start menu entry and optional desktop shortcut.
- Installation checks for WebView2. A missing runtime requires internet access to install Microsoft's Evergreen runtime. Lora and Literata are optional verified Google Fonts downloads with their licences. Neither is selected by default. They are stored inside the app folder. Choose them under **Aa → Reading font** after installation.
- Close the earlier reader before importing. **Import existing library** makes a one-way copy of books, positions, bookmarks, highlights, notes and preferences supported by the original SQLite schema. **Start fresh** creates an independent empty library and dismisses the import offer permanently for that profile. **Decide later** closes the app and leaves the choice for next launch.
- Keep the original installation until you have checked the copy. Reading progress and notes added in Preview do not sync back to Electron. To switch back, close Preview and open the original Marginalia.
- Uninstall through **Settings → Apps → Installed apps → Marginalia Preview**. Uninstalling leaves your library intact.

If the migration stops, check free space and repair missing books in the older reader. Close it and retry. The preview checks book hashes and copies into a temporary destination before opening the new library. Reimporting an identical EPUB repairs a damaged copy without losing its saved records.

## Highlights, notes, and web search

Select a passage in a book to open **Passage actions**:

- Choose yellow, green, blue, or pink to highlight it.
- Choose **Add note**, write your thought, and press **Save note**. A note can exist without a coloured highlight; those passages are underlined.
- Choose **Search on Web** to open a Google search for the selected text in your default browser. Only this explicit action sends the passage online.
- Click a saved highlight/underline or use the sidebar’s **Notes** tab to edit it. Highlights and notes can be removed independently. **Go to passage** returns to the original text.
- **Alt+M** focuses the passage actions; Escape closes them.

Annotations are saved locally and restored after restarting, resizing, changing fonts/themes, or switching between pages and continuous scrolling. Passage selections are limited to 20,000 characters, notes to 50,000, and web searches to 2,000. Native selection is within a chapter frame; cross-chapter selection is not provided. An in-app dictionary is still planned.


## Name and artwork

The app is now **Marginalia**, using the owner’s supplied reading-room emblem and stylized name. The bookshelf shows the full branding; the reader uses a compact header so chapters retain their space. Windows executable, installer, shortcuts, and uninstall labels use the new name.


## Reading controls

- Collapse/restore the sidebar with **☰**. Drag its right edge to resize; the focused divider also accepts arrow keys, Home, and End.
- Chapters get most of the sidebar height, and the current chapter is highlighted and kept in view.
- Open **Aa** for the original book font or Georgia, Segoe UI, and Consolas; line spacing; margins; reading width; and pages versus continuous scrolling.
- Text size and light/sepia/dark themes remain available in the toolbar.
- Use the fullscreen button or **F11**. **Escape** exits fullscreen.
- Preferences are saved automatically. Layout changes preserve the current passage.

## Run from source

Use Windows x64 with Node.js 22.12+, Rust stable MSVC, C++ Build Tools, Windows SDK, WebView2, PowerShell 7 and NSIS 3. Run from the checkout root.

```powershell
npm ci
npm run dev
npm run test:native
npm run dist
npm run test:setup
npm start
```

The development command builds and opens a debug window. Restart it to pick up changes. The distribution command produces a preview installer and unpacked executable. The test command uses a separate build with automation enabled. Never distribute that test executable.

Read the [Electron release notes](docs/ELECTRON-HISTORY.md) for previous versions. See [the native guide](native/README.md) for data recovery, release safeguards and validation, and [the comparison](native/PERFORMANCE.md) for performance measurements. The previous Electron implementation and its test commands remain available. The public source stays all rights reserved pending the owner's licensing decision.
