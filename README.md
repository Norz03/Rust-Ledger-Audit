# Rust Proof Audit Worker

## Overview
This repository contains a Rust-based proof audit worker that runs as a background processor. It actively scans the `/app/inbox` directory for proof-ledger CSV files, validates each line as a natural-deduction certificate, and prints a deterministic audit summary to the terminal.

## The Bug
The current logic implementation located in `/app/src/logic.rs` contains mathematical logic errors. 
* It incorrectly accepts two invalid propositional-logic derivations from the CSV ledger:
    * It accepts **"Denying the Antecedent"** as a valid Modus Tollens.
    * It accepts **"Affirming a Disjunct"** as a valid Disjunctive Syllogism.
* It omits one required rejection reason in its final terminal report.

## Objective
Your task is to fix the natural-deduction rule checks in the Rust codebase. 
* Update the logic so it properly identifies the invalid derivations.
* Ensure the missing rejection reason is correctly formatted and outputted in the audit report.

⚠️ **Important Constraint:** Do **NOT** modify the CSV fixtures in `/app/inbox` or the golden snapshot files in `/app/snapshots`.

## Testing and Verification
We use offline `pnpm` snapshot testing to verify the worker's output. Your final verified Rust binary output must perfectly match the deterministic golden snapshot to pass.

To test your changes:
1. Navigate to the `/app` directory.
2. Run the offline test script defined in `/app/package.json` by executing:
   ```bash
   pnpm run test