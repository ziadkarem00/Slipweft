use serde_json::Value;
use slipweft::provider::Provider;
use std::collections::{BTreeMap, BTreeSet};

pub const TRAIN: &str = include_str!("../examples/routing/train.csv");

fn normalize(text: &str) -> String {
    let mut s = String::new();
    for c in text.to_lowercase().chars() {
        let c = match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            'ـ' | '\u{064b}'..='\u{065f}' | '\u{0670}' => continue,
            '٠'..='٩' => char::from_digit(c as u32 - '٠' as u32, 10).unwrap(),
            _ => c,
        };
        s.push(if c.is_alphanumeric() { c } else { ' ' });
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Default)]
pub struct Router {
    pub labels: BTreeSet<String>,
    cues: BTreeMap<String, String>,
}
impl Router {
    pub fn new(config: &Value) -> Result<Self, String> {
        let mut router = Self::default();
        for row in slipweft::parse("csv", TRAIN)? {
            router.add(&row["queue"], &row["phrases"])?;
        }
        if !config.is_null() {
            let extra = config.as_array().ok_or("Check queue settings.")?;
            if extra.len() > 5 {
                return Err("Add up to five queues.".into());
            }
            for item in extra {
                let name = item["name"]
                    .as_str()
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase();
                if !(2..=24).contains(&name.len())
                    || !name.starts_with(|c: char| c.is_ascii_lowercase())
                    || !name
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                    || matches!(name.as_str(), "review" | "flag" | "all")
                    || router.labels.contains(&name)
                {
                    return Err("Use a unique queue name, 2–24 letters, digits or dashes. Start with a letter. All, flag and review are reserved.".into());
                }
                let phrases = item["phrases"].as_str().unwrap_or("");
                if phrases.len() > 600 || phrases.split('|').count() > 12 {
                    return Err("Use up to 12 phrases per queue, at most 600 bytes total.".into());
                }
                router.add(&name, phrases)?;
            }
        }
        Ok(router)
    }
    fn add(&mut self, name: &str, phrases: &str) -> Result<(), String> {
        self.labels.insert(name.into());
        for phrase in phrases.split('|') {
            let key = normalize(phrase);
            if key.chars().filter(|c| c.is_alphabetic()).count() < 2
                || key.chars().count() > 50
                || key.split_whitespace().count() > 6
            {
                return Err(
                    "Each phrase needs two letters and at most six words or 50 characters.".into(),
                );
            }
            if self.cues.insert(key, name.into()).is_some() {
                return Err(
                    "Duplicate routing phrase. Choose a distinct phrase for each rule.".into(),
                );
            }
        }
        Ok(())
    }
    pub fn decision(&self, text: &str) -> (&str, &str) {
        let norm = normalize(text);
        let words: Vec<_> = norm.split_whitespace().collect();
        let mut hit = None;
        let mut uncertain = false;
        for (i, word) in words.iter().enumerate() {
            if matches!(
                *word,
                "not"
                    | "instead"
                    | "except"
                    | "مش"
                    | "msh"
                    | "mesh"
                    | "wala"
                    | "wla"
                    | "aw"
                    | "la2"
                    | "without"
                    | "غير"
                    | "ولا"
                    | "or"
                    | "او"
            ) {
                uncertain = true;
            }
            let mut key = String::new();
            for part in words.iter().skip(i).take(6) {
                if !key.is_empty() {
                    key.push(' ');
                }
                key.push_str(part);
                if let Some(label) = self.cues.get(&key) {
                    if hit.is_some_and(|previous| previous != label.as_str()) {
                        return ("review", "mixed");
                    }
                    hit = Some(label.as_str());
                }
            }
        }
        match hit {
            None => ("review", "unknown"),
            Some(_) if uncertain => ("review", "uncertain"),
            Some(q) => (q, "matched"),
        }
    }
}
impl Provider for Router {
    fn classify(&self, text: &str) -> String {
        self.decision(text).0.into()
    }
}
#[test]
fn conservative() {
    let r = Router::new(&Value::Null).unwrap();
    assert_eq!(r.decision("الفَاتُورَة"), ("billing", "matched"));
    assert_eq!(r.decision("٣AYEZ el sh7na"), ("delivery", "matched"));
    assert_eq!(r.decision("refund و الباسورد"), ("review", "mixed"));
    assert_eq!(r.decision("not an invoice"), ("review", "uncertain"));
    assert_eq!(r.decision("myloginx"), ("review", "unknown"));
}
