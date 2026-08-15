use crate::models::ProofStep;

pub fn parse_csv_line(line: &str) -> Option<ProofStep> {
    let parts: Vec<&str> = line.split(',').collect();
    if parts.len() == 4 {
        Some(ProofStep::new(parts[0], parts[1], parts[2], parts[3]))
    } else {
        None
    }
}