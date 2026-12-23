# Windows performance checks

Build locally with `npm run dist -- --publish never`, then run `npm run perf` in PowerShell.
The benchmark opens the unpacked app with an isolated temporary profile and generated two-chapter EPUB. Leave the window alone until it closes. Close other copies of the same executable to avoid counting their GPU activity.

For a longer session, set `$env:READING_SECONDS='1800'` and `$env:TURN_BATCHES='10'` before starting a run in a fresh PowerShell window. Each batch alternates 40 next/previous clicks. Compare retained JavaScript heap after forced garbage collection across batches. This checks one rendering path and cannot rule out native or long-session leaks.

For battery comparisons, keep display brightness, power mode and background apps consistent, unplug the laptop and prevent it from sleeping during the test. Repeat with both builds and compare a matching idle desktop session. Windows capacity differences cover the whole computer, including the test tools. Divide the capacity drop in mWh by elapsed hours and 1000 for average watts on hardware reporting absolute capacity. Ignore plugged-in, missing, relative or invalid readings. GPU values are sampled percentages for the busiest matching engine and can miss short spikes.

## Initial measurements

One run per build on Windows 11 x64 with a fresh profile. Baseline was the published 0.4.1 build. The candidate was rebuilt locally with the same version. Startup includes test automation. Cache state and machine load were uncontrolled. CPU is cumulative process CPU time divided by wall time, where 100% represents one logical core. Working sets are summed across processes and may count shared memory twice.

| Measurement | Baseline | Candidate |
| --- | ---: | ---: |
| Installer, MiB | 116.65 | 103.38 |
| Unpacked, MiB | 385.78 | 324.08 |
| Startup to shelf, ms | 5128 | 2158 |
| Open to visible heading, ms | 900 | 890 |
| Shelf CPU, 10 s | 4.80% | 0.96% |
| Reading CPU, 60 s | 0.60% | 0.56% |
| Reading working set, MiB | 448.0 | 427.7 |
| First 40 turns CPU | 20.27% | 20.00% |
| Minimized CPU, 10 s | 0.11% | 0.10% |
| Reading GPU samples | 0% | 0% |
| First batch highest GPU sample | 0.33% | 0.31% |

After 40, 80, 120 and 160 turns, candidate retained renderer heap was 6.18, 6.31, 6.37 and 6.41 MB, up from 5.69 MB. Working sets stayed within 427–431 MiB at batch ends. Repeat longer to investigate sustained growth.

During static reading, first to last battery capacity samples were 28863 to 28724 and 27130 to 27050 respectively. The driver supplied no usable discharge rate. Short, unevenly spaced samples and other laptop activity prevent any conclusion about battery savings. Repeat timing results before attributing changes to the app.

The Windows build retains US/UK English and Hindi Chromium interface packs. Other interface locales may fall back to English. EPUB text and Unicode support are independent. React ships in the frontend bundle. The desktop process still needs EPUB.js for annotation validation.
