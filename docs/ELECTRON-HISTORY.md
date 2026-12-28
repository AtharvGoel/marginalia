# Electron edition through 0.4.1

These release notes and data paths apply only to the earlier Electron edition.

## Reading features

- Multiple-book import with duplicate detection.
- Library search and recent-reading order.
- Chapter navigation, previous/next buttons, and arrow keys.
- Light, sepia, and dark themes; adjustable text size.
- Saved reading positions, bookmarks, and full-text search (first 100 results).
- Offline operation with disabled book scripts and blocked remote requests.

New imports use the EPUB's embedded title and author immediately, regardless of the filename. Embedded artwork appears on the bookshelf, with the title kept below it. Surname-first author entries such as "Austen, Jane" display as "Jane Austen"; original metadata is retained. Older entries refresh as their bookshelf cards load. Missing, damaged, unsupported, or vector-only artwork uses the text-cover fallback. Complex fixed-layout books, DRM-protected EPUBs, PDFs, and audio/video are outside current support.

## Import compatibility in 0.4.1

Books containing the Unicode replacement character (�) in otherwise valid XML metadata can be imported. The reader preserves the source bytes and existing characters; it does not reconstruct missing text. Malformed XML, entity declarations, unsafe paths, oversized archives, and missing reading chapters are still rejected.

## What's new in 0.4

- Passage selection actions for coloured highlights, attached notes, and default-browser web searches.
- Saved-passages list with navigation, editing, recolouring, and independent note/highlight removal.
- SQLite schema 3 with pre-upgrade snapshots and transactional migration.
- Stable passage anchors through content cleaning, reflow, and restart.

## What's new in 0.3

- Compact, collapsible and resizable chapter navigation with a current-chapter marker.
- Adjustable font, line spacing, margins, and maximum reading width.
- Continuous scrolling across chapters alongside page turning.
- Fullscreen controls and keyboard shortcuts.
- Persistent comfort settings with a backup-backed schema upgrade.
- Reflow and chapter jumps aligned to the saved EPUB passage.

## Bookshelf improvements in 0.2.1

- Embedded EPUB cover artwork, including EPUB 3 cover-image, EPUB 2 cover metadata, and cover-page references to raster images.
- Cached local thumbnails, with graceful fallback and no external artwork downloads.
- Immediate metadata titles at import and refreshed metadata for existing books.
- Given-name-first author display and matching author search.
- Long bookshelf titles wrap beneath covers.
- The cramped Chapters panel was subsequently addressed in 0.3.

## Foundation in 0.2

- Separate modules for library, reading, navigation, settings, and EPUB integration.
- SQLite storage for book metadata, positions, bookmarks, and preferences.
- Automatic 0.1 data migration with backups and rollback.
- Migration and reading checks covering images, footnotes, resizing, persistence, and damaged imports.
- Explicit uninstaller settings that preserve reading data.

## Data and backups

The library remains in `%APPDATA%\epub-reader`, including after the Marginalia rename:
- `books/`: app-managed EPUB copies.
- `covers/`: disposable cached thumbnails and embedded presentation metadata.
- `library.sqlite`: SQLite metadata, reading preferences, highlights, and notes.
- `backups/`: automatic legacy JSON backups and pre-upgrade SQLite snapshots.
- `library.json`: retained 0.1 source, if one existed.

Close the app before manually backing up the complete data directory. Do not delete SQLite WAL/SHM files while it is running.

The migration keeps original JSON and imported EPUB copies. If migration fails, the app stops with an error rather than replacing saved data. Avoid downgrading an upgraded library. Version 0.1 uses an old JSON snapshot; 0.2.x and 0.3.x refuse the newer schema used by 0.4. Keep migration backups for recovery.

Imports are limited to 100 MB compressed and 300 MB expanded. No accounts, analytics, or cloud services are used.
