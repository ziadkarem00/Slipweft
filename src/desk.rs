use serde_json::{json, Value};
use slipweft::{parse, run, Batch};
use std::collections::BTreeSet;

#[derive(Default)]
pub struct Desk {
    current: Option<(String, Batch, BTreeSet<String>)>,
    serial: u64,
}

const SAMPLE: [(&str, &str); 3] = [
    ("csv", include_str!("../examples/inbox/01.csv")),
    ("md", include_str!("../examples/inbox/02.md")),
    ("txt", include_str!("../examples/inbox/03.txt")),
];

fn check_csv(text: &str) -> Result<(), String> {
    let mut quoted = false;
    let mut start = true;
    let mut closed = false;
    let mut chars = text.chars().peekable();
    let mut columns = 1;
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                } else {
                    quoted = false;
                    closed = true;
                }
            }
        } else if matches!(c, ',' | '\n' | '\r') {
            if c == ',' {
                columns += 1;
            } else {
                columns = 1;
            }
            if columns > 64 {
                return Err("Use at most 64 columns.".into());
            }
            start = true;
            closed = false;
        } else if c == '"' && start {
            quoted = true;
            start = false;
        } else if c == '"' || closed {
            return Err("Check the placement of CSV quotes.".into());
        } else {
            start = false;
        }
    }
    if quoted {
        return Err("Close the quoted CSV field.".into());
    }
    Ok(())
}

impl Desk {
    pub fn process(&mut self, data: &Value) -> Result<Vec<u8>, String> {
        let triage = match data["mode"].as_str() {
            Some("triage") => true,
            Some("audit") => false,
            _ => return Err("Select a workflow.".into()),
        };
        let sample = data["sample"] == true;
        let mut files = Vec::new();
        if sample {
            files.extend(SAMPLE);
        } else {
            let items = data["files"].as_array().ok_or("Choose files first.")?;
            if !(1..=20).contains(&items.len()) {
                return Err("Select 1 to 20 files.".into());
            }
            for item in items {
                files.push((
                    item["ext"].as_str().ok_or("Missing format.")?,
                    item["text"].as_str().ok_or("Missing text.")?,
                ));
            }
        }
        let mut rows = Vec::new();
        let mut ids = BTreeSet::new();
        let mut total = 0;
        let model = crate::router::Router::new(if triage {
            &data["custom"]
        } else {
            &Value::Null
        })?;
        let preview = triage && data["preview"] == true;
        let mut subjects = Vec::new();
        let mut reasons = Vec::new();
        let mut mixed = Vec::new();
        for (n, (ext, text)) in files.iter().enumerate() {
            let text = text.trim_start_matches('\u{feff}');
            let file = format!("File {}", n + 1);
            total += text.len();
            if text.len() > 512000 || total > 2000000 {
                return Err("Limit each file to 500 KiB and the batch to 2 MB.".into());
            }
            if text.contains('\0') || text.lines().count() > 10001 {
                return Err(format!("{file}: use UTF-8 text with at most 10,001 lines."));
            }
            if *ext == "csv" {
                check_csv(text).map_err(|e| format!("{file}: {e}"))?;
            }
            let parsed =
                parse(ext, text).map_err(|e| format!("{file}: {e}. Check the format example."))?;
            if rows.len() + parsed.len() > 2000 {
                return Err("Split this batch into groups of up to 2,000 tickets.".into());
            }
            for (j, mut row) in parsed.into_iter().enumerate() {
                let at = format!("{file}, record {}", j + 1);
                row.retain(|key, _| {
                    matches!(key.as_str(), "id" | "priority" | "email" | "subject")
                });
                for key in ["id", "priority", "email", "subject"] {
                    if (triage || matches!(key, "id" | "priority"))
                        && row.get(key).is_none_or(String::is_empty)
                    {
                        return Err(format!("{at}: add a nonempty {key} field."));
                    }
                }
                let id = &row["id"];
                if id.len() > 80
                    || !id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
                {
                    return Err(format!("{at}: use up to 80 letters A–Z, digits, dots, dashes or underscores for the ID."));
                }
                if !ids.insert(id.clone()) {
                    return Err(format!(
                        "{at}: duplicate ID. Give each ticket a different ID."
                    ));
                }
                if !matches!(
                    row["priority"].to_ascii_lowercase().as_str(),
                    "high" | "normal" | "low"
                ) {
                    return Err(format!("{at}: priority must be high, normal or low."));
                }
                if triage {
                    if row["subject"].len() > 4096 {
                        return Err(format!("{at}: shorten the subject to 4,096 bytes."));
                    }
                    let reason = model.decision(&row["subject"]).1;
                    mixed.push(reason == "mixed");
                    reasons.push(reason);
                    if preview {
                        subjects.push(row["subject"].clone());
                    }
                }
                rows.push(row);
            }
        }
        let batch = if triage {
            run(include_str!("../examples/triage.flow"), rows, Some(&model))?
        } else {
            run(include_str!("../examples/audit.flow"), rows, None)?
        };
        self.serial += 1;
        let id = self.serial.to_string();
        let mut body = json!({"rows":batch.rows,"mixed":mixed,"id":id,"labels":model.labels,"reasons":reasons});
        if preview {
            body["subjects"] = json!(subjects);
        }
        self.current = Some((id, batch, model.labels));
        Ok(body.to_string().into_bytes())
    }
    pub fn export(&self, data: &Value) -> Result<Vec<u8>, String> {
        let (id, batch, labels) = self.current.as_ref().ok_or("Run the workflow again.")?;
        if data["id"].as_str() != Some(id) {
            return Err("This batch changed. Run it again.".into());
        }
        let mut rows = batch.rows.clone();
        if rows[0].contains_key("queue") {
            let edits = data["queues"].as_array().ok_or("Missing queue choices.")?;
            if edits.len() != rows.len() {
                return Err("Review the whole batch.".into());
            }
            for (row, label) in rows.iter_mut().zip(edits) {
                let q = label.as_str().ok_or("Select a queue.")?;
                if q != "review" && !labels.contains(q) {
                    return Err("Invalid queue.".into());
                }
                row.insert("queue".into(), q.into());
            }
        }
        super::render(
            &Batch {
                rows,
                formats: BTreeSet::new(),
            },
            data["format"].as_str().unwrap_or(""),
        )
    }
    pub fn clear(&mut self) {
        self.current = None;
    }
}

#[test]
fn test_desk() {
    let mut d = Desk::default();
    let sample = json!({"mode":"triage","sample":true});
    let result: Value = serde_json::from_slice(&d.process(&sample).unwrap()).unwrap();
    assert_eq!(result["mixed"][4], true);
    assert_eq!(result["rows"][4]["queue"], "review");
    assert!(!result.to_string().contains("example.invalid"));
    let request = json!({"id":"1","queues":vec!["billing";8],"format":"json"});
    assert!(d.export(&request).is_ok());
    d.clear();
    assert!(d.export(&request).is_err());
    assert!(check_csv("a,b\n1,\"2").is_err());
}
