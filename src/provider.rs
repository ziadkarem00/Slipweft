use std::collections::{BTreeMap, BTreeSet};

pub trait Provider {
    fn classify(&self, text: &str) -> String;
}

pub struct Mock;
impl Provider for Mock {
    fn classify(&self, _: &str) -> String {
        "mock".into()
    }
}

#[derive(Default)]
pub struct Bayes {
    vocab: BTreeSet<String>,
    counts: BTreeMap<String, BTreeMap<String, usize>>,
}

fn tokens(s: &str) -> impl Iterator<Item = String> + '_ {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
}

impl Bayes {
    pub fn mixed(&self, text: &str) -> bool {
        self.counts
            .values()
            .filter(|counts| tokens(text).any(|t| counts.contains_key(&t)))
            .take(2)
            .count()
            > 1
    }
    pub fn teach(&mut self, label: &str, text: &str) {
        let counts = self.counts.entry(label.into()).or_default();
        for token in tokens(text) {
            self.vocab.insert(token.clone());
            *counts.entry(token).or_default() += 1;
        }
    }
}

impl Provider for Bayes {
    fn classify(&self, text: &str) -> String {
        let known: Vec<_> = tokens(text).filter(|t| self.vocab.contains(t)).collect();
        let mut best = f64::NEG_INFINITY;
        let mut result = "review";
        for (label, counts) in &self.counts {
            let denominator = (counts.values().sum::<usize>() + self.vocab.len()) as f64;
            let score = known
                .iter()
                .map(|t| ((1 + counts.get(t).copied().unwrap_or(0)) as f64 / denominator).ln())
                .sum::<f64>();
            if (score - best).abs() < 1e-10 {
                result = "review";
            } else if score > best {
                best = score;
                result = label;
            }
        }
        result.into()
    }
}

#[test]
fn unknown_and_tied_go_to_review() {
    let mut p = Bayes::default();
    p.teach("accounts", "help password");
    p.teach("payments", "help invoice");
    assert_eq!(p.classify("help"), "review");
    assert_eq!(p.classify("unknown"), "review");
    assert_eq!(p.classify("PASSWORD!"), "accounts");
}
