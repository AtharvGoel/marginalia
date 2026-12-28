# Windows x64 comparison

The experimental Lab reader keeps the React and EPUB.js frontend. It uses local Rust and SQLite services and the shared Windows WebView2 runtime. The baseline is the optimised unpacked Electron build in the original checkout. The measurements used a generated two-chapter book. Each app used its own disposable profile. No personal reading data is in the report.

## Footprint

| Windows x64 | Electron | Lab |
| --- | ---: | ---: |
| Installer | 103.38 MiB | 7.15 MiB |
| Unpacked app payload | 324.08 MiB | 12.96 MiB |

These are local build outputs, excluding the separate WebView2 installation, web profiles, books, database, caches and installer-created shortcuts or uninstaller. The Lab installer assumes WebView2 is available. Figures use the final wrapped-cover build.

## Results

| Measurement | Electron first pair | Lab first pair | Electron reverse pair | Lab reverse pair |
| --- | ---: | ---: | ---: | ---: |
| Startup to book tile (s) | 3.09 | 7.16 | 2.58 | 2.26 |
| Open to visible heading (s) | 2.02 | 1.70 | 2.07 | 1.83 |
| Reading working set (MiB) | 431.7 | 427.0 | 422.6 | 428.2 |
| Reading CPU (% of one logical core) | 0.50 | 0.87 | 0.58 | 1.25 |
| Page turn CPU (% of one logical core) | 18.92 | 21.17 | 19.66 | 24.90 |
| Working set after turns (MiB) | 423.4 | 451.6 | 421.0 | 446.1 |
| Whole laptop capacity drop during reading (reported units) | 196 | 266 | 184 | 196 |

Lab ran first in pair one. Electron ran first in pair two. The timing runs preceded the wrapped-cover and author metadata update. The book had no cover and imports were outside the measurement window.

**Keep Electron as the stable build.** The space saving is clear. The 25% target for RAM savings was missed. CPU was higher for Lab in both pairs. Lab opened the book a little faster, but startup varied substantially. Time includes attaching different automation drivers. The two short unplugged runs cannot show an app-specific battery difference. Repeat over longer sessions with fixed brightness, an idle desktop control, no compilation and multiple large books before making battery or responsiveness claims.

## Repeating the experiment

Follow the [Lab build instructions](README.md). Use PowerShell from the checkout root and set the Electron executable path to the optimised unpacked build. Run while unplugged to collect capacity readings.

```powershell
node native/restart.cjs
$env:ELECTRON_BASELINE='E:\marginalia\release\win-unpacked\Marginalia.exe'
$env:READING_SECONDS='60'
node native/compare.cjs
node native/compare.cjs --reverse
```

The benchmark seeds the same EPUB, closes and reopens the process, waits for the shelf, opens the book, waits three seconds, then samples an idle interval and 40 alternating page turns. CPU uses the difference in cumulative CPU seconds over elapsed wall time. Working sets sum the active process tree including WebView2 or Chromium children and may double-count shared pages. Processes exiting mid-sample can skew CPU. The battery readings include everything running on the machine. Raw results are saved locally to test-results.

## Coverage

Rust tests cover invalid input, cover formats, deduplication, SQLite restart, annotation identity, managed removal and copying a generated Electron schema 3 library. Desktop checks cover selection, highlight alignment, attached and standalone notes, editing, deletion, in-book search, page navigation, layout changes, fullscreen, bookmarks, preferences and saved positions after restart. The app is experimental. The real file picker, browser handoff, installer and uninstaller still need manual validation before release. No public release or real library conversion was performed.
