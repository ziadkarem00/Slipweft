pub mod provider;
use provider::Provider;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
pub type Row = BTreeMap<String, String>;
type Result<T> = std::result::Result<T, String>;

fn insert(row: &mut Row, key: &str, value: &str) -> Result<()> {
    let name = key.trim().to_ascii_lowercase();
    if name.is_empty()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || row.insert(name, value.trim().into()).is_some()
    {
        return Err("invalid or duplicate field".into());
    }
    Ok(())
}

pub fn parse(ext: &str, text: &str) -> Result<Vec<Row>> {
    let mut rows = Vec::new();
    match ext {
        "csv" => {
            let mut reader = csv::Reader::from_reader(text.as_bytes());
            let headers = reader.headers().map_err(|_| "invalid CSV header")?.clone();
            for (i, record) in reader.records().enumerate() {
                let record = record.map_err(|_| format!("invalid CSV record {}", i + 1))?;
                let mut row = Row::new();
                for (key, val) in headers.iter().zip(record.iter()) {
                    insert(&mut row, key, val)?;
                }
                rows.push(row);
            }
        }
        "txt" | "md" => {
            let mut row = Row::new();
            for (i, line) in text.lines().enumerate() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let (key, value) = line
                    .trim_start_matches("- ")
                    .split_once(':')
                    .ok_or_else(|| format!("expected field and colon on line {}", i + 1))?;
                insert(&mut row, key, value)?;
            }
            if !row.is_empty() {
                rows.push(row);
            }
        }
        _ => return Err("unsupported extension".into()),
    }
    if rows.is_empty() {
        return Err("empty document".into());
    }
    Ok(rows)
}

pub fn read_dir(dir: &Path) -> Result<Vec<Row>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).map_err(|_| "cannot open input directory")? {
        let entry = entry.map_err(|_| "cannot list inputs")?;
        if !entry
            .file_type()
            .map_err(|_| "cannot inspect input")?
            .is_file()
        {
            return Err("expected regular input files only".into());
        }
        files.push(entry.path());
    }
    files.sort();
    let mut rows = Vec::new();
    for (i, file) in files.iter().enumerate() {
        let text = fs::read_to_string(file)
            .map_err(|_| format!("cannot read UTF-8 document {}", i + 1))?;
        rows.extend(
            parse(
                file.extension().and_then(|s| s.to_str()).unwrap_or(""),
                &text,
            )
            .map_err(|e| format!("document {}: {e}", i + 1))?,
        );
    }
    if rows.is_empty() {
        return Err("no input documents".into());
    }
    Ok(rows)
}

pub struct Batch {
    pub rows: Vec<Row>,
    pub formats: BTreeSet<String>,
}

pub fn run(flow: &str, mut rows: Vec<Row>, provider: Option<&dyn Provider>) -> Result<Batch> {
    let mut formats = BTreeSet::new();
    for (i, line) in flow.lines().enumerate() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let words: Vec<_> = line.split_whitespace().collect();
        let mut seen = BTreeSet::new();
        for (j, row) in rows.iter_mut().enumerate() {
            let err = |why: &str| format!("step line {}, record {}: {why}", i + 1, j + 1);
            let get = |key: &str| {
                row.get(key)
                    .filter(|v| !v.is_empty())
                    .ok_or_else(|| err("required field missing or blank"))
            };
            match words.as_slice() {
                ["require", fields @ ..] if !fields.is_empty() => {
                    for field in fields {
                        get(field)?;
                    }
                }
                ["unique", key] => {
                    if !seen.insert(get(key)?.clone()) {
                        return Err(err("duplicate value"));
                    }
                }
                ["lower", key] => {
                    let v = get(key)?.to_lowercase();
                    row.insert(key.to_string(), v);
                }
                ["oneof", key, values @ ..] if !values.is_empty() => {
                    if !values.contains(&get(key)?.as_str()) {
                        return Err(err("value outside allowed set"));
                    }
                }
                ["redact", key] => {
                    get(key)?;
                    row.insert(key.to_string(), "[redacted]".into());
                }
                ["classify", key, dest] => {
                    let p = provider.ok_or_else(|| {
                        err("classify requires --provider bayes or --provider mock")
                    })?;
                    let label = p.classify(get(key)?);
                    insert(row, dest, &label)
                        .map_err(|_| err("invalid or existing destination"))?;
                }
                ["keep", fields @ ..] if !fields.is_empty() => {
                    for key in fields {
                        get(key)?;
                    }
                    row.retain(|key, _| fields.contains(&key.as_str()));
                }
                ["export", fmt @ ("csv" | "json" | "md")] => {
                    formats.insert(fmt.to_string());
                }
                _ => return Err(err("unknown step or wrong arguments")),
            }
        }
    }
    if formats.is_empty() {
        return Err("missing export step".into());
    }
    let first = rows.first().ok_or("no records")?;
    if rows.iter().any(|row| !row.keys().eq(first.keys())) {
        return Err("inconsistent schema: use keep to select common fields".into());
    }
    Ok(Batch { rows, formats })
}

#[test]
fn rejects_duplicate_keys_and_ragged_rows() {
    assert!(parse("md", "ID: 1\nid: 2").is_err());
    assert!(parse("csv", "id,n\n1").is_err());
}
#[test]
fn errors_hide_input() {
    let rows = parse("txt", "priority: private").unwrap();
    assert!(!run("oneof priority high", rows, None)
        .err()
        .unwrap()
        .contains("private"));
}
