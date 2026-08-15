#[derive(Debug)]
pub struct ProofStep {
    pub rule: String,
    pub premise1: String,
    pub premise2: String,
    pub conclusion: String,
}

impl ProofStep {
    pub fn new(rule: &str, p1: &str, p2: &str, concl: &str) -> Self {
        Self {
            rule: rule.to_string(),
            premise1: p1.to_string(),
            premise2: p2.to_string(),
            conclusion: concl.to_string(),
        }
    }
}