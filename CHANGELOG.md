# Changelog

All notable changes to TernaryGrid. The newest version comes first; TernaryGrid shows the
notes of a new version once after it was updated (Help → What's new).

## 0.7.14 — 2026-12-19

### Security
- Updated the libraries used for spreadsheet imports, JSON processing and SSH connections to address six dependency advisories.
- Automated releases now wait for all CI checks to pass, including the dependency audit, lint checks and benchmarks.

## 0.7.13 — 2026-12-19

### Changed
- **Table properties.** Edit columns, keys, checks, foreign keys, indexes, triggers and options directly in the table tab. Save or press Cmd/Ctrl+S to review SQL before applying changes. Revert discards the schema draft. Views and read-only connections retain their inspection grids.
- **New connection.** The initial list shows one entry per driver. Search by product name to use a compatible service's connection defaults.

### Fixed
- **Timestamp paste.** Paste `now()` or `CURRENT_TIMESTAMP` into a temporal cell or selection. Text columns keep the literal text and other clipboard expressions remain restricted.
- **macOS icon.** Render each Dock icon size from the vector artwork to match TernaryCode's insets at small sizes.

## 0.7.12 — 2026-11-26

### Fixed
- **Object Editor `Properties` page layout.** Fixed an unbounded horizontal layout on the table `Properties` sub-page bar (`Columns`, `Constraints`, `Foreign keys`, `References`, `Indexes`, `Triggers`, `Partitions`, `Virtual model`, and `Edit table`) that vertically centered the pill bar mid-window and collapsed the table beneath it to zero height. The sub-bar now sits cleanly below the header across desktop and narrow split panes while scrolling horizontally when needed.
- **View and Materialized View `Properties` loading.** Opening `Properties` (or requesting cached relation metadata in Query Builder, Transfer, and Data Compare) for a `View` or `MaterializedView` now loads columns, comments, and options via `view_definition` instead of calling `table_definition`, eliminating false "not a table / does not exist" errors across PostgreSQL, SQLite, Oracle, and SQL Server.
- **Properties empty states, scrolling, and table isolation.** Added clean empty-state messages for empty `Constraints`, `Foreign keys`, `References`, `Indexes`, `Triggers`, `Partitions`, `Dependencies`, and `Statistics` pages instead of rendering empty 0-column boxes; wrapped `Virtual model` in a vertical scroll area so tables with many columns never clip `Save virtual model`; and separated `Foreign keys` / `References` table IDs per object so scroll offsets and column widths stay isolated.

## 0.7.11 — 2026-11-26

### Fixed
- **SQLite Migration and Schema Compare integrity.** Fixed two critical SQLite table-rebuild bugs: migrations with `copy_foreign_keys` enabled now fold all foreign keys per table into a single atomic rebuild and defer secondary index creation until afterward so neither secondary indexes nor earlier foreign keys are lost; Schema Compare now uses whole-table rebuilds for SQLite, supports cross-dialect comparisons, and wraps non-rebuild DDL scripts in transactions.
- **SQL Editor multi-statement results, positional parameters, `@set`, `@export`, and read-only `EXPLAIN`.** Fixed an inverted `replace_result` flag that caused multi-statement scripts to overwrite earlier result tabs; assigned unique ordinals across multi-statement `?` positional parameters without leaking them into persisted variables; allowed plain `EXPLAIN` (non-`ANALYZE`) on read-only connections; ensured failed earlier statements do not persist later `@set` variables; cleared stale `@export` directives after non-row statements; preserved active bottom tabs when closing background result tabs; and accumulated multi-statement error diagnostics safely across multi-byte UTF-8 text.
- **Result Grid, Record View, toolbar, and virtual model reliability.** Fixed inline editor races with footer `Cancel`, `Save`, and view switching (cancelling drafts cleanly on Discard and flushing open editors before Save or Grid↔Record switches); allowed committing empty strings `""` over `NULL`/untouched `DEFAULT` text cells; exposed `Define virtual key…` in the `⋯` overflow menu on ultra-narrow panes and clamped narrow notices and auto-refresh intervals; cleared client views when switching Client→Server or clearing `ORDER BY`; preserved virtual columns and foreign-key lookup dictionaries across refreshes and table filters; fixed virtual key creation on aliased columns; kept `set_cells` batch Undo originals intact; skipped generated columns on row duplication; exported active filtered queries; and added Linux/Windows clipboard paste helpers.
- **Transfer, Data Compare, Table Designer, Query Builder, Search, Maintenance, and Backup.** Extended `ImportMode::Replace` non-unique key fallback to SQLite, PostgreSQL, and CockroachDB; fixed scientific zero (`0e0`) and `Decimal` (`1e3`) → `Int` import conversions; aligned CSV preview and execution `NULL` handling; reported 100% row-failure headless imports as errors; preserved `target_database` in saved migration tasks; fixed case-insensitive key deduplication and `WHERE`-filter cache invalidation in Data Compare; fixed SQLite empty-schema FK picker, PK preservation, `DROP INDEX`/`KEY` false data-loss warnings, and `Cmd/Ctrl+S` save in Table Designer; excluded `*`, `t.*`, literals, and aggregates from Query Builder `GROUP BY`; stopped infinite spinners on failed database sessions in Query Builder and Global Search; resolved database targets in Maintenance; and refreshed metadata automatically after Restore.
- **Vault, encrypted connections, portable schedules, dialogs, settings, and tasks.** `VaultStore` now detects cross-process changes on disk and locks cleanly on master password rotation; moving secrets back to Keychain removes empty `vault.bin` files; `Import connections` now prunes unselected folders, connection types, network profiles, and secrets and refuses partial mutation when the vault is locked; portable `TERNARYGRID_HOME` now propagates to macOS `launchd`, Linux `crontab`, and Windows Task Scheduler XML; keyboard shortcut recording in Settings no longer triggers global shortcuts such as `Cmd/Ctrl+W`; Connection dialog object filters preserve commas while typing; Vault unlock no longer steals focus every frame; `Drop` dialog hides unsupported `CASCADE` clauses (e.g. SQLite/SQL Server) and rolls back manual transactions on mid-batch failure; and Tasks deduplicates incoming log messages.

## 0.7.10 — 2026-11-26

### Changed
- **Redesigned result grid footer toolbar (single-row 3-zone precision bar).** Replaced the crowded 21-button multi-colour footer with a compact 36 px bar organized into three calm, balanced zones:
  - **Left (Refresh, Fetch & Status)**: unified `Refresh ▾` split-button with integrated Auto Refresh menu and active amber interval badge, compact teal `↓ +200` fetch pill (or red `Stop` button during long queries), `Fetch all` and `Total count` icons, single-line tabular row count & elapsed time (`400 rows · 162 ms`), and clickable `Fetch failed` restore chip.
  - **Center (Row Editing & Fixed Commit Anchor)**: `+ Add ▾` split-button (grouping `Add row after`, `Add row before`, `Duplicate`, `Copy from row above`, and `Copy from row below`), quick `Duplicate` / `Delete` (danger red on hover) / `Undo` icons, and a fixed-position DBeaver-style `Cancel` / `Save` cluster that highlights cleanly in warm amber when changes are pending and shows an inline `Saving…` spinner while committing without layout shift. Read-only tables display a clean warm-amber status pill with an inline `Virtual key…` shortcut when applicable.
  - **Right (Views, Export, Panels & Overflow)**: compact segmented view switcher (`Grid | Rec | Text | JSON ▾` with `XML`, `Chart`, and `Spatial view` inside the dropdown), `Export`, a consolidated `Panels ▾` dropdown with active-panel count badge, and a smart `⋯` overflow menu that appears only at narrower widths and contains strictly the controls that moved off the bar.
- **Floating non-error result notices.** Transient messages (such as copy or mark-for-deletion confirmations) now float cleanly in a dismissible pill centered just above the footer so toolbar buttons never shift or compress.
- **Responsive precision across all pane widths.** Exact measured layout tiers (`Full`, `Core`, `Essential`, `Minimal`) ensure zero overlap and zero clipped controls from wide desktop windows down to narrow split panes.

## 0.7.9 — 2026-11-25

### Changed
- **Unified Obsidian Dark and Paper Light themes across the Ternary family.** Updated chrome (`#0d0d0f` / `#ececef`), navigator canvas (`#111114` / `#f5f5f7`), editor/grid surface (`#151517` / `#ffffff`), zebra stripes, text hierarchy, SQL syntax highlighting, and semantic status colours to match TernaryCode, TernaryShell, and TernaryWire while preserving TernaryGrid's Deep Teal signature accent (`#0f8572` dark / `#0f7a68` light) and WCAG AA contrast ratios.
- **Calm monochrome toolbar & menu icons and neutral row selection.** Disabled multi-coloured toolbar/menu icons by default (`set_colored(false)`) and switched selected list rows to a neutral surface tint; database brand logos and navigator object icons continue to display their semantic hues.
- **Bundled Inter SemiBold and JetBrains Mono.** Added `Inter-SemiBold` and `JetBrainsMono-Regular` to the bundled font set, standardized Inter Regular across light and dark themes, and aligned default text scale (`13.0` body/editor, `12.0` small/UI mono).

## 0.7.8 — 2026-11-25

### Security
- **Grid paste and SQL expression hardening.** Clipboard pastes into editable grids now always parse as typed literals and never promote pasted text into raw SQL expressions; `is_sql_expression` rejects multi-column assignments, SQL clauses, `TABLE`/`WITH` subqueries, dialect quote prefixes, and comments, and unvalidated expressions always require SQL preview confirmation before saving.
- **Comprehensive read-only enforcement across all engines and workflows.** Hardened read-only mode across Redis (strict subcommand allowlists, `TOUCH` blocked), Elasticsearch/OpenSearch (percent-decoded paths and query keys, blocked write endpoints, full OpenSearch PPL read support), SQL Server (`ApplicationIntent=ReadOnly` plus T-SQL write guards on `execute` and `EXPLAIN ANALYZE`), Oracle (`SET TRANSACTION READ ONLY`, `nq'...'` literal scanning, automatic transaction cleanup in auto-commit mode), scheduled SQL/NoSQL tasks, forced read-only AI sessions (skipping `init_sql`), and read-only `init_sql` validation.
- **Network, URL, and driver hardening.** Added HTTP CONNECT proxy target/credential CRLF validation, Oracle TNS descriptor injection validation, Elasticsearch 64 MiB response cap with URL path percent-encoding and JSON escaping, explicit TLS/mTLS & IPv6 handling across MongoDB, Cassandra (`tls_server_name` + mTLS), and ClickHouse, and expanded `redact_url` masking for Oracle `user/pass@`, `pwd=`, `api_key=`, and SQL Server `{...}` braced passwords.
- **Packaging and supply-chain hardening.** Pinned `appimagetool` SHA-256 digests, hardened `install.sh` (fail-closed checksum verification + argv-safe AppleScript) and `release.sh`/`ci-publish.sh` (`SHA256SUMS.txt` publication), pinned CI workflow actions to commit SHAs with minimal permissions, updated 3 yanked crates, and migrated PostgreSQL TLS from unmaintained `rustls-pemfile` to `rustls-pki-types::pem`.

### Fixed
- **Windows secrets and Task Scheduler reliability.** Windows now stores credentials per-key in Windows Credential Manager (avoiding the 2,560-byte `CredWriteW` bundle limit) with automatic one-time migration of existing bundled secrets; `VaultStore` uses an exclusive advisory lock file (`vault.bin.lock`) to prevent lost updates across concurrent windows/tasks; Windows OS-scheduled tasks now register via locale-independent Task Scheduler 1.2 XML (`schtasks /XML`) supporting `Schedule::Once` on all locales.
- **Connections, sorting, compare, transfer, and editor fixes.** SQLite and secret-free connections no longer trigger OS Keychain lookups; fixed `RowStore` atomic counter underflow and `u32` page-size checks; enforced strict total ordering across all `Value` types and natural grid sorting; deduplicated key columns in Data Compare `INSERT`s; honored `inline_value` in `BatchWriter` replace-mode `DELETE`; added MSSQL `SHOWPLAN_XML` recovery guard on cancellation; added prompt socket cancellation for AI SSE streams; fixed `ansi::needs_quoting` for `IdentCase::Upper`; fixed Liquibase XML comment escaping for `---` and trailing `-`; added dialect-aware quoting/limits for disconnected multi-select `SELECT` generation; switched `init_sql` splitting to comment-aware parsing; enabled single-step Find & Replace for zero-length regexes (`^`, `$`); added process-group termination + reaping on external SQL formatter timeouts, runtime log rotation (`ternarygrid.log` → `ternarygrid.1.log`), cancellation cleanup for stale macOS self-updates, and quoting of non-finite floats (`NaN`, `inf`) in `morph_to_delimited`.

## 0.7.7 — 2026-11-24

### Added
- **Pure-logo process status icons in the tab bar.** Every tab's left icon slot now morphs cleanly into a crisp semantic vector icon reflecting its live or completed process state without shifting tab widths or adding text clutter:
  - **Running**: animated teal arc spinner (with a 250 ms anti-flicker grace period for fast queries).
  - **Progress**: determinate circular teal progress ring during "Fetch all" (when total row count is known) and multi-table Data Search.
  - **Done (`✓`)**: green check-circle when a process finishes in an inactive background tab, clearing automatically back to the tab's normal icon as soon as you visit it (foreground runs never flash unread `✓`).
  - **Error (`✕`)**: red error-circle when a query, fetch, save, migration, or metadata load fails.
  - **Warning (`⚠`)**: amber warning triangle for server warnings, truncated scripts/AI responses, or partial search errors.
  - **Attention (`!`)**: amber exclamation-circle when a tab is waiting on user input (query parameters, dangerous SQL confirmation, save preview, AI SQL approval, migration/sync confirmation).
  - **Cancelled (`⊘`)**: muted slash-circle when an operation is cancelled by the user.
- **Background tab polling.** Inactive tabs with already-started operations (SQL execution, EXPLAIN, commit/rollback, formatting, table data reading/fetching/saving/grouping/sorting, table designer, schema/data compare, metadata/data search, AI assistant, catalog editor, routine debugger, ER diagram snapshot loading, session terminate/cancel) now continue polling while hidden so background jobs finish promptly and update their tab status icon without needing to switch back first.
- **Detailed status tooltips and amber dirty dot.** Hovering any tab shows its live status, progress percentage, elapsed time, completion summary, or concise error/confirmation reason; the unsaved-changes dot (`●`) is now styled in amber to stay visually distinct from green Done and red Error icons.

## 0.7.6 — 2026-11-24

### Added
- **Type-aware schema defaults and interactive boolean checkboxes on new rows.** `ResultPanel` now enriches result columns with real table metadata (`default`, `nullable`, `auto_increment`, `generated`) from `TableDef`, displaying actual SQL default expressions (such as `nextval(...)`, `0`, `now()`) or `NULL` for nullable columns on newly inserted rows instead of generic `[DEFAULT]`, while preserving safe `INSERT` semantics.
- **Interactive checkboxes everywhere for boolean columns.** Boolean columns now render interactive checkboxes by default in **Record view**, **Grid view**, and the **Value panel** — including untouched `DEFAULT` cells (pre-checked for `DEFAULT true`, unchecked for `DEFAULT false`, indeterminate for nullable/NULL) and `NULL` cells — toggling in a single click on the checkbox (and respecting `DEFAULT true` → `false` on the first click).
- **Multi-column Measures and sortable columns (ASC / DESC) in the Grouping panel.** Replaced the single-measure dropdown with removable multi-measure chips + `Add measure…` selector (and `Clear measures`), added clickable **ASC / DESC** sorting with direction arrows on every column header (`Group by` keys, `Count`, and each measure's `Sum` / `Avg`, with NULLs sorted last), and added minimum column widths with horizontal scrolling so headers and values never clip or overlap.
- **Database Navigator multi-select ("block selection") and bulk actions.** Select multiple rows/objects via click-and-drag block selection, `Shift+Click`, `⌘/Ctrl+Click`, `Shift+↑/↓`, `⌘/Ctrl+A` (select siblings), and `Esc` (collapse to primary). Right-clicking preserves the selection and opens bulk context actions (`View data`, `ER diagram`, `Generate SELECT script`, `Export data…`, `Migrate…`, `Maintenance…`, `Copy names`, `Copy bare names`, `Hide in navigator`, `Refresh`, `Truncate…`, `Drop…`, plus bulk connection/database actions), and the **Properties** panel displays a multi-selection summary with combined size and estimated row count.

### Fixed
- **Generated table columns are now automatically marked read-only in editable results** instead of failing on `Save`.
- **References panel no longer spins forever when loading related rows fails**; it now displays the error message with a `Retry` button.
- **`ORDER BY` parsing now handles `NULLS FIRST` / `NULLS LAST`, extra whitespace, and backtick-quoted identifiers**, keeping grid header sort arrows in sync with server-side sort clauses.
- **Object Editor sub-page tab strip now scrolls horizontally at narrow widths** with `Edit table` pinned right instead of clipping.
- **Calc panel "Copied" indicator now uses theme-aware `pal.ok`** for legibility in both light and dark modes.

## 0.7.5 — 2026-11-24

### Changed
- **Single-row native pro toolbar for result sets (icon + micro-label).** Every action on the result footer now pairs a semantic coloured icon on top with a concise text label directly underneath (`Refresh`, `Auto`, `All`, `Count` | `Add`, `Before`, `Dup`, `Above`, `Below`, `Del`, `Undo` | `Grid`, `Text`, `Rec`, `JSON`, `XML`, `Chart`, `Map` | `Export` | `Value`, `Meta`, `Group`, `Calc`, `Refs`, `Panel`), with stacked two-line status (`rows · elapsed` over `Fetch next …`) on the left and clean responsive degradation into `More` in narrow panes.
- **Clearer Duplicate icon.** Replaced the ambiguous row-plus-bottom glyph with the overlapping-sheets copy glyph (`Dup`) across the result footer, overflow menu, and grid context menu.
- **Semantic coloured icons across all toolbars and menus.** Added a WCAG AA calibrated light/dark semantic icon palette (`ternarygrid-ui`) and enabled coloured icons app-wide: Database navigator (`+` green, Refresh blue, **Disconnect red** / Connect green, New folder amber), Top bar, Projects panel, SQL editor toolbar, Object editor, Welcome screen, and context/popup menus.

### Fixed — connections & reliability
- **SQL Server: `PRINT` and `RAISERROR` (severity ≤ 10) messages could be silently dropped for the rest of the session** when no global `tracing` subscriber was installed and another connection read login `INFO` tokens before the first statement captured one (`infomsg` now keeps a companion ambient dispatcher so `tracing-core` never falls back to its single-dispatcher fast path and caches `Interest::never()`).
- **Failed SQL statements and rolled-back savepoints no longer permanently inflate pending transaction write counts** (`tx.writes` only increments on successful writes and restores cleanly after `ROLLBACK TO SAVEPOINT`).
- **Disconnect and app exit now track and await in-flight auto-revive and background close jobs** instead of abandoning them, preventing leaked sessions/tunnels or truncated `shell_after_disconnect` hooks.
- **Tunnel reconnection (`ReviveJob::Connection`) now marks replaced main, per-database, and tab sessions closed** so open tabs and result panels rehome cleanly instead of hanging on dead handles.
- **Per-database `ensure_session` now checks connection closure after connecting/initializing**, preventing leaked sessions and keep-alive loops when disconnecting mid-open.
- **`SessionHandle::ping` is now cancelable on `abandon`/`close`**, preventing hung half-open keep-alive pings from stalling disconnect.
- **Prompted credentials are cleared from memory when a connection attempt fails.**

### Fixed — result grid, views & visualizations
- **Row mutations (`Add row before`, `Copy from row above`, `Copy from row below`) now execute immediately in Record view and all other views** instead of queueing until switching back to Grid view.
- **Keyboard navigation (`←`/`→`/`PageUp`/`PageDown`) in Record view now updates active cell selection**, keeping the active outline visible and ensuring `⌘C`/`Ctrl+C` copies the newly shown row's field.
- **Chart and Spatial views now read visible rows through `ResultModel`** (respecting filters, sorting, pending edits/inserts, and saved deletions), track data generation so streaming/fetched rows refresh maps automatically, use unique panel IDs across split tabs, and show dismissible status messages.
- **Auto-refresh now pauses while editing or using dropdowns in Record view and Grid view**, and no longer duplicates its interval chip alongside the footer `Auto` button at full width.
- **Pending changes pill (`Discard` / `Save`) is disabled while a save is running**, respects platform shortcut text (`Ctrl+S` on Windows/Linux), and overflow menu `Copy from row above/below` disables properly when nothing is selected.
- **Hiding columns clamps selection to visible columns**, and clicking the vertical scrollbar track no longer double-pages on slight mouse drag.

### Fixed — shell, editor & security
- **Top bar breadcrumbs clip cleanly before the right-side icons** so long connection/schema names never overlap toolbar buttons at narrow widths.
- **Maximizing SQL editor results updates `focus_context`** so `⌘S`/`⌘F` target the visible result grid instead of the hidden editor.
- **Closing a background dirty SQL editor or Table designer tab now focuses it** so its unsaved-changes confirmation prompt is shown immediately instead of staying hidden.
- **Tool pop-ups now route keyboard shortcuts to the focused pop-up, close on `Escape`, and keep focus when clicking `ComboBox`/menu dropdowns.**
- **Clicking the top bar search box resets and focuses the Command Palette**, and `File › New SQL editor` / Command Palette inherit the active connection and schema just like the shortcut.
- **Background operations pop-up tracks window resize and stays inside the viewport**; dialogs and the Command Palette clamp to narrow windows; navigator keyboard navigation is blocked while modal dialogs are open; split tab bar `+` opens in the clicked leaf and its bottom hairline handles scrolled active tabs; SQL editor results tab strip scrolls horizontally and highlights the active schema accurately; Settings › Connection types preview matches the current marker pill UI.
- **Updated dependencies (`cookie` 0.18.3, `url` 2.5.9, `parquet` 60.2.0, `rustix` 1.1.6)** to resolve all `cargo audit` advisories.

## 0.7.3 — 2026-11-24

### Changed
- **Left icon rail removed; Database navigator sits flush against the left edge.** The sidebar switches (Database navigator, Projects and scripts) moved to the left of the top bar, and Query history, Tasks, Background operations and Settings are grouped on the right of the top bar (with the Operations pop-up anchored directly beneath its button).
- **Tab and navigator accent stripes removed.** Focused tabs stand out with a crisp outline and surface contrast, and selected navigator rows use a clean soft-accent outline and fill without top or side colour bars.
- **Record view top bar removed.** Single-row and multi-row record views display the transposed card directly beneath the filter bar while keeping full keyboard navigation (`Tab`, `←`/`→`, `↑`/`↓`, `PageUp`/`PageDown`, `⌘C`, `⌘A`).
- **Result footer actions surfaced and grouped by function.** Refresh & Fetch (`Refresh`, `Auto refresh`, `Fetch all rows`, `Calculate total row count`), Row editing (`Add row`, `Add row before`, `Duplicate`, `Copy from row above`, `Copy from row below`, `Delete`, `Undo`), Views & Visuals (`Grid`, `Text`, `Record`, `JSON`, `XML`, `Chart`, `Spatial view`), `Export`, and Side panels (`Value`, `Metadata`, `Grouping`, `Calc`, `References`, panel toggle) now appear directly on the bottom toolbar with vertical group dividers, gracefully collapsing into `⋯` only in narrow panes.

### Fixed
- **Pop-up menus with section captions no longer shift vertically on their first frame** (`kit::menu_caption` now has a consistent height across sizing and layout passes).

## 0.7.2 — 2026-11-16

### Fixed
- **SQL Server: `PRINT`, `RAISERROR` with severity 10 or less and the server's warnings showed nothing.** They appear in the editor's output with the statement, as PostgreSQL's notices do.

## 0.7.1 — 2026-11-16

The rest of the audit: edits and paging that could reach the wrong rows, time zones and binary keys that changed on the way, and connections that fell back to plain text without a word.

### Fixed — data
- **Oracle: a TIMESTAMP WITH TIME ZONE edited in the grid moved by the computer's offset** (`08:00 +07:00` was stored as `01:00 +07:00`). Zoned values go to the server with their offset, and TIMESTAMP WITH LOCAL TIME ZONE values show in the session's zone instead of as UTC.
- **MySQL: Import with "Replace" could overwrite a row of another key.** `ON DUPLICATE KEY UPDATE` follows whichever unique key a row hits; unless the chosen key columns are a unique key of the table, rows are replaced by deleting and inserting them by those columns, in transactions.
- **Redis: keys that are no UTF-8 were read, renamed and deleted as another key** (Drop "removed" nothing, or a different key). Such bytes show as `\xHH` and are sent as themselves; the recreate script keeps binary values (msgpack, protobuf) byte for byte, and control characters such as U+0085 are sent as UTF-8.
- **PostgreSQL: reading on after a save could skip a row and show another twice** (an updated row moves in the table). The rows read so far are read again after the save.
- **The selection stayed on a row position when a sort or filter was applied again to newly fetched rows**, so Delete or Set NULL then hit another record. It follows the record.
- **Rows fetched while a save ran stayed hidden**, and the next page waits for the save.
- **When the table's columns changed between two pages** (an ALTER meanwhile), the rows read before showed under the new headers. The result is read again.
- **Pasting `"Hello"` copied from an editor stored `Hello`.** Quotes are kept unless they wrap a whole field, and NULLs copied from another grid stay NULL.
- **PostgreSQL DDL lost constraint attributes:** `DEFERRABLE INITIALLY DEFERRED`, `NOT VALID`, `MATCH FULL`, `NO INHERIT`, `NULLS NOT DISTINCT` and a key's `INCLUDE` / `WITH` / tablespace are kept in the DDL tab, the table designer and schema compare, which shows them as differences.
- PostgreSQL: arrays and ranges of extension types (`ltree[]`) showed as hex after a save; a `COMMIT` that failed as a syntax error no longer marks the transaction closed; changing the password on a server before PostgreSQL 10 (Greenplum 6) no longer makes the SCRAM text the password.
- MySQL: backslashes in column defaults and comments were doubled on a server with `NO_BACKSLASH_ESCAPES`, also after a `SET sql_mode` in the session.
- Splitting and classifying SQL: Oracle `q'[…]'` strings, a column named `end` (`e.end`), `ALTER TRIGGER` and `ALTER EVENT SESSION` without a body, `/*! … */` at the end of a statement, T-SQL `IF … DROP` and `BEGIN TRY … TRUNCATE`, Oracle `BEGIN DELETE …`; reads that take a sequence value (`NEXTVAL`, `NEXT VALUE FOR`) or write rows elsewhere (`TABLE … INTO`) count as writes.
- Export to SQL for the connection's own database uses the server's dialect (its version), as the navigator does.

### Fixed — security
- **Under the SSL mode Prefer a connection could fall back to an unencrypted one without a word.** MySQL, SQL Server, ClickHouse and Elasticsearch now warn when they connect without TLS; Elasticsearch tries HTTPS first (it always used HTTP), and ClickHouse no longer retries over HTTP when the server cannot be reached at all.
- **The AI assistant's queries on SQL Server and Oracle ran outside a transaction**, so a function that writes or a `BEGIN TRAN` holding locks got through. Each runs in a transaction of its own, rolled back (read-only on Oracle).
- With "send sample data" off, the row values in an error (`Key (email)=(…)`) are no longer sent to the AI.
- Secret connection properties (`api_key`) are kept in the secret store instead of the connection file, also on export and import.
- SQL Server: `USE otherdb` in an editor that shares the navigator's session is refused: it moved the navigator's DROP and the grid's saves to another database.
- SQL Server: "only the custom CA" cannot be enforced (the driver adds the CA to the system's roots), and the connection says so.
- MySQL: `KILL QUERY` checks that its side connection reached the same server (behind a load balancer it could cancel another client's query).
- Oracle: Terminate refuses the current session.

### Fixed — reliability
- **Reconnect ran the old connection's after-disconnect command after the new one's before-connect command**, tearing down the VPN or port forward it had just opened. The old close ends first.
- **SQL Server: after `SET IMPLICIT_TRANSACTIONS ON` (or `ANSI_DEFAULTS ON`) the transaction an UPDATE opened went unseen**, and closing the tab rolled it back without asking.
- **Oracle auto-commit: `LOCK TABLE` and `SELECT … FOR UPDATE` held their locks until some later DML committed.** They are committed (FOR UPDATE once its rows are read).
- A write cancelled just as it finished on the server counts as an uncommitted change.
- A tab session that finished opening during Disconnect no longer lives on, untracked, with the old settings; an SSH or proxy password typed when connecting is kept for reopening the tunnel after a sleep.
- Oracle: a CA certificate file is used (it was ignored), a client certificate without a wallet is refused with a clear message, certificate errors say what is checked (the chain and host name in every TLS mode, the local address through an SSH tunnel), and Cancel on RAC goes to the session's instance.
- PostgreSQL: a certificate that names the host only in its Common Name, or a CA certificate used as the server's own, says why it is refused.
- ClickHouse: an exception written into the result (`Code: 241. DB::Exception …`) is an error instead of a last row; `FORMAT Values` output on one huge line is read in rows of 1 MiB instead of all at once; minimal mode says that NaN and infinite floats show as NULL.
- Admin → Sessions: double-clicking a session opens an editor on that session's database.

## 0.7.0 — 2026-11-16

A full audit of TernaryGrid: edits that could change the wrong rows, writes that slipped past read-only connections and the AI assistant, and work that could be lost are fixed.

### Fixed — data
- **A self-join could edit the wrong row.** In `SELECT e.id, m.name AS manager FROM employees e JOIN employees m …`, changing `manager` renamed the employee instead of the manager. A query that reads a table twice is now read-only (the table's data tab edits it).
- **ClickHouse: deleting one row deleted every row sharing its sorting key** (a whole day for `ORDER BY event_date`). Its key does not identify rows: results, generated SQL and data compare no longer use it as one (define a virtual key to edit).
- **Edits made while a save was running were marked saved without being written** (a row deleted then vanished from the grid but stayed in the database). The rows are locked while saving.
- **Foreign key navigation on Oracle and ClickHouse kept the previous table's columns**, and edits went to that table.
- **PostgreSQL: a table renamed by someone else kept its old name** in the results of a long-open editor, so edits went to the new table of that name.
- **A row whose key the database makes (a UUID default) could not be changed after saving it:** the update matched nothing and still said "Saved". It now asks for a refresh.
- **`WITH d AS (DELETE … RETURNING *) SELECT * FROM d` was undone** when it returned more than one page: closing its result cancelled the statement. Writes that return rows are read to the end.
- **PostgreSQL: Commit of a transaction an earlier error had aborted reported success** while the server rolled everything back. It now says so and keeps the transaction open for a Rollback.
- **SQL Server: Explain Analyze committed the statement it explained** (a DELETE ran). It is rolled back, as on PostgreSQL and MySQL.
- **MongoDB: "Calculate total row count" ran a `db.runCommand(…)` again**, inserting twice.
- **SQLite: a Rollback switched `PRAGMA foreign_keys` back on**, so a manual table rebuild's `DROP TABLE` ran `ON DELETE CASCADE`. Only the table designer's own rebuilds are undone that way now.
- **Import with "Delete them first" emptied the table even when the import then failed.** The rows go with the first batch's transaction, and Run asks first. Mock data alike.
- **The table designer cut text silently** when a PostgreSQL column was made shorter (`varchar(100)` → `varchar(10)`): the server now refuses values that do not fit, and every column type change is flagged in the confirmation.
- **Truncate… on a MySQL partition emptied a table of the partition's name.**
- **Oracle: a line starting with `/ 100` ended the statement**, so `UPDATE … SET amount = amount / 100 WHERE …` ran without its WHERE.
- **Schema compare "Apply to target" on PostgreSQL** runs in one transaction: a failing statement no longer leaves the target half migrated.
- Import: a decimal column made from the file gets room for more fraction digits (later rows were rounded), phone numbers keep their `+`, codes keep leading zeros (or fail visibly), a quoted `NULL` text stays text, and a CSV value ending in part of a multi-character delimiter is quoted.
- A backup is written beside its file and moved into place when done: a failed or cancelled run no longer replaces the last good backup with a cut one.
- Migration refuses a target that is its source table also when only the letter case differs, or when another saved connection points at the same database.
- Data compare warns when its keys are no primary or unique key of the target.

### Fixed — security
- **The AI assistant could be steered past its read-only guard on PostgreSQL** (a `U&"…"`-escaped function name, or SQL built inside a string), for example to end sessions or lift the read-only mode. Each of its queries now runs in a read-only transaction, escaped names are decoded, and functions that run strings or touch replication are refused.
- **SQL Server read-only connections ran `SELECT … INTO`** after a first line that does not write (`SET NOCOUNT ON`), and scheduled SQL tasks ignored the read-only flag.
- **An imported connections file could run a program or SQL at the first connect** (a password command, init SQL): like shell commands, they are removed unless kept on purpose, and SSH tunnels that accepted any host key accept new keys only.
- PostgreSQL `verify-ca` accepted any certificate a public CA issued; it now trusts only the CA given (without one it checks like `verify-full`). Redis and MongoDB `verify-ca` checked nothing; they now verify, and use the CA and client certificate configured.
- An unreadable `known_hosts` file no longer lets an SSH host's key through as new.
- Updates require the published checksum and are only checked over HTTPS.
- A task file's id could add a crontab entry; the diagnostics bundle printed password commands; an imported vault could freeze the app with huge key-derivation settings; the assistant's approval card cut long statements off.
- Read-only OpenSearch connections refused `POST /_plugins/_sql` deletes but not the same by `GET`.

### Fixed — reliability
- **Typing under "Confirm execution" changed what ran** (Enter replaced the selection). The question takes the keyboard, and changed text is asked about again.
- **A slow statement (an ALTER waiting for a lock, a big COMMIT) made the connection check give up every session**, rolling back editors' uncommitted changes.
- **Typing right after ⌘S was not counted as a change**: closing the tab lost it without asking. Untitled scripts are remembered every 30 seconds, not only at quit, and come back marked unsaved.
- Scripts opened from outside the project could not be saved (and the automatic save then showed an error on every frame).
- Editors sharing one session ran in the schema another editor chose; a run right after a session opened could miss the editor's schema; switching the schema while a script ran moved its remaining statements.
- "Open in SQL editor" from Truncate / Maintenance opens on the object's database.
- Find next (⌘G / F3) moves to the next match; a partly failed multi-object drop refreshes the navigator; an object whose database cannot be reached shows why (with Retry) instead of loading for ever; editors' sessions are kept alive like the navigator's; quitting closes every connection at once.
- The SQL editor's T-SQL, MySQL and Oracle parsing: `DESC ANALYZE`, `SET STATEMENT … FOR`, `ALTER TABLE … TRUNCATE PARTITION`, `CREATE INDEX` followed by a `DELETE` and clauses after a blank line (`PARTITION BY`, `OUTPUT`, `FOR UPDATE`) are classified and split correctly.
- Smaller: Oracle tracks the transaction after a failed DDL, `LOCK TABLE` and `WITH … FOR UPDATE`; `real` / `BINARY_FLOAT` show their shortest decimal; migration maps `Decimal64(S)` and Oracle `NUMBER` with odd scales without overflow or rounding; Cassandra refuses booleans and numbers it cannot bind; Redis key scans keep bounded memory; bulk grid changes over their limit say so.

## 0.6.9 — 2026-11-16

After Truncate…, the navigator shows the table's new size at once, and the truncate no longer waits for the table's open data tab.

### Fixed
- **The navigator kept a truncated table's old size** (still 5.9 GB after Truncate…) until the schema was refreshed by hand. Truncate…, the other maintenance operations (Vacuum, Analyze, Optimize …) and a TRUNCATE run in a SQL editor now read the navigator's sizes and row counts again at once. The rows stay on screen meanwhile instead of turning into "Loading…", which matters in a schema of thousands of tables. A partitioned table's size, the sum of its partitions', follows a truncated partition, also one kept in another schema. A TRUNCATE inside a transaction (manual commit) shows once committed: before that, reading the sizes would only wait for its lock. Refresh on a single table now reads its size again too, as do an import, mock data and the synchronisation of a data compare.
- **Truncate… waited, for up to five minutes, while the table's data was open in a tab.** A result read page by page keeps its query running on the server, and on PostgreSQL and MySQL that query holds a lock the TRUNCATE has to wait for: the window showed Stop until the idle result was closed after five minutes. Before a TRUNCATE, DROP or ALTER (from the navigator, the table designer or a SQL editor), the other tabs' query results now let go of their tables; scrolled further, they read on by running the query again. Results of statements that change data (`UPDATE … RETURNING`) are left alone, since closing them would cancel the change.
- **An open data tab of a truncated table still showed the rows that were gone.** It now reads again by itself, unless it holds edits not saved yet: those are never thrown away unasked.

## 0.6.8 — 2026-11-13

After the computer sleeps, a connection's dot tells the truth, and an open table never stays on "Reading data…".

### Fixed
- **A dead connection stayed green after the computer slept.** Nothing checked an idle connection (the keep-alive is off by default), and a connection that died during the sleep often still looks open: what is sent is accepted, and nothing ever comes back. TernaryGrid now notices the sleep and checks every connection. The dot turns amber ("Checking the connection…") for a moment, then green again, or red when the server no longer answers; a red connection then connects again by itself and turns green. The status bar says so too ("Connection lost, reconnecting…"); before, it showed a lost connection in green.
- **A table stuck on "Reading data…" or "fetching…", even after Reconnect.** A statement waiting on a dead connection held its session, so Disconnect and Reconnect waited for it for ever and the tab kept the dead session; only closing the tab helped. Closing a session now waits a few seconds at most. After Reconnect, or once a connection found dead after a sleep is back, open tables read on by themselves: a first page loads again, and a page being read continues where the rows end, none twice and none missing.
- **Cancel and Stop always stop.** Cancel on "Reading data…" stops at once, and Retry reads through a new session. Stop in the grid ends a page the server never sends within 5 seconds. A session that no longer answers after a cancel is replaced, unless it holds changes not committed yet (Reconnect asks about those).
- **SSH tunnels**: an SSH session that stopped answering after a sleep was replaced, but the connections it carried stayed open with nothing behind them. They now end at once, and their sessions open again.
- **PostgreSQL**: a statement sent on a connection that died fails within a minute instead of after the system's retransmissions (minutes); the `tcp_user_timeout` property sets it in milliseconds, as in libpq, and 0 leaves it to the system. A navigator read waiting on a dead connection ends when the connection is given up, and closing a session no longer leaves its connection running in the background.

### Security
- The SQLite built into TernaryGrid is updated for CVE-2026-119375 (RUSTSEC-2026-0459).
- The SSH library is updated to 0.65 (RUSTSEC-2026-0495; the flaw is in its agent server, which TernaryGrid does not use).

## 0.6.7 — 2026-11-08

A click on a column header selects the whole column, and the status bar counts only the changes that wait for a commit.

### Changed
- **A click on a column header selects the whole column**, down to the last row, as in a spreadsheet: Shift-click selects up to that column, ⌘-click adds it, and a drag still moves it. Sorting has its own button, the arrow after the column's name: faint while the pointer is over the header, in colour while the column is sorted. A click on it sorts ascending, descending, then back to the original order; Shift-click adds the column to the sort. The column menu (▾ or right-click) still sorts too.

### Fixed
- **"Manual commit · 2 pending" with nothing to commit**: the status bar counted every statement of the open transaction, SELECTs included (manual commit mode opens a transaction for a read too), while Pending transactions lists only changes, so a click on it found none. It now counts the statements that change data, as Pending transactions does (its column is now Changes, counted the same way); reads alone show "Manual commit".
- In the SQL editor, Commit was highlighted and the Transaction log said "statements are not committed yet" after reads alone. Both now follow the changes.
- A change made early in a long manual transaction was forgotten once 2,000 more statements had run: the transaction log keeps the last 2,000, and with the change gone from it, Pending transactions did not list it and closing the tab or quitting did not warn. Changes are now counted apart from the log.
- The status bar no longer shows changes pending on a session whose connection was lost: the server rolled them back.

## 0.6.6 — 2026-11-06

The AI assistant works on a whole database, and opens on the one you are working in.

### Added
- **The AI assistant chooses a database, not a schema**: on PostgreSQL and SQL Server the second list at the top of its panel holds the server's databases, so a table in another database is one click away instead of a new connection. It reads and changes only the database chosen. Databases with one level (MySQL, MariaDB, SQLite and the others) keep the list they had.
- **Every schema of that database is described with a question**, the tables closest to the question first and within the same limit as before. Up to 40 schemas are read; the others are named, and the assistant can still query them if it may read data.
- **The assistant follows the tab in use**: while its conversation is empty it works in the connection and database of the active tab, also when you change tabs with the panel open. A conversation under way keeps its database, and a database you choose by hand stays until you open the panel again or start a new conversation.

### Changed
- Fix error, Explain query and Optimize query work in the assistant's database, and the question before a change names it: "On postgres_laos / unitel, committed at once."

### Fixed
- A narrow SQL editor no longer paints over the AI assistant: its toolbar made the whole tab wider than the room it had. What does not fit is now cut at the edge.
- In a narrow AI assistant the buttons no longer cover the text about the schema context.
- Closing a PostgreSQL result on a connection the server had just ended could take a minute. It now ends at once.

## 0.6.5 — 2026-11-05

### Fixed
- **New project no longer widens the side panel**: its row was a little wider than the panel, so the panel grew a bit each frame, up to 600 points, and stayed that wide for the navigator too. The form now fits the panel, in line with the rest, and nothing in the side panel or the AI assistant can widen them any more. A panel left wide by this keeps its width: drag its edge back.

## 0.6.4 — 2026-11-05

A crash fixed, and an AI assistant that reads your data when you let it and asks before changing anything.

### Added
- **The AI assistant's permission is in its panel**: one button, for every connection, says whether it can read data and switches it (the same setting as Settings › AI assistant). While it can, it answers from read-only queries, whose rows go to the AI service. It stays off until you turn it on.
- **The assistant asks before it changes anything**: when it needs to insert, update, delete or change the schema, the chat shows the statement with Run statement and Don't run, says on which connection it commits at once and warns of a DELETE or UPDATE without WHERE, a DROP or a TRUNCATE. Nothing runs before you answer, a read-only connection never asks, and the navigator reads the schema again afterwards.

### Fixed
- **Full CPU use and a crash after the computer slept**, with PostgreSQL results left open: when the connection had died, closing the idle result spun at full speed for ever, taking a CPU core each, and that is where the application crashed. It now stops at once.
- Settings › AI assistant: Remove API key no longer runs out of its card. The field gets narrower, and in a narrow window the buttons go under it.

### Changed
- Crash reports name the functions, so that a crash can be traced from the report alone.

## 0.6.3 — 2026-11-05

Tabs that say where they work, a results footer with the actions in reach, and a navigator that keeps its place.

### Added
- **Tabs show where they work**: the table's name, with its schema and database under it (`public@bantuin`), so the same table of two databases can be told apart. Names are never cut; the connection is in the tab's tooltip.
- **Every open tab has its ×**: closing a tab in the background leaves the open tab open and focused.
- **Too many tabs**: the tab bar scrolls and brings the focused tab into view, ⌄ at its end lists all the tabs, and + stays in reach. The bar no longer takes height from the page when tabs stop fitting.
- **Results footer**, under a table's data and the SQL editor: Refresh, the row actions (Add row, Duplicate, Delete, Undo), the views and Export in groups. Narrower footers show them as icons, then move them into ⋯, which only lists what the bar does not show.
- **Navigator toolbar**: Connect / Disconnect, Collapse all and New folder as buttons, as many as fit beside the title; the others are in ⋯.
- **A connection stays at the top of the navigator** while its objects scroll, until the next connection pushes it out. Its row works as usual: selecting it, its menu, folding it.
- **The active cell's row is highlighted** in the grid and in the row numbers, so it can be followed while scrolling sideways.

### Changed
- **Coloured object icons**: tables, views, keys, folders and the other objects have their colours back in the navigator, on tabs, in the command palette and in search results. Toolbars and menus stay monochrome.
- **The rail has two groups with a selection each**: the side panel that is open (Database navigator, Projects) and the tab that is active (Query history, Tasks).
- On a table's Data page, Refresh moved from the header to the footer.
- Tabs show the usual pointer instead of a hand; dragging one still shows the closed hand.

### Fixed
- Add row, Duplicate and Delete in the footer no longer edit during a save or on a read-only connection.
- Add row in the footer starts in the first cell to fill in, and Delete says how many rows it marked, as the keys and the context menu do.
- The pending changes no longer overlap the footer's buttons, and shorten in a narrow footer.
- The footer's status, the navigator's title and the filter bar's ⋯ no longer run into their neighbours in a narrow window.
- macOS: Delete rows shows fn⌫ (⌫ edits the cell), and the menus no longer offer an Insert key.

## 0.6.2 — 2026-11-03

A pass over every screen for clarity and consistency.

### Added
- **Export connections** (Database menu, the navigator's ⋯, a connection's or folder's context menu, the search box): the chosen connections with their folders, connection types and network profiles in a file that Import connections › TernaryGrid file reads back on another machine. Saved passwords are left out, or included encrypted with a password for the file (Argon2id and XChaCha20-Poly1305, as the vault).

### Changed
- **Results look and work the same everywhere**: under a table's data and under the SQL editor, one filter bar (WHERE, the Sort chip, Apply) and one footer (rows and time, Fetch next; Add row, the views, Export, ⋯ with the less used actions, the panels; a narrow footer moves Add row and Export into ⋯). The side panels have a tab each (Value, Metadata, Grouping, Calc, References), so every panel is one click away.
- **Clearer actions**: every confirmation that deletes, drops, terminates or discards is red and names what it does ("Delete connection", "Terminate session", "Drop and recreate 3 tables"); safe actions are no longer red; disabled buttons stay readable; one main button per window; wizards have Next as their main button and Close / Run again after a run; tool windows share one footer.
- **SQL editor**: Run is a split button (Run statement, Run in new tab, Run script, Explain plan); one Stop; Roll back and Commit appear once; the cursor position sits under the editor; rows and timings are shown once, in the results footer; errors show "Line 8, column 7" as a link.
- **Command palette**: results grouped (Objects, Scripts, Commands, Connections), matched letters highlighted, word starts ranked first, shortcuts as key caps. Every command name is in sentence case.
- **Navigator**: a failed connection shows its whole error with Retry and Edit connection; filtering hides empty folders; menus end with the destructive items; clearer icons (history, background operations, format, truncate).
- **Object pages**: Columns and Indexes are sub-pages of Properties; DDL is formatted; empty columns of property tables are hidden; the Metadata panel fits its width; the record view shows each column's type.
- **Grid**: key and id columns have no thousands separators; numbers are formatted the same in Calc, Grouping and dialogs; the cell menu is shorter (less used items under More); filter-by-value offers the operators that fit the column's type.
- **Charts, plans and maps**: charts no longer plot id columns by default; plan diagrams fit on open and list their warnings; maps fit their geometries.
- **Dialogs**: one way to show a field's error; labels line up with their controls; Test connection results in the dialog body; commit paths when disconnecting or quitting with open transactions; deleting a connected connection in one step; downloads can be cancelled.
- **Transfer wizards**: complete summaries before running (mode, target tables, filters, files), outcome colours that reflect failures, one failures table, one "NULL as" setting and one delimiter control.
- **Tool windows** size to their content; session and lock columns have readable names; the query builder labels joins as the SQL writes them; data compare shows "now → after sync".
- **Settings and tasks**: clearing history and deleting a network profile ask first; network profiles save as you edit; the scheduled tasks switch moved to General; the shortcut list records on click and shows key caps; task times are relative ("Tomorrow 02:00").
- Counts read "1 table" / "3 tables" everywhere (no more "(s)").

### Fixed
- The top bar's hairline is one unbroken line above the tabs (inactive tabs covered it, leaving bumps at their corners).

## 0.6.1 — 2026-11-03

### Changed
- Object pages have a one-line header: the pages (Properties, Data, DDL, Columns, Indexes…) with Back / Forward, Refresh and ⋯ at their right, so the data has more room. The object's name is the tab's title; its full path is the tab's tooltip, its size and row estimate on the Statistics page.

### Fixed
- The light theme no longer shows dark notches at the corners of the tab bar and the page under it.
- Editing a field in the record view looks like editing a grid cell: the selection's colour in a square accent border, the text where the value was, instead of a bright rounded frame that stood out of the row.

## 0.6.0 — 2026-11-03

### Changed
- **A new, modern interface**, shared with TernaryWire and TernaryShell: a teal accent, quiet monochrome icons (logos, connection types and warnings keep their colours), clearer type, and a lighter dark theme. Every screen was redesigned: the SQL editor, results, object pages, dialogs, wizards, tools, settings, tasks, history, the ER diagram, the table designer and the AI assistant.
- The toolbar is replaced by a **top bar**: the active connection › schema (click to switch), a search box for every command, object and script (`⇧⌘P`), a PRODUCTION badge for production connections, and the AI, theme and settings buttons; **Update** appears there only when a new version is out. On macOS the top bar is the window's title bar.
- An **icon rail** on the left opens the Database Navigator, Projects, Query history and Tasks; background operations and Settings sit at its bottom. The **status bar** shows the connection, the schema, the transaction mode (with the number of pending statements; a click opens Pending transactions), the rows and the time of the last run, the time zone and the memory used.
- Results have **one filter bar** and **one footer**. On table pages the filter bar is the WHERE field and a **Sort chip** ("Sort ↓ created_at ×": a click edits the ORDER BY, × removes it); the SQL editor keeps its ORDER BY field. The footer shows the rows and timing, Fetch next, Save and Discard only while there are changes, the views, Export and the side panels; the less used actions are in its ⋯ menu.
- Grid cells: NULL is shown as a faint italic `NULL` (was `[NULL]`), binary values as their size (`‹binary · 64 B›`), numbers with thousands separators (key columns without), the column's type faint at the right of its header; rows are taller and scroll bars float over the cells. Settings that still had the old defaults follow the new ones.
- Menus and drop-down lists have the new look: an icon column, shortcuts at the right, check marks for the current choice and destructive actions in red.
- The SQL editor has a **Run** button as its main action, quiet connection and schema pickers, result tabs with their row counts, a compact toolbar when the editor is narrow, and an error card with **Fix error**, which asks the AI assistant.
- Object pages have a header with the object's place and name and underlined pages with counts (Columns 12, Indexes 3).
- Dialogs, wizards and tool windows share one frame: an icon and a title, a stepper for wizards, and a footer for the buttons. The transfer wizards show their Run button on the last page; the app dims behind the tool window you are working in (a click on the app brings it back).
- Settings has a side navigation; **Search settings** lists the sections with matching settings (with their number) and marks them on the page.
- Check boxes, radio buttons, switches and segmented choices look the same everywhere; SSH and proxy settings show their fields only when they are turned on; the AI assistant shows the queries it ran opened on their result.

### Removed
- The old toolbar, Settings → Toolbar and the "Coloured icons" option. Every action is in the top bar, the rail, the context menus, the menus (File, Database, Tools, View, Help) and the search box.

### Fixed
- Read-only connections refuse writes in every driver, and more statements are recognised as writes (MongoDB writes and `$out`/`$merge`, Elasticsearch document endpoints, `RESET ALL`, MySQL `INTO OUTFILE`, several statements on one line).
- Editing data: the server-side filter runs the WHERE shown in the filter box, changes that cannot identify their rows are refused, and a cell value is no longer accepted as an SQL expression when it could cut off the WHERE.
- No silent data loss in transfers and compares: data compare refuses duplicate target keys, Replace never deletes rows it cannot insert again, and a failed migration drops the tables it created.
- Transactions: Oracle EXPLAIN no longer commits, PostgreSQL metadata errors no longer abort your transaction, and the tools (schema compare apply, restore, maintenance, table designer, data sync) respect read-only connections and pending transactions.
- Passwords stay out of error messages and history (`IDENTIFIED BY`, dollar quoting, Redis and MongoDB passwords); two TernaryGrid windows no longer lose vault changes; imported scheduled tasks come disabled.
- Many smaller fixes in the SQLite, SQL Server, ClickHouse, Cassandra, Redis, MongoDB and Elasticsearch drivers, the editor (folds, find and replace, tab size) and the query builder.

## 0.5.2 — 2026-11-02

### Changed
- DBiji is now TernaryGrid, one of the Ternary family with TernaryWire (API client) and TernaryShell (SSH and SFTP client). The app, its files and its downloads carry the new name, and it has a new icon: the 3 × 3 lattice the three apps share, joined up into a table.
- Settings, connections, scripts and saved passwords are kept under the new name (`~/Library/Application Support/dev.ternarygrid.TernaryGrid` on macOS); nothing is read from DBiji's folders or Keychain entries.

## 0.5.1 — 2026-11-02

### Fixed
- macOS: TernaryGrid no longer crashes when it quits on MacBooks with a Touch Bar. The fix in 0.3.5 did not reach the cause: the accessibility layer changed the window's view while the Touch Bar was still watching it. On macOS that layer is now off, so VoiceOver no longer reads TernaryGrid's contents there (Windows and Linux keep screen reader support).

### Changed
- The interface is in English only: the language choice is gone from Settings and the status bar.
- The AI assistant answers in the language you write in.

## 0.5.0 — 2026-10-31

### Added
- **Redis** (also Valkey, Dragonfly and KeyDB), with a driver written in Rust. Redis commands in the editor, one per line, with the reply as a grid: a hash as field and value, a sorted set as member and score, a stream as id and fields, `INFO` and `CLIENT LIST` as tables. The navigator lists each database's keys with their type, found with `SCAN` (never `KEYS`) and capped so that a large database stays fast. Opening a key pages through it (`HSCAN`, `LRANGE`, `ZRANGE`, `XRANGE`, …), the object view shows its type, length, TTL, encoding and memory, and the session manager and server metrics come from `CLIENT LIST` and `INFO`. TLS (`rediss://`) and ACL users are supported.
- **MongoDB** (also MongoDB Atlas with `mongodb+srv`, FerretDB, Amazon DocumentDB and Azure Cosmos DB for MongoDB), with MongoDB's official Rust driver. Shell commands in the editor: `db.users.find({age: {$gt: 30}}).sort({name: 1})`, `aggregate`, `countDocuments`, `distinct`, the insert, update, delete and index methods, `db.runCommand`, `show dbs`, `use`, and `ObjectId()`, `ISODate()`, `NumberLong()` and the other shell types. Results stream in batches; top-level fields become columns and nested documents show as JSON. The navigator lists databases, collections and views with their fields (sampled) and indexes; a collection's data view filters with a query document, and Explain shows the winning plan.
- **Elasticsearch and OpenSearch** (also Amazon OpenSearch Service): SQL in the editor through the SQL API with paged results, and REST requests such as `GET /logs/_search {"query": …}`, whose hits show as rows. The navigator lists indices (with their document count, size and health), aliases and each index's mapped fields. Basic and API key authentication, TLS, and the tasks of the cluster in the session manager.
- Commands that change data are recognised in Redis, MongoDB and Elasticsearch too: they ask for confirmation on a production connection and are refused on a read-only one, like SQL.

### Changed
- For Redis, MongoDB and Elasticsearch, the features that only make sense for SQL are hidden (formatter, ER diagram, table designer, schema compare, query builder, SQL generation), the result grid is read-only (data is changed with commands in the editor), and the Auto-commit button is hidden where the database has no transactions.
- The app is about 50 MB (it was 44 MB) with the three new drivers; it starts and runs as fast as before.

## 0.4.0 — 2026-10-31

### Added
- **Oracle Database** (12c and later, including 23ai and Autonomous Database over TCPS), with Oracle's own driver written in Rust: no Oracle Client or Instant Client to install. Connect by service name or SID (or a full connect descriptor), as SYSDBA and the other roles, with a wallet.
  - SQL and PL/SQL in the editor: `BEGIN … END;` and `DECLARE` blocks stay whole, a `/` line ends a procedure, package, trigger or type, DBMS_OUTPUT lines appear in the output, and creating code with errors lists them with their line and column.
  - The navigator shows schemas, tables (with row estimates and comments), views, materialized views, sequences, functions, procedures and packages, types and synonyms, and each table's columns, keys, indexes, checks, foreign keys and triggers. DDL comes from DBMS_METADATA when allowed.
  - Explain plan (tree and DBMS_XPLAN text), the session manager, data editing, transactions with savepoints, cancelling (with the ALTER SYSTEM privilege), data transfer to and from Oracle, and the foreign data wrapper script (`oracle_fdw`).
- **Apache Cassandra and ScyllaDB** (also Amazon Keyspaces and DataStax Astra): CQL in the editor with paged results, keyspaces with their tables, materialized views, types and functions, each table's partition and clustering keys and indexes, DDL from the server's DESCRIBE, and data editing by primary key. Collections and user types show as JSON.
- Compatible products in the new connection dialog, each with its own defaults: YugabyteDB, TimescaleDB, Supabase, Neon, Amazon Redshift, AlloyDB, Greenplum, QuestDB, CrateDB (PostgreSQL), TiDB, OceanBase, Apache Doris, StarRocks, SingleStore, PlanetScale (MySQL), Azure SQL Database (SQL Server), ScyllaDB and Amazon Keyspaces (Cassandra).
- Connection URLs for the new databases: `oracle://`, `jdbc:oracle:thin:@…`, `cassandra://`, and DBeaver connections of Oracle and Cassandra are imported.

### Fixed
- Typing quickly into a grid cell kept only the first character (typing `15000` saved `1`): everything typed before the editor opened now goes into the cell.
- A table's data could not be edited when the database does not tell which table a result column comes from (it said "No source table").
- Saving grid changes on a database that reports no row counts said "0 rows changed".

### Changed
- The app is about 44 MB (it was 40 MB) with the Oracle and Cassandra drivers; it starts as fast as before.

### Removed
- DuckDB, which was only available in builds made with the `duckdb` feature: its engine is C++, and every TernaryGrid driver is now written in Rust. A saved DuckDB connection is no longer listed; it stays unchanged in the connections file.

## 0.3.50 — 2026-10-31

### Fixed
- In the dark theme, the MySQL logo was hard to see on a test connection's green row of the navigator. The one-colour logos (MySQL, MariaDB, CockroachDB) are drawn lighter or darker where needed so that they stand out from their row (tinted by the connection type, selected or under the mouse) in both themes.

## 0.3.49 — 2026-10-31

### Fixed
- After the computer slept (or the network or the server dropped it), a connection stayed red in the navigator even once its tabs worked again with Retry: only unfolding it or Reconnect brought it back. It now connects again by itself — at once, then less and less often while the server does not answer, and at once when a tab's Retry got through — and turns green. A connection through an SSH tunnel or a proxy gets a new tunnel too. SQL editors sharing its session work again, and navigator folders that failed to load meanwhile load again.

### Changed
- README: new screenshots (SQL editor, a table's data, ER diagram), current measurements, and the AI assistant's agent mode; the update check runs when TernaryGrid starts and every 6 hours, not once a day as it said.
- The app is about 115 KB smaller: the translations and release notes are stored compressed.

## 0.3.48 — 2026-10-30

### Added
- TernaryGrid for Windows and Linux. Every release now has, besides the macOS disk image:
  - Windows 10 / 11 (x64): an installer (`TernaryGrid-<version>-windows-x64-setup.exe`, per user, no administrator rights) and a portable `.zip`;
  - Linux (x86_64 and ARM64): a `.deb` (Ubuntu, Debian, Linux Mint), an `.rpm` (Fedora, RHEL, openSUSE), an Arch Linux package, an AppImage and a `.tar.gz`.
  On Windows passwords are kept in the Credential Manager, on Linux in the desktop's keyring (Secret Service). The update dialog's Download gets the Windows installer; on Linux it opens the release page.
  Windows without OpenGL 2.0 (a virtual machine, Remote Desktop, no graphics driver) draws the window with Direct3D 12 instead.
- When the window cannot open at all, TernaryGrid says why in a dialog instead of quitting silently.

## 0.3.47 — 2026-10-30

### Changed
- The record view edits enum and dictionary fields with the grid's list of values (with its search) instead of a text box, and Enter / F2 / double-click select the field's text as in the grid, so typing replaces it.

### Fixed
- Enter on a cell in the grid did nothing: the editor opened and the same Enter closed it at once (F2 and double-click worked).
- The cell editor's text started at the cell's border instead of where the cell draws it.
- In the record view, a refused value's message was drawn against the left edge, and the field was not outlined in red as in the grid.
- In a narrow record view, the keyboard hint was drawn over "Hide empty"; it is cut short with "…" (the full text is in its tooltip).

## 0.3.46 — 2026-10-30

### Changed
- The record view edits like the grid: typing on a field starts editing it with what is typed, Enter / F2 edit its value, ↑ ↓ go to the field above / below, and after Enter the keyboard goes on in the record.

### Fixed
- Copying several cells (⌘C, in the grid and the record view) wrapped values with quotes, tabs or line breaks in quotes and doubled the quotes inside (`"{""a"":1}"`). Values are copied as they are, as in DBeaver; pasted back into TernaryGrid they are the same cells. Advanced copy keeps its quoting options for spreadsheets.
- In the record view, a value typed over a field and confirmed at once was not saved when the edit was started from the keyboard or the menu.
- In the record view, ↑ / ↓ right after an edit could move the keyboard to the toolbar's ORDER BY field.

## 0.3.45 — 2026-10-28

### Fixed
- Folding a connection whose server was lost (red) connected it again. Folding only folds; unfolding it reconnects.

## 0.3.44 — 2026-10-27

### Added
- A database's menu in the navigator is complete: Edit database…, Rename… (F2), Maintenance, Copy name, Refresh and Drop… (⌘⌫). Edit database shows what the server tells (owner, encoding, collation, character type, tablespace, connection limit, allow connections, template, comment, size), changes what the database type allows (PostgreSQL: name, owner, tablespace, limits, template, comment; CockroachDB: name, owner, comment; MySQL / MariaDB: character set, collation; SQL Server: name, owner, collation; ClickHouse: name) and shows the statements first. PostgreSQL renames a database only while nobody uses it: TernaryGrid closes its own session on it first and can disconnect the others.
- SQL functions in typed cells: `now()`, `CURRENT_TIMESTAMP`, `now() - interval '1 day'`, `gen_random_uuid()` … typed in a timestamp, date, number or uuid column are written into the UPDATE / INSERT as typed (marked SQL in the grid) and evaluated by the database. Text columns keep the text.
- Autocomplete offers PostgreSQL partitions (after their table, "partition of …"), with their table's columns.

### Fixed
- Typing `now()` in a timestamp column of the record view did nothing visible: the value was refused, and the reason was drawn below the fields, out of sight. Refused values say why above the fields.
- After saving, cells set to DEFAULT or an SQL function show the value the database stored instead of NULL (the rows are read back).
- Timestamps typed or pasted as other tools write them are taken: `… UTC`, `… GMT`, `…Z`, `+0700`; a timestamp without time zone ignores an offset in the text (as PostgreSQL does), a date takes a timestamp at midnight, a time ignores an offset.

## 0.3.42 — 2026-10-27

### Added
- Truncate… in a table's (and a partition's) menu, as Tools › Truncate in DBeaver: the SQL to run and the database's options. PostgreSQL: only the table itself (ONLY), restart identity (RESTART IDENTITY), cascade to the tables referencing it (CASCADE), several tables in one statement; CockroachDB: cascade; MySQL / MariaDB: ignore foreign keys (FOREIGN_KEY_CHECKS = 0). It is also in Maintenance.

### Changed
- PostgreSQL partitions in the navigator show their size, as tables do; their bounds (FOR VALUES …) are on hover.

## 0.3.41 — 2026-10-25

### Fixed
- Going to another table by a foreign key and back mixed up the columns: those with the same names as in the other table (`id`, `status`, `created_at` …) came first, in its order. Each table of a data tab keeps its own columns (order, widths, sort), and Back brings its filter and ORDER BY back too. A result whose columns nobody moved shows a new query's columns in their order.
- ⌘Z in the filter and ORDER BY fields took back the whole text typed without a pause: it goes back a word at a time.
- Security advisory RUSTSEC-2026-0387 (`crypto-bigint`, used by the SSH tunnel's key handling): updated to 0.7.8.

## 0.3.39 — 2026-10-24

### Fixed
- A double click on a column's border (and Fit to values) stopped at 480 points, so long texts stayed cut with "…". The column fits its longest shown value, up to the width of the grid.

## 0.3.38 — 2026-10-23

### Changed
- The AI assistant sends with Enter; Shift+Enter starts a new line (⌘Enter still sends).
- The navigator's Connect button is green and its Disconnect button red, as in the connection's menu.

### Fixed
- Widening the AI assistant let the tab next to it run under it: the result grid, its side icons and its toolbar were drawn over the assistant. The assistant is at most 720 points wide and leaves the tabs 640, and a result too wide for its tab is cut at the tab's edge.
- Security advisory RUSTSEC-2026-0385 (`ctutils`, used by the SSH tunnel's key handling): updated to 0.4.5.

## 0.3.37 — 2026-10-23

### Fixed
- Multi-line text in the grid and the record view showed only its first line, so a value starting with a line break (JSON from an API, for example) showed as "…". Cells show the whole value on one line, each line break as ¶ (as in DBeaver); hovering shows it with its lines.
- Floating point values show every digit again (`1932.7799999999997`), the same text as Copy, export and editing.

## 0.3.36 — 2026-10-23

### Fixed
- SQLite: with a table's data open, a statement that writes from another tab (or another program) failed with "database is locked" after 5 seconds: the data tab kept its read open for the next page. Its read now ends a second after the last page; scrolling further runs the query again.
- The ER diagram button opens the diagram with only the connection selected in the navigator (the active tab's schema, else the connection's current one) instead of asking to select a schema.
- Escape closes the dialog windows like Cancel: new / edit connection, the password prompt, Import connections, About, Database drivers, Keyboard shortcuts and Tip of the day (not while typing in an editor behind them).
- The Dependencies and other property tables size their columns to their values instead of cutting names short.
- The DDL view (table DDL, catalog object DDL, FDW scripts) had two Copy buttons on separate rows.

### Changed
- The DDL page is highlighted like the SQL editor, its buttons are on one row, and Format shows it formatted with the SQL editor's formatter settings (for SQLite's DDL kept as typed on one line).
- Floating point values show 15 significant digits in the grid: `1932.78` instead of `1932.7799999999997`, `0.3` instead of `0.30000000000000004`. Copy, export and editing keep the exact value.
- The status bar's result-set memory shows KB below 1 MB instead of "0 MB".

## 0.3.35 — 2026-10-23

### Changed
- The main toolbar's buttons have labels, as the grid's toolbar: Connection, SQL editor, AI, Export, Import, ER diagram, Sessions, History, Transactions, Tasks, Commands, in their groups. A window too narrow for them all shows the last ones as icons (their name and shortcut on hover).
- A table's Diagram page shows the ER diagram in the table's tab, with the tables it references and those referencing it, instead of opening another tab; the page's Refresh reads the schema again.
- The ⋯ menu of a table's tab leaves out what its pages and buttons already do (Open, View data, View DDL, ER diagram, Refresh); the data page has the grid's Refresh only.
- Foreign key values look like the other values instead of links: a small button at their right opens the row they reference (⌘-click on the value still does), in the grid and in the record view.
- Back and forward of foreign key navigation are in the table tab's header, next to ⋯, with the table shown, instead of a row of their own; the filter shows the condition.

## 0.3.34 — 2026-10-22

### Added
- AI agent mode (Settings › AI › "Let the assistant run read-only queries", off by default since results go to the AI service): the assistant runs queries on the connection to answer from the data. Only one SELECT / WITH / SHOW / DESCRIBE / EXPLAIN (without ANALYZE) per call, never functions that end sessions, read server files or sleep; in a session of its own that the server keeps read-only (PostgreSQL, CockroachDB, MySQL, MariaDB, SQLite); at most 100 rows within 30 seconds. Each query shows in the chat, collapsed, with its SQL and result.
- SQL in the assistant's answers has a Run button: it opens a SQL editor and runs it there, with the editor's confirmations (production connections, dangerous statements).
- The AI assistant keeps its conversations: the history button (clock) in the panel lists them, latest first, to continue one, delete one, or clear them all. They are saved on this computer (the data folder's `ai/`), the last 100.
- The record view has the grid's context menu on its values and column names: Set NULL / DEFAULT, Edit cell, add, duplicate and delete rows, copy from the row above / below, Generate UUID, filter, highlight, order, Advanced copy / Copy as, Generate SQL, Export selection … acting on the picked values, and the same keys (⇧Delete, Delete, Insert, ⌘D, Enter, ⌘Z, ⌘V …).

### Changed
- The app is about 400 KB smaller: its bundled fonts are stored compressed.

## 0.3.32 — 2026-10-22

### Changed
- The AI assistant is a panel at the right of the tabs, like an agent panel, instead of a tab: the toolbar button (highlighted while it is open), the menu and the shortcut show and hide it; the conversation stays while it is hidden.

### Fixed
- AI with an OpenAI compatible service: a base URL holding the whole endpoint (`https://api.xiaomimimo.com/v1/chat/completions`, as providers' docs show it) was extended to `…/chat/completions/v1/chat/completions` and refused ("400 Invalid request"). Such URLs are used as they are, and versioned bases like `…/v1beta/openai` work too. Errors 400 and 404 name the URL called and the service's `param`.

## 0.3.31 — 2026-10-22

### Fixed
- The × of a side panel's tab (Grouping, Calc, Value …) did nothing: the tab took the click. It closes the panel again.

## 0.3.30 — 2026-10-22

### Changed
- The main toolbar has the AI assistant next to New connection and New SQL editor, and a group for Export, Import, ER diagram and the session manager (they need a connection selected in the navigator). Toolbars still at an earlier default get it; customised ones are kept.

## 0.3.29 — 2026-10-22

### Changed
- A new app icon: two database cylinders with crossing sprouts on teal.
- The record view has a line under every field, over its name and its values, as the grid's rows.
- A slow fetch shows its spinner, text and Cancel centred over the grid; the result toolbar has a stop icon next to "fetching…" instead of a second "Cancel" beside Save / Cancel. Opening a table or view whose query is slow shows the same centred spinner with Cancel.

### Fixed
- Cancelling the first query of a table's data tab left "Reading data…" forever; it now says the query was cancelled and offers Retry.

## 0.3.28 — 2026-10-22

### Fixed
- MySQL 5.7: connecting failed with "TLS error: HandshakeFailure" in the default SSL mode (Prefer). MySQL 5.7 offers only DHE ciphers, which TernaryGrid's TLS library does not support; Prefer now goes on without TLS, as the mysql client does, and Require explains why it fails.

### Added
- "Statistics of the whole column" in a column's menu: rows, NULLs, distinct values, the smallest and the largest over all rows of the query, computed by the server (the header's tooltip covers the fetched rows).
- Table sizes in the navigator for SQLite (database files up to 256 MB) and DuckDB database files.

### Changed
- The time zone setting also applies to CockroachDB and ClickHouse 23.6+ sessions, and to SQL Server `datetimeoffset` and DuckDB `timestamptz` values.
- CI tests on the oldest supported servers too (PostgreSQL 11, MySQL 5.7, MariaDB 10.6, SQL Server 2017) and uses the Node 24 versions of its actions.

## 0.3.27 — 2026-10-22

### Changed
- The record view has DBeaver's colours: the column names on the header's blue-grey with white text, the current field and the "Row #" header grey-violet, the values in one colour without stripes. Selected column headers of the grid are grey-violet too (dark theme).

## 0.3.26 — 2026-10-22

### Added
- Hovering a column header summarises its loaded values: how many, NULLs, distinct values, the smallest and the largest.
- Hovering a date or time cell shows every digit and, for a `timestamptz`, its time zone (as in DBeaver).
- The navigator shows each table's size at the right, as in DBeaver (`2.4M`, `160K`; PostgreSQL, MySQL, MariaDB, SQL Server, ClickHouse); its rows, "partitioned" or engine are on hover.
- A fetch shows a spinner, and Cancel once it takes longer than a second (over the empty grid and in the result toolbar); a query still running is cancelled on the server.

### Changed
- Dates and times in the grid have milliseconds and the offset in one width, as in DBeaver (`2026-10-22 10:16:43.539 +07:00`); copying, editing and the value panel keep every digit.
- Tabs of a coloured connection type (Production: red) are tinted in its colour.
- Cancel in the result toolbar discards the pending changes at once, without asking.
- CI also tests on PostgreSQL 11 and SQL Server, and retries downloads.

## 0.3.25 — 2026-10-22

### Added
- The status bar shows where the active tab works, as in DBeaver: connection › database › schema › table (the server's version on hovering the connection), and on the right the time zone and the language ("WIB", "en"); a click on either chooses another.
- Time zone (Settings → General, or the status bar): PostgreSQL, MySQL and MariaDB sessions show dates and times in the computer's time zone by default, as DBeaver does (a `timestamptz` shows `+07` in Jakarta instead of the server's `+00`); UTC or the server's own can be chosen. A time zone set in a connection's driver properties wins; connected connections reconnect when it changes.

### Changed
- The dark theme has DBeaver's colours: neutral greys, the grid darker than the panels with alternating rows, a blue-grey header with white row numbers, lighter toolbars, tab bar and status bar, and a dark active tab.
- Database logos are in full colour (the blue PostgreSQL elephant, SQLite, ClickHouse, DuckDB); SQL Server has its logo; MySQL, MariaDB and CockroachDB are in their brand colours.

## 0.3.24 — 2026-10-22

### Changed
- The navigator's buttons (Connect / Disconnect, Refresh, Collapse all, ⋯) sit on the row of the Database / Project switch, as in DBeaver, so the tree starts higher; a narrow panel puts them on a row of their own.

## 0.3.23 — 2026-10-22

### Changed
- The navigator's toolbar no longer repeats New connection and New SQL editor of the main toolbar (as in DBeaver); it keeps Connect / Disconnect, Refresh and Collapse all. New SQL editor in the main toolbar (and ⌘]) opens on the navigator's selected schema or database, as the navigator's button did.

## 0.3.22 — 2026-10-22

### Fixed
- PostgreSQL 11: tables opened read-only ("Read-only" in the result toolbar) and column properties failed, because the column definitions were read with a catalog column of PostgreSQL 12; the Collations folder failed the same way. PostgreSQL 11 is supported again and tested.

### Changed
- Saving a connection that is connected reconnects it when a setting its sessions use changed (host, user, password, SSL, SSH, proxy, read-only, auto-commit, initialization SQL, driver properties) instead of only asking for a reconnect; uncommitted transactions are confirmed first. A new name, colour, connection type or navigator setting applies at once, without a reconnect.
- The start page is no longer a tab: it fills the editor area whenever no tab is open.
- The record view is as compact as the grid (Settings → Results → Row height) and shows each column's type icon, as in DBeaver.

## 0.3.21 — 2026-10-22

### Added
- Record view: several values can be selected and copied together. Click a value, ⇧-click for a block, ⌘-click to add or remove one, click a column name to select it in every row shown, ⌘A for all; ⌘C copies them laid out as shown, and the context menu copies them with the column names.

### Changed
- Result grids show more rows: rows are more compact by default (Settings → Results → Row height: Compact or Normal).
- Columns fit their header and their first values when a result opens, as in DBeaver (timestamps and e-mail addresses are no longer cut, short columns take less room); widths you set yourself are kept.
- Column headers show a small icon of the column's type (number, text, date, JSON …); hovering a header shows its database type.
- Result toolbar: Refresh has a label, Save and Cancel form a group of their own next to it with their labels, and the status shows when the rows were fetched; after a refresh it shows the new run's time.
- The window title names the active tab ("TernaryGrid - orders"), so TernaryGrid windows can be told apart in ⌘-Tab and Mission Control.

## 0.3.20 — 2026-10-22

### Fixed
- A date or time format that does not fit the value (`%H` in the date format, `%z` in the timestamp format) made TernaryGrid crash every time a table was opened; such formats now fall back to the standard ones.
- An open cell editor wrote into another row when the filter was cleared or the data refreshed while typing; it now stays with its row, and auto-refresh waits while a cell is being edited.
- `WITH … (…)` or `INSERT INTO t (a, b)` followed by a blank line was split into two statements, so the wrong statement could run.
- SQL Server: `UPDATE` or `DELETE` without WHERE ran without the confirmation when another statement followed on the next line.
- Closing an editor with an uncommitted transaction asks first ("Roll back and close"); quitting warns about exports, imports and migrations still running, and closes the connections cleanly.
- Refresh and auto-refresh no longer run a statement that changes data again (INSERT / UPDATE … RETURNING, CALL, EXEC) without asking.
- A connected connection cannot be deleted; switching an editor's connection or database is refused while a statement runs, a result has unsaved changes or its transaction is open.
- Copying a value and a NULL and pasting them lost the NULL row; a block pasted onto a selected range starts at its top left; copies with gaps (⌘-click) are refused instead of pasting empty values.
- A header sort clicked while a filter was still being computed dropped the filter; the Record, Text, JSON and XML views now show filtered rows too.
- Grouping merged different integers above 2^53; Calc no longer reports "only the first cells were analysed" for overlapping selections.
- Scheduled tasks also registered with the system scheduler ran twice while TernaryGrid was open.
- Migrations: MySQL TIMESTAMP values into PostgreSQL timestamptz were shifted by the time zone difference; text primary keys into MySQL or SQL Server failed (they get varchar(255) / nvarchar(450)); MySQL BIT and geometry values were written as strings; ids into a PostgreSQL GENERATED ALWAYS identity were refused.
- ClickHouse: imports, migrations and mock data failed at the start ("does not support transactions"); binary String values (`unhex`, digests) are kept as bytes instead of being garbled.
- SQL Server: NULL into varbinary or image columns was refused; rows with a `datetime` key were often "not found" when saved.
- The navigator no longer shows a horizontal scrollbar all the time; Run in the query builder runs the query; restored scripts keep the connection they had.

### Known limits
- SQL Server `money` values above about 900 billion lose their last decimal digits (the client library reads them as floating point).

## 0.3.19 — 2026-10-21

### Fixed
- Shift+click in the Calc table could crash TernaryGrid after the selected cells changed.
- Saving grid edits failed for no reason on SQL Server with SET NOCOUNT ON or a trigger ("the row was not found", "would change 2 rows"), and on MySQL when a value was saved unchanged: the row count check now applies only where the count can be trusted.
- One-column CSV files lost a NULL in their last row (TernaryGrid's own export writes NULL as an empty line).
- A JSON file holding one object with an array of objects (`{"id": 1, "orders": [...]}`) was read as a wrapper of those objects; only keys such as items, data, results or records are taken as a wrapper now.
- MySQL before 8.0.19 and MariaDB: times with a time zone before 1970 or after 2038 were not converted to the session's zone.
- Migrations to DuckDB no longer draw the sequence for hours when ids are huge; above a million draws a message says how to set it.
- `SELECT name, * FROM t` is editable again; only a real self-join (the table twice in FROM / JOIN) is read-only.
- ClickHouse: adding key columns together with other new columns placed after them works.
- A failed fetch shows its bar again after a retry fails the same way; rows no longer appear twice after "Fetch all" and Count; the query builder of another database lists that database's tables.
- A SQL editor leaves "connection lost" by itself once the connection is back; closing it while a save preview waits in another result shows that result; a ROLLBACK typed in the editor reloads results saved inside the transaction.
- Cancelling the quit after "Restart now" no longer installs the update at a later quit.
- Fewer background tasks: one idle-cursor watcher per session instead of one per statement; CockroachDB results are not asked about generated columns.

## 0.3.18 — 2026-10-21

### Fixed
- A table's data turned read-only ("the result columns cannot be traced back to a table") after a refresh, a server-side filter or sort, or a while idle: the query ran again without looking up the columns' tables (since 0.3.13). Reopen a tab that shows it, or update.

## 0.3.17 — 2026-10-21

### Changed
- macOS: File, Database, Tools, View and Help are in the system's menu bar, as in DBeaver, with a Window menu (Minimize, Zoom, Full Screen) and the menu search of Help; the menu row inside the window is gone. New database / New schema are on only when the selected connection can create one, and the check marks follow the properties panel and the theme. Windows and Linux keep the in-window menu.
- Copying from the Calc panel: a copy button at the end of the hovered row ("Copied" confirms it), a click selects a row (Shift / ⌘ more) and ⌘C copies the selected values, a double click copies too, and the right-click menu copies a value, the name and value, or the whole table (tab separated). Values are copied plain: 1234, not "1,234"; the mode without its count.

## 0.3.16 — 2026-10-21

### Changed
- The Calc panel is a plain table (function, value) like DBeaver's, drawn like the result grid, with Mode (the most frequent value and how often it occurs) added; a click on a row copies its value.
- Panel tabs never break into letters: when they do not fit, the other tabs show their icon only (the name on hover). The panels are no longer framed; the "Panels" button of the result toolbar is gone (the strip at the right edge opens and closes them).
- Value panel: Apply, Revert and Set NULL sit right below the text, not at the bottom of the panel.
- Notifications appear centred above the status bar instead of over the side panels' buttons at the right.
- With pending changes the result toolbar shows "Save (n)" in the selection colour and "Discard" (Save was glaring white in the dark theme).
- A new column is wide enough for its whole name ("category_id" was cut to "category…"); widths you set are kept.
- The navigator's toolbar has plain icons for the frequent actions; New folder, the properties panel and Link with editor are in "⋯".
- A failed fetch shows its error in a bar above the result (selectable, Copy, ×) instead of a pop-up that stops the work.
- Server / Client in the filter bar each say what they do on hover.
- A running SQL editor shows, above its results, which statement runs, for how long, and a Cancel button.
- Tabs with the same title tell what separates them: "product · prod" and "product · dev", or schema@database within one connection.

## 0.3.15 — 2026-10-21

### Changed
- The side panels of a result (Value, Metadata, Grouping, Calc, References) have a strip of buttons at the right edge, as in DBeaver: one coloured button per panel opens it, or closes it while it is shown, and the top one shows or hides the panels. A dot marks a panel that is open behind another one.
- Each panel's tab has a × to close it, and » hides the whole panel area (the open panels come back with it). The panels sit in a framed area.
- The Calc panel shows Count, Distinct and NULLs, and Sum, Average and Median, as tiles with large numbers, and the range (min, max, lengths) as a card; every value copies on a click.

## 0.3.14 — 2026-10-21

### Changed
- A smaller app: egui's Ubuntu font, which TernaryGrid does not use, is no longer bundled (about 360 KB). The few symbols the code font lacks are drawn with Inter, like the rest of the UI.

## 0.3.13 — 2026-10-21

### Fixed
- The connection's dot turns red when the connection is lost: also when the server closed it while TernaryGrid was idle (idle timeout, restart), and when a data tab or SQL editor found its own session closed (the connection is checked then). Double-click a red connection to reconnect.
- A data tab or SQL editor result whose session was lost saves and loads through a new session instead of failing with "connection closed" until the tab is opened again; a session of another database is opened again too.
- New rows show the values the database gave them right after **Save**: a generated id (serial, identity, auto increment) and column defaults (they stayed NULL until a refresh). PostgreSQL, SQLite, DuckDB and MariaDB return the row (`RETURNING`); MySQL and SQL Server read it back by its key.
- Security: certificate checks of TLS connections no longer accept distrusted intermediate certificates (rustls-webpki 0.103.16, webpki-roots 1.0.10).
- Uncommitted transactions are no longer lost without asking: Disconnect, Reconnect and Disconnect all ask first (or open the pending transactions), closing a SQL editor whose own session has uncommitted changes asks too, and Drop… refuses while a session of the connection has uncommitted writes (it commits its DDL in manual commit mode).
- A SQL editor whose session was lost tells when uncommitted changes were rolled back, gets its schema and transaction mode back on the new session, and shows "reconnect" instead of retrying for ever when the connection itself was lost. A failed COMMIT when switching back to auto-commit is reported (PostgreSQL also stopped showing the transaction as open).
- Closing a tab with unsaved changes asks first (data tabs, object editors); reloading, filtering, sorting or navigating a result with pending changes asks before discarding them. Saving twice, editing or pasting while a save runs is no longer possible.
- Saving grid changes: an UPDATE / DELETE that matches no row or several rows fails instead of reporting success; in auto-commit a failed save is rolled back whole. A self-join result (`users a JOIN users b`) is read-only instead of editing the wrong row; a result whose table definition cannot be read says so instead of "no unique key".
- Scrolling a result after saving no longer skips rows; a result whose columns changed (ALTER, another statement) is editable again with its new columns; cancelled fetches leave the operations list; a server-side filter or sort of a query ending in a `-- comment` works.
- An open cursor not read for 5 minutes is closed (it held a snapshot and table locks: an ALTER of the table waited).
- Database nodes: New SQL editor, New schema, Backup / Restore and Query builder use that database instead of the default one; Refresh of a database reloads only it; the navigator shows tables created or dropped by a script in any schema; revealing an object picks the one of the right database.
- Connections that failed to connect stay red; two connection dialogs no longer share one window; applying a URL keeps SSH, colour, filters and the other settings; the update installer starts only once TernaryGrid really quits.
- MySQL: dropping a partition runs `ALTER TABLE … DROP PARTITION` (it ran `DROP TABLE` with the partition's name) and its data opens as `t PARTITION (p)`; moving the primary key to a new column while dropping the old one works; imports split very wide VARCHAR tables (row size limit) by turning the longest columns into TEXT.
- SQL Server: an ALTER that would silently lose another table's foreign key (key removed or retyped) is refused before anything runs; queries with `OPTION (…)` / `FOR XML` are no longer wrapped into invalid SQL.
- ClickHouse: extending the sorting key adds its new columns in the same ALTER (ClickHouse requires it), and an unsupported key change fails before the other changes are applied.
- SQLite: in-memory databases shared by the sessions of a connection use the memdb VFS (no more "table is locked" between an editor and a data tab).
- SQL: `MERGE JOIN` hints and unrelated `*read_only*` settings no longer count as writes on read-only connections; turning a read-only setting on is no write; MySQL routines and triggers whose body is a single `IF … END IF` split correctly.
- Imports: JSON with metadata before the array (`{"total": 2, "items": [...]}`), blank lines at the end of one-column CSV files, and a failing SQL Server identity insert that left the session in manual commit.
- Shell commands before connecting: a helper left running in the background (`ssh -fN`, VPN) is no longer killed by a closed output pipe. Connection URLs with `#` in a password or in `{…}` values are read whole.
- Diagnostics replace connection names, hosts and users as whole words only.
- F5 with the navigator in use refreshes the navigator, not the active tab; ⌘W in a pop-up (Export, Backup …) closes the pop-up instead of the tab behind it, and no shortcut reaches the tabs while a question is open; Ctrl+Tab moves on in split layouts.
- An object editor shows the table as it is after the designer applied changes or a Refresh. ER "Edit table" opens the table designer.
- Rolling back a transaction reloads the results whose edits were saved inside it (they showed the rolled-back values). Typed text in the Value panel no longer goes to another row after a refresh, and Set NULL shows the NULL.
- "Save password" on an "Ask every time" connection stops asking. "Hide in navigator" no longer revives the old patterns of a filter that was switched off.
- PostgreSQL: a saved new row shows timestamptz in the session time zone, money with its symbol and tsvector / point / vector as text (not UTC or bytes); generated (`STORED`) columns are filled by the database when duplicating a row; casts no longer treat user types named like `region` or `price_range` as built-in; a collation typed as `myschema.mycoll` works.
- MySQL before 8.0.19 and MariaDB: times with a time zone are converted by the server with its daylight saving rules (they could be one hour off), in one query per statement.
- SQL Server: queries with `OPTION (MAXRECURSION n)` can be counted and paged.
- Migrations to DuckDB advance the auto-increment sequences past the copied ids. Imports detect a windows-1252 file whose first accent is cut by a read. A task run left "Running" before a reboot is closed even when its process number was reused.

### Changed
- The dark theme is a softer grey instead of near black, easier on the eyes over long sessions (panels, grid and editor backgrounds, borders and text adjusted together).
- The navigator rows are more compact: more of the tree fits in the sidebar.

## 0.3.12 — 2026-10-21

### Changed
- An in-memory database (`:memory:`, SQLite and DuckDB) is one per connection: a table made in the SQL editor is seen by the navigator and the data tabs (each session had an empty database of its own).
- Disconnect also closes the sessions of the connection's SQL editors and data tabs (they kept running with the old settings, transactions and locks); they open a new session for their next statement.
- Generated DDL follows the connected server: the MySQL / MariaDB version, CockroachDB, and SQLite's foreign key setting (a table rebuild no longer switches `foreign_keys` on).
- PostgreSQL: filter values and generated SQL no longer cast to enum, domain or extension types (`'happy'::mood` failed when the type's schema is not on the search path); built-in types keep their cast.
- MySQL: BIT and geometry cells are saved as `b'…'` and `ST_GeomFromText(…)` (the server refused the edits); a time with a time zone is written in the session's time zone instead of as UTC.
- DuckDB: changing a table with indexes drops and re-creates the indexes around the change (DuckDB refused it); a table that other tables reference with foreign keys cannot be changed in DuckDB, and the designer says so instead of failing half way.
- Import: new tables get roomier types (BIGINT, twice the longest text of the sample, 4 more digits for decimals); **Detect** reads binary values as base64 first in JSON and XML files (as the export writes them); a one-column CSV reads blank lines as NULL (as the export writes them); an accented character after the first 64 KB still selects windows-1252.
- Data compare matches a text key with a number or UUID key on the other side (`'1'` and `1`).
- A task that continues after errors is recorded as failed (and notifies) when a statement failed; the statements that worked stay applied.
- The table designer does not run DDL while its session has uncommitted changes of another tab (they would be committed with it).
- Settings: query history, the task scheduler and **Reduce motion** apply at once, not at the next start.
- Collect diagnostic info replaces connection names, hosts, users, databases and file names in the logs.

### Fixed
- **Data safety**: Drop… of an object of another database of the server (PostgreSQL, SQL Server with "Show all databases") dropped the object of the same name in the connection's database. Fetching more rows of `UPDATE … RETURNING`, `CALL` or `EXEC` ran the statement again. A failed Commit or Rollback in the SQL editor was not reported. Saving grid edits in manual commit mode left half of a failed batch applied (saving again repeated it). **Save** in the "Unsaved changes" prompt discarded the result edits.
- **Read-only connections**: T-SQL statements following another one without `;` (`SELECT 1 DELETE FROM t`), `SET … READ WRITE`, `default_transaction_read_only = off` and MySQL `/*! … */` comments (`INTO OUTFILE`) could write.
- **SQL editor**: choosing a schema after a database lost the database; a schema that cannot be used is reported; the error mark of a statement that is in the script twice; MySQL procedures with `IF (…) THEN`, `IF EXISTS` or `IF NOT` were split; `@b INT` after a blank line of a T-SQL parameter list ended the statement; `RESET ALL` or `DEFAULT VALUES` before a blank line swallowed the next statement; `'%'||?||'%'` placeholders (SQLite); completion of quoted names, `${var}`, `:name` and `@var`; formatting changed the case of ClickHouse columns such as `database` or `rows`; crashes with some non-Latin text (spell check, generated routine calls, debugger arguments).
- **Grid**: the Text, JSON and XML views showed old rows after Refresh or Fetch all; a client sort or filter was lost on refresh; scrolling no longer loaded more rows after a refresh; opening and closing a NULL cell in the record view stored ''; empty input in array, interval, inet, enum … cells is NULL; typing in the value panel was overwritten while rows arrived; "contains" filters found nothing on SQLite and SQL Server; a copied cell with line breaks pasted into several rows, and copied NULLs pasted as ''; a row inserted above the first row moved after sorting; a group filter replaced the current filter; Generate SQL → INSERT wrote NULL for DEFAULT cells; an open cell editor could write into another record when a background sort finished; a table opened through a foreign key with the same column names could save into the previous table; sorting mixed numbers and text could crash.
- **Transactions**: PostgreSQL `SET TRANSACTION ISOLATION LEVEL` in manual commit mode; a failing EXPLAIN aborted the transaction; the chosen schema was lost after ROLLBACK; untyped `$1` parameters inside a transaction. MySQL: the statement timeout cancelled a result being scrolled; a failed `ROLLBACK TO SAVEPOINT` or `DROP TEMPORARY TABLE` showed the transaction as ended.
- **Other databases of a server**: Generate SQL, Execute routine, foreign key navigation, References and dictionaries read the connection's database; a database that cannot be opened showed "Loading…" forever (it shows its error now, Refresh tries again).
- **Data transfer**: migrations into SQL Server identity columns failed and PostgreSQL sequences stayed behind the copied ids (SQL Server identity columns work for imports and data compare scripts too); JSON Lines whose first record holds an array imported nothing; two tables migrated into one target table are refused; a parallel export reported "cancelled" instead of the error that stopped it; rows written in replace mode were overcounted; XLSX: blank rows above the data, and a warning for cells right of the columns found.
- **Schema compare**: foreign keys of a dropped table on a key that changes are dropped first; Apply re-ticked the excluded objects.
- **Drivers**: PostgreSQL collations like `"en_US.utf8"`, `REINDEX SCHEMA` in manual commit mode, the `sslmode` property for the client tools. MySQL: a new primary key on a column added in the same change, `RANGE COLUMNS … MAXVALUE`, metadata search under `NO_BACKSLASH_ESCAPES`, table statistics and internal queries with a non-UTF-8 connection character set, client tools through an SSH tunnel with Verify full. SQL Server: Count rows and paging of `WITH` queries, key changes of a table other tables reference, error positions after `GO`. ClickHouse: `USE` after a comment containing "use", the engine of a materialized view without `TO`, sorting key changes that ClickHouse cannot make fail instead of doing nothing. DuckDB: the sequence of a renamed table or column, `TIME '24:00:00'`, Checkpoint of a schema, TIME_NS results (an error instead of a closed connection). SQLite: Cancel of a statement waiting to start. A SQL Server or ClickHouse session could hang when an old result was dropped late.
- **Other**: Reset all settings did nothing; Terminate session could hit another session after an auto-refresh; a backup or maintenance closed while running stayed "Running"; Show rows of a data search used the connection chosen afterwards; Save as task saved twice on a double-click; closing a SQL editor on another database closed the session the navigator and other tabs share there. Tasks: SQL tasks with a database on PostgreSQL always failed, an import with a repeated id, Windows task ids, runs of a live `--run-task` marked interrupted. A password saved by another TernaryGrid process could be lost; the connection dialog deleted a saved password it could not read (locked vault); double-quoted passwords stayed in the history; SQL Server JDBC URLs with `{…}` values; a before-connect command that starts a background helper timed out; external formatter output over 64 KB; the last lines of a client tool's error; `~` for paths next to the home folder; renaming a script by case only (macOS).

## 0.3.11 — 2026-10-20

### Changed
- Errors of a result open a pop-up, in full (selectable, scrolls when long) with **Copy**: a refused edit, a failed save or paste, a failed query (once; the ⚠ in the status bar shows it again). A table without a key explains why it is read-only and offers **Define virtual key…**.

### Fixed
- Updates always offer the newest release: Check for Updates… and the Update button ask GitHub again instead of offering a version found earlier (0.3.8 offered 0.3.9 although 0.3.10 was out). An update being installed is replaced by a newer one.
- A table of another database of the server (PostgreSQL, SQL Server) was read-only ("no primary or unique key") although it has a key: its keys are now read in its own database.

## 0.3.10 — 2026-10-20

### New
- The main toolbar shows where the focused tab works, as in DBeaver: its connection (logo, name, the connection type's colour) and `schema@database` (e.g. `public@zain_iq`; one name for MySQL or SQLite). A click shows it in the navigator. The tab's tooltip names them too, and the status bar now shows the tab's own database and schema (a table of another database included) instead of the connection's current ones.

## 0.3.9 — 2026-10-20

### Changed
- Light theme: the UI text is a little heavier (Inter Medium instead of Regular) and the secondary text (column names, details) is darker, so it reads more easily; the dark theme keeps Inter Regular. The font follows the theme, also when the theme follows the system.
- Grid messages (e.g. why a cell cannot be edited) appear once, in the status bar under the grid, instead of also over the data.

### Fixed
- A table without a primary key or unique constraint but with a unique index (`CREATE UNIQUE INDEX`) is editable: the index identifies the rows, as in DBeaver (NOT NULL columns preferred; partial and expression indexes are not used).

## 0.3.8 — 2026-10-20

### Changed
- Scroll bars are easy to see: the data grid's thumb stands out from its track in both themes (stronger while hovered or dragged), and the other scroll bars stay visible instead of appearing only on hover.
- Booleans are check boxes (☑ / ☐) in the grid and the record view, without the words; Settings → Result sets still offers true / false or 1 / 0. Copying a boolean still gives true / false.

## 0.3.7 — 2026-10-20

### Changed
- Connections show their database's logo — PostgreSQL's elephant, MySQL's dolphin, MariaDB's seal, SQLite's feather, CockroachDB, ClickHouse, DuckDB (from Simple Icons) — in its colour, in the navigator, the connection dialog and the start page; SQL Server keeps the database icon. A connection type's colour (e.g. production) now tints the connection's row, DBeaver-like.
- New screenshots in the README.

## 0.3.6 — 2026-10-20

### Changed
- Record view of one row: the same table as rows side by side — column names down the left (the type on hover, key columns pinned), the value column with a draggable border (double-click fits it), a click picks a value (⌘C copies it), a double-click edits it, booleans have a check box; row navigation and Hide empty stay above it.
- Rows side by side: the "Differences only" option and the difference marks were removed.
- Pop-ups close by themselves once their job succeeded, and a notification tells the result: export (with the file's name and **Show in Finder**), import, data transfer, mock data, backup (Show in Finder) / restore, maintenance without output to read, change password. A failure, a partial failure or warnings keep the pop-up open.

## 0.3.5 — 2026-10-20

### New
- Filter bar: the WHERE and ORDER BY boxes suggest the result's column names (and AND, OR, LIKE, IS NULL … / ASC, DESC) for the word being typed; ↑ ↓ to pick, Tab or Enter to take one, Escape to close. Column names are quoted when the database needs it.

### Fixed
- SQL editor: an editor opened on a database in the navigator (PostgreSQL) suggested only keywords after FROM — its schema snapshot had no schema; it now uses the database's current schema (partitioned tables included, partitions not), reads another database of the server through its own session, and no longer mixes in tables of other databases. The schema button shows the schema in use.
- macOS: a crash on MacBooks with a Touch Bar (an AppKit exception in the Touch Bar's responder tracking); TernaryGrid now keeps the Touch Bar machinery away (it has no Touch Bar items).

## 0.3.4 — 2026-10-20

### Changed
- Record view: no type column any more (more room for the values); the type shows when the pointer is on a column name.
- Rows side by side: the columns whose values differ between the selected rows are marked (an amber bar and background, the name in full colour) and counted; **Differences only** shows just those.
- Record view: **Hide empty** hides the NULL and empty columns; key columns stay at the top while the others scroll; both choices (and Differences only) are remembered.
- Command palette: full-width rows with coloured icons and each command's category and shortcut on the right; no more duplicate commands; a word typed in one piece ranks first ("set" → Settings).
- Wizards in pop-ups (export, import, backup …): the title bar names the wizard and the connection (no second heading), and the main action (Run export, Start backup, Generate …) is a blue button; so is "Save and connect" in the connection dialog.
- Navigator: long names and connection details are cut with "…" at the panel's edge.
- Connection dialog: the database types in their colours; Settings: coloured section icons, and the update check text says "at start and every few hours".
- ER diagram: one toolbar (the layout, edit mode and export buttons were shown twice).
- Primary key columns in the properties' column list have a gold key; the column lines of property tables end at the last row.
- Navigator menus show the keys: Open ↩, Copy name ⌘C, Refresh F5, Drop… ⌘⌫ (new: ⌘C copies the selected object's name, ⌘⌫ / Delete opens the drop dialog), New SQL editor ⌘].

### New
- Connection folders: New folder (navigator toolbar and folder menu), Rename folder…, Delete folder… (its connections and subfolders move up; no connection is deleted), and Move to folder in a connection's menu.

### Fixed
- SQL editor: the completion popup no longer stays open after running a statement.
- PostgreSQL: the data of a table in another database of the server (shown with "Show all databases") failed with "relation … does not exist"; the data tab now connects to that database.

## 0.3.3 — 2026-10-20

### Changed
- Coloured icons, DBeaver-style, so things can be told apart at a glance: in the navigator solid orange folders, blue tables, teal views, gold keys and indexes, magenta functions, and connections in their database's colour (PostgreSQL blue, MySQL teal, MariaDB brown …) with a green / orange / red dot for connected / connecting / failed; in menus, buttons, toolbars and tab titles green for new and run, red for delete and stop, gold for edit, blue for refresh, teal for export and import. One palette readable in the light and the dark theme.
- Primary buttons (New connection, Install update, Restart now) are blue in the dark theme too.

## 0.3.2 — 2026-10-20

### Changed
- Export, import, data transfer, mock data, backup / restore, maintenance, change password and the foreign data wrapper configurator open in a pop-up window over the tabs instead of a new tab (movable and resizable; the close button cancels a running job as before).

## 0.3.1 — 2026-10-20

### New
- macOS application menu like other Mac apps: About TernaryGrid, **Check for Updates…**, Settings… (⌘,), Services, Hide TernaryGrid / Hide Others / Show All, Quit TernaryGrid (⌘Q, asks about unsaved scripts first).
- One-line installer: `curl -fsSL https://raw.githubusercontent.com/ilhamnadhif/ternarygrid/master/scripts/install.sh | bash` installs or updates TernaryGrid in /Applications without the Gatekeeper prompt.

## 0.3.0 — 2026-10-20

### New
- Navigator: server-level objects like DBeaver's — roles, tablespaces, settings, foreign data wrappers, event triggers, extensions (PostgreSQL), users, status and variables, engines, charsets, plugins (MySQL / MariaDB), logins and configuration (SQL Server), and more — grouped under Security, Storage, Administer and System Info, each with properties, DDL and sub-objects.
- Navigator: hide an object, link with the editor, move connections up / down, disconnect the other connections, create an index or a unique constraint from a column, execute a stored procedure, Open Database Object (⌘⇧D), several projects.
- Properties panel for the selected navigator object (View → Properties panel).
- SQL editor: code folding, mark occurrences, open declaration (⌘ click / F3), next / previous statement, copy the statement, count its rows, evaluate an expression, morph to a delimited list, trim trailing spaces, search on the web, save / load execution plans, formatter choices (compact, external command, current statement only).
- Data editor: add a row before the current one, copy a value from the row above / below, generate UUIDs, fit columns, hide empty columns, move columns, zoom, highlight rows by value, save the filter and order as the table default.
- Database tools: PostgreSQL backup of all databases or only roles and tablespaces (pg_dumpall), enable / disable triggers, a foreign data wrapper configurator, InnoDB memory and key cache charts in the MySQL dashboard.
- Software update (macOS): with automatic checks on, TernaryGrid looks for a new release at every start and every 6 hours; a new version shows its notes and installs in place (download, signature check, quit, swap, reopen — an administrator password only when needed), or lights up an Update button in the toolbar. Help → Check for updates… does the same on demand.
- Pending transactions (Database menu): every connection with uncommitted changes, commit or roll back one or all; quitting with open transactions asks first.
- Help → Error log, Tip of the day, Collect diagnostic info (a zip without passwords, host names or other connection details); Settings → Reset all settings.
- Clearer text and calmer colours: the Inter typeface, near-black (light) / near-white (dark) text instead of thin grey text, new light and dark themes.
- Column menu (▾ in every column header): order ascending / descending, disable the order, filter by the current cell's value, write a custom condition, save or reset the default filter, remove all filters and orderings.
- The result toolbar is grouped (refresh · editing · export · view · panels) with the row count and fetch buttons on the right; messages such as "The result has no geometry column" appear there instead of over the buttons.
- Interface polish: a new start page (start actions with their shortcuts, recent connections and scripts); text fields with a visible border in dialogs; a main toolbar with global actions only (new connection and editor, query history, pending transactions, tasks, command palette; running, transactions and the active connection stay in the SQL editor's toolbar, green run and red stop); the result filter bar on one line with a Server / Client switch; readable property tables; shorter database file paths in the navigator; notifications no longer cover the row count.
- Record view: booleans are check boxes (a click toggles them), never a text field.
- Rows side by side: drag a column border in the header to resize it (also the column-name column), double-click the border to fit the longest value.
- Tab with several rows selected shows them side by side (one column per row, like DBeaver); ⌘C copies the picked value.
- The app icon has transparent corners (no white square in the Dock and Finder).
- Record view redesigned: column names with key / link icons and types, values styled by kind (NULL, true / false, JSON), the selected field highlighted, a copy button per value, a row number to jump to.
- Tab in the result grid shows the selected row as a record (column → value, long values wrapped) like DBeaver; Tab goes back, ← / → show the previous / next row.
- New schema… is on database and schema nodes (a schema belongs to a database), not on the connection of servers with several databases; the start page lists recent connections on two lines (name, then the address).
- Production connections ask before statements that change data or schema only; SELECT, EXPLAIN and sorting or filtering a table run without a question (dangerous statements still always ask).
- macOS Keychain: all TernaryGrid passwords are kept in one Keychain entry, read once per launch, so the Keychain asks at most once (not once per password and connection); existing entries move into it automatically.
- Fixed: the Create button of New database… could not be clicked (the dialog grew every frame); New database… is also on database nodes, and the new database appears in the navigator ("Show all databases" is turned on when only the connection's database was listed).
- New database… and New schema… (connection menu, database menu, Database menu, command palette): name, owner / encoding / template (PostgreSQL) or character set / collation (MySQL, MariaDB, SQL Server), the statement shown before it runs.
- Main toolbar buttons that cannot work in the current tab are greyed out and say why (e.g. Run needs a SQL editor, Commit needs manual commit).
- Exported files are named after the database, schema and table (or partition) as the database names them, then the date and time, e.g. `shop_public_orders_20261019_101500.csv` (MySQL: `shop_orders_…`, SQLite: `file_orders_…`).

## 0.2.0 — 2026-10-18

### New
- Switch between the light and the dark theme any time: View → Theme, the sun / moon button in the status bar, or "Toggle Light / Dark Theme" in the command palette (a shortcut can be set in Settings → Keyboard shortcuts).
- "What's new" after an update, and an optional daily check for new releases with Download, Skip this version and Remind me later (Help → Check for updates…).

### Fixed
- PostgreSQL with manual commit (production connections): changing the ORDER BY or filter of a large table no longer fails with "current transaction is aborted". Each statement now runs in its own savepoint, so a failed or cancelled statement no longer aborts the whole transaction.
- Enter now runs the query in the parameter dialog, and confirms the connection password and task folder prompts.
- The command palette always opens empty and closes when you click elsewhere.
- MySQL: closing a large result stops the query on the server instead of reading every row; query timeouts are applied while rows stream.
- MariaDB backup and restore work with the MySQL client tools when the MariaDB ones are not installed.
- SQLite backup offers only what SQLite supports (SQL dump or database file copy); "Change password" is hidden for databases without passwords.
- The connection dialog fits on small screens; clicking anywhere on a column header sorts it.

## 0.1.0 — 2026-10-17

First release: a native SQL client for PostgreSQL, CockroachDB, MySQL, MariaDB, SQLite, SQL Server, ClickHouse and DuckDB with a SQL editor, data grid, navigator, data transfer, compare, tasks, backup / restore, administration tools and an optional AI assistant.
