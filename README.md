# Slipweft

Turn a folder of support tickets into a review queue without sending text off the machine. One Rust command reads CSV, Markdown and plain text, checks required fields, masks contact details and writes a table for people plus structured files for downstream tools.

**[Example workflow](examples/triage.flow) · [Ground truth](examples/expected.csv) · [Measurements](measurements.txt) · [CI](.github/workflows/ci.yml)**

## Try it

From the repository root with stable Rust and Cargo, run the following. The initial build downloads dependencies. The executable runs offline.

```sh
cargo run --locked -- examples/audit.flow examples/inbox
cargo run --locked -- examples/triage.flow examples/inbox --provider bayes --dry-run
cargo run --locked -- examples/triage.flow examples/inbox --provider bayes
```

### CLI demo on Windows

```text
dry-run records=8 exports=3 provider=bayes
records=8 exports=3 provider=bayes output=runs\1798590796010709200-9448
```

Open `records.md` inside the printed directory. Here are four rows from that run.

| email | id | priority | queue |
| --- | --- | --- | --- |
| [redacted] | T01 | high | billing |
| [redacted] | T02 | low | access |
| [redacted] | T03 | normal | delivery |
| [redacted] | T04 | high | review |

Every normal run gets a new directory under `runs/` in the working directory. Its name combines Unix nanoseconds and process ID. A readable, complete `run.json` records counts, formats, provider and elapsed microseconds. Ignore directories missing valid metadata after an interrupted write. A dry run parses, validates and renders in memory without creating run files. Errors go to stderr with exit code 1.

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

On Windows 10, i7-6500U, Rust 1.99.1 debug build, the **median was 15.129 ms** with sample variance **56.709 ms²**. One warm-up was discarded before 11 process launches in fresh temporary directories. Timings include startup, training, file reads, transformations, three exports and metadata writes. They exclude compilation, directory setup, verification and cleanup. [Raw timings](measurements.txt) include a 40 ms outlier.

## Architecture and limits

[Library](src/lib.rs) → ordered in-memory rows → workflow steps and optional provider → final schema check → [CLI renderers and run history](src/main.rs). Only csv and serde_json are direct dependencies.

Use small, trusted local batches and a private working directory. Redaction is explicit and field-based. Other fields can still contain sensitive data. Exported files are unencrypted, and Markdown is intended for trusted text. No recursive traversal, general Markdown parser, background service or automatic ticket submission.

[MIT](LICENSE) for first-party code.
