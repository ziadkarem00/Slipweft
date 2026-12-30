mod desk;
mod router;
mod web;
use slipweft::{
    parse,
    provider::{Bayes, Mock, Provider},
    read_dir, run, Batch,
};
use std::{
    env, fs,
    path::Path,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const USAGE: &str = "slipweft FLOW INPUT_DIR [--provider bayes|mock] [--dry-run]";
fn cell(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('|', "&#124;")
        .replace(['\r', '\n'], " ")
        .replace('[', "&#91;")
        .replace(']', "&#93;")
}
fn render(batch: &Batch, fmt: &str) -> Result<Vec<u8>, String> {
    let header: Vec<_> = batch.rows[0].keys().cloned().collect();
    match fmt {
        "json" => serde_json::to_vec_pretty(&batch.rows).map_err(|_| "JSON encoding failed".into()),
        "csv" => {
            let mut out = csv::Writer::from_writer(vec![]);
            out.write_record(header).map_err(|_| "CSV header failed")?;
            for row in &batch.rows {
                out.write_record(row.values().map(|v| {
                    if v.trim_start().starts_with(['=', '+', '-', '@']) {
                        format!("'{v}")
                    } else {
                        v.clone()
                    }
                }))
                .map_err(|_| "CSV encoding failed")?;
            }
            out.into_inner().map_err(|_| "CSV flush failed".into())
        }
        "md" => {
            let mut table = format!(
                "| {} |\n|{}\n",
                header.join(" | "),
                " --- |".repeat(header.len())
            );
            for row in &batch.rows {
                table.push_str(&format!(
                    "| {} |\n",
                    row.values()
                        .map(|s| cell(s))
                        .collect::<Vec<_>>()
                        .join(" | ")
                ));
            }
            Ok(table.into_bytes())
        }
        _ => Err("unsupported format".into()),
    }
}
fn execute() -> Result<(), String> {
    let start = Instant::now();
    let mut args = env::args().skip(1);
    let Some(flow) = args.next() else {
        return web::serve(true);
    };
    if flow == "--serve" {
        return web::serve(false);
    }
    if flow == "--help" {
        println!("{USAGE}");
        return Ok(());
    }
    let dir = args.next().ok_or(USAGE)?;
    let mut dry = false;
    let mut mode = "off";
    let mut bayes = Bayes::default();
    let mut provider: Option<&dyn Provider> = None;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--dry-run" => dry = true,
            "--provider" if provider.is_none() => match args.next().as_deref() {
                Some("mock") => {
                    mode = "mock";
                    provider = Some(&Mock);
                }
                Some("bayes") => {
                    mode = "bayes";
                    for row in parse("csv", include_str!("../examples/training.csv"))? {
                        bayes.teach(&row["label"], &row["text"]);
                    }
                    provider = Some(&bayes);
                }
                _ => return Err(USAGE.into()),
            },
            _ => return Err(USAGE.into()),
        }
    }
    let flow = fs::read_to_string(flow).map_err(|_| "cannot read UTF-8 workflow")?;
    let batch = run(&flow, read_dir(Path::new(&dir))?, provider)?;
    let files = batch
        .formats
        .iter()
        .map(|fmt| Ok((fmt, render(&batch, fmt)?)))
        .collect::<Result<Vec<_>, String>>()?;
    let count = batch.rows.len();
    let summary = format!("records={count} exports={} provider={mode}", files.len());
    if dry {
        println!("dry-run {summary}");
        return Ok(());
    }
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "clock error")?
        .as_nanos();
    let path = Path::new("runs").join(format!("{id}-{}", std::process::id()));
    fs::create_dir_all("runs").map_err(|_| "cannot create runs")?;
    fs::create_dir(&path).map_err(|_| "cannot create unique run")?;
    for (fmt, data) in files {
        fs::write(path.join(format!("records.{fmt}")), data)
            .map_err(|_| "export failed: incomplete run")?;
    }
    let history = serde_json::json!({"records":count,"formats":batch.formats,"provider":mode,"elapsed_us":start.elapsed().as_micros()});
    fs::write(path.join("run.json"), history.to_string())
        .map_err(|_| "cannot mark run complete")?;
    println!("{summary} output={}", path.display());
    Ok(())
}
fn main() {
    if let Err(message) = execute() {
        eprintln!("error: {message}");
        std::process::exit(1);
    }
}
