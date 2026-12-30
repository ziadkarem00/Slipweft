# Slipweft

**Sort support tickets on your Windows PC.** Import ticket files, review suggested queues and download a clean spreadsheet or report. No sign-in, API key or terminal required.

[**Download Slipweft for Windows x64**](https://github.com/ziadkarem00/Slipweft/releases/download/v1.1.0/Slipweft-v1.1.0-windows-x64.zip) · [SHA-256 checksum](https://github.com/ziadkarem00/Slipweft/releases/download/v1.1.0/SHA256SUMS.txt) · [Watch the short demo](docs/demo.gif)

![Slipweft showing file selection, sample tickets and the two available workflows](docs/import.png)

## Start here

1. Right-click the downloaded ZIP and choose **Extract All**. Open the extracted folder and double-click **slipweft.exe**. The app opens in your default browser. Keep the tab open.
2. Click **Try sample tickets**. You’ll see eight synthetic tickets. Choose **Needs review** in the queue filter. On T05, select **Billing** because the customer wants a refund.
3. Click **Export tickets** and choose **CSV** for a spreadsheet, **JSON** for another app or **Markdown** for a report. Find the file in browser downloads. Filters affect the view only. Exports include all tickets.

Use **Start over** for a new batch or **Quit** to end the local session. The executable is portable and unsigned. Check the published checksum before running it. The application does not require administrator rights.

![Review screen with eight validated tickets and a mixed request flagged for a human decision](docs/review.png)

## Bring your own tickets

Drag files onto the import area or use **Choose files**. Select **Review tickets** when ready. The included [sample CSV](examples/inbox/01.csv) shows the column names. For [Markdown](examples/inbox/02.md) or [text](examples/inbox/03.txt), put one ticket in each file with one field per line.

| Workflow | Required fields | What you get |
| --- | --- | --- |
| Ticket triage | id, priority, email, subject | ID, priority, masked email and suggested or corrected queue |
| Priority audit | id, priority | Unique IDs and normalized priorities, without classification |

Use non-sensitive, unique IDs of up to 80 ASCII letters, digits, dots, dashes or underscores. Priorities are high, normal or low. The app stops on invalid data and identifies the file and record to fix. Use UTF-8, up to 20 files, 500 KiB each, 2 MB total and 2,000 tickets. Each file can have up to 10,001 lines. CSV supports 64 columns. Triage subjects are limited to 4,096 bytes.

### Multilingual routing and private preview

Desktop triage matches [local phrases](examples/routing/train.csv) in English, Egyptian Arabic, Arabizi and mixed-language subjects. Try [multilingual.csv](examples/routing/multilingual.csv) from the ZIP. A single matching queue is suggested. Conflicting queues, unknown topics and recognized uncertainty markers default to **Needs review**. Unsupported spellings can still produce mistakes. Check each suggestion before acting.

Open **Queues & private preview** before importing. Add up to five queues such as `returns` with comma-separated phrases like `exchange, تبديل, tabdeel`. Each name uses 2–24 English letters, digits or dashes and begins with a letter. Use up to 12 distinct phrases per queue. Settings last until Start over or reload.

**Preview original subjects** is off by default. Opting in shows potentially sensitive text on screen. Back to import, Start over, Quit and reload clear that preview. The server keeps only projected ticket rows for downloads and validates queue choices against the current batch. Desktop CSV, Markdown and JSON omit subjects even after preview.

[Desktop evaluation by language and priority](docs/routing.md) · [Original CLI evaluation](#does-it-work)

### Your data

The browser talks to a temporary server on 127.0.0.1. The app checks the host, origin and a random per-session key. It accepts selected file contents, never local paths. The desktop workflow keeps results in memory and writes no ticket history. The browser handles downloads. Use a private folder. IDs remain visible. Email fields are masked and subject lines and extra fields are omitted. Slipweft never sends messages or forwards tickets to a hosted service.

Reloading clears the view and unsaved corrections. **Quit** stops the server. Closing just the tab allows up to ten minutes before the idle server exits. If the browser does not open, check your default browser setting and relaunch.

## Developer guide

The original CLI, workflow language, evaluation and [v0.1.0 source release](https://github.com/ziadkarem00/Slipweft/releases/tag/v0.1.0) remain available. Run `cargo run --locked` to open the app. For a CLI workflow, use the following commands from the repository root with stable Rust. Only the initial dependency download needs a network connection.

```sh
cargo run --locked -- examples/audit.flow examples/inbox
cargo run --locked -- examples/triage.flow examples/inbox --provider bayes --dry-run
cargo run --locked -- examples/triage.flow examples/inbox --provider bayes
```

Every normal CLI run gets a new directory under `runs/` in the working directory. Its name combines Unix nanoseconds and process ID. A readable, complete `run.json` records counts, formats, provider and elapsed microseconds. Ignore directories missing valid metadata after an interrupted write. A dry run parses, validates and renders in memory without creating run files. Errors go to stderr with exit code 1.

## Write a workflow

Supply a flat directory of regular UTF-8 files. Each CSV row is a record. In .md and .txt files use one record per file and one `key: value` per line. Blank lines and # headings are skipped. A leading bullet (`- `) is optional. Keys normalize to lowercase ASCII letters, digits and underscores. Use lowercase names in the workflow. Inputs are processed in sorted filename order and then row order.

```text
require id priority email subject
unique id
lower priority
oneof priority high normal low
redact email
classify subject queue
keep id priority email queue
export json
export csv
export md
```

- `require` rejects blank or missing fields. `unique` checks the entire batch. `lower` normalizes a value before `oneof` checks exact membership.
- `redact` replaces the named value. `classify` writes a new field. `keep` drops every unlisted column.
- `export` selects formats for the final batch. All rows must finish with identical keys. The CLI writes columns alphabetically. CSV prefixes potential formula values with an apostrophe. Markdown flattens newlines and escapes table separators.
- Invalid steps or records stop the batch before export. Errors use positions instead of printing input values. Inspect the indicated line and record in the sorted batch.

## Local classification

Providers are off by default. The [provider interface](src/provider.rs) receives only the selected string. Pass `--provider mock` for a constant test label or `--provider bayes` for multinomial naïve Bayes with equal class priors and add-one smoothing. Six synthetic [training examples](examples/training.csv) are embedded at compile time. Rebuild after changing them. Unknown words are ignored. Ties and entirely unknown text go to **review**. No API keys, remote model calls or hosted inference.

## Does it work?

[Eight separate test tickets](examples/inbox) include a quoted comma, mixed capitalization, an unknown topic and a mixed request. The expected queue reflects the requested action. All 8 IDs, 8 priorities and 8 masked email values matched. **7 of 8 queues matched (87.5%)**. T05 asks for a refund for a delayed shipment. Two delivery words outweighed one billing word. Review suggestions before acting on them. This tiny synthetic case demonstrates behavior and cannot estimate production accuracy.

```sh
cargo test --locked
cargo build --locked
python evaluate.py target/debug/slipweft.exe
```

Use Python 3.10+ and omit .exe on Linux/macOS. Adjust the executable path if CARGO_TARGET_DIR is set. The [evaluator](evaluate.py) compares JSON and CSV on every run, checks repeatability, scores each field and fails on extraction errors or fewer than seven correct routes.

For the original v0.1.0 CLI on Windows 10, i7-6500U, Rust 1.99.1 debug build, the **median was 15.129 ms** with sample variance **56.709 ms²**. One warm-up was discarded before 11 process launches in fresh temporary directories. Timings include startup, training, file reads, transformations, three exports and metadata writes. They exclude compilation, directory setup, verification and cleanup. [Raw timings](measurements.txt) include a 40 ms outlier.

## Architecture and limits

[Library](src/lib.rs) → ordered in-memory rows → workflow steps and optional provider → final schema check → [CLI renderers and run history](src/main.rs). The [desktop adapter](src/desk.rs) narrows this engine to two fixed workflows. A small [HTTP server](src/web.rs) serves the embedded [frontend](ui) and checks queue edits against the active batch. Direct dependencies are csv, serde_json and getrandom.

### Test and package

[CI](.github/workflows/ci.yml) runs Rust tests, formatting, Clippy, the original evaluation and a loopback smoke test. Pull requests also build the Windows x64 ZIP, generate SHA-256 and launch the extracted program. To repeat the desktop check locally run `python tests/desktop.py target/debug/slipweft.exe` after building. For the optional browser test, copy [browser.cjs](tests/browser.cjs) to a scratch directory with playwright-core installed and run `node browser.cjs PATH_TO_EXE PATH_TO_EXAMPLES_INBOX` there with Edge installed. Screenshots are written to that directory.

### CLI data handling

Use small, trusted local batches and a private working directory. Redaction is explicit and field-based. Other fields can still contain sensitive data. Exported files are unencrypted, and Markdown is intended for trusted text. No recursive traversal, general Markdown parser, background service or automatic ticket submission.

[MIT](LICENSE) for first-party code.
