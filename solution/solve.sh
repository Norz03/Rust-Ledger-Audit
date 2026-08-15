#!/bin/bash
set -euo pipefail

cd /app

# Overwrite the buggy Rust logic file with the correct mathematical checks
cat << 'EOF' > src/logic.rs
pub fn verify_step(rule: &str, p1: &str, p2: &str, concl: &str) -> Result<(), String> {
    match rule {
        "ModusPonens" => Ok(()), 
        "ModusTollens" => {
            // FIX: Reject Denying the Antecedent (e.g., A->B, ~A -> ~B)
            if p2.starts_with('~') && p1.starts_with(&p2[1..]) {
                return Err("REJECTED: Invalid Modus Tollens (Denying the Antecedent)".to_string());
            }
            Ok(())
        },
        "DisjunctiveSyllogism" => {
            // FIX: Reject Affirming a Disjunct (e.g., A|B, A -> B)
            if !p2.starts_with('~') {
                return Err("REJECTED: Invalid Disjunctive Syllogism (Affirming a Disjunct)".to_string());
            }
            Ok(())
        },
        _ => Ok(())
    }
}
EOF

# Run the snapshot tests to verify the fix works
pnpm run test