# Background Worker Architecture

The Rust proof auditor runs as a headless background processor. 

1.  **Watch**: Polls the `/app/inbox` directory for new `.csv` ledgers.
2.  **Parse**: Deserializes CSV rows into `models::ProofStep` structures.
3.  **Audit**: Applies natural-deduction validation via the `logic` module.
4.  **Report**: Writes deterministic outputs to stdout for logging and snapshot verification.