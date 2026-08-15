# Natural Deduction Rule Checks

This module verifies natural deduction proofs from the ledger. 

Current focus rules:
*   **Modus Ponens (MP)**: Given `A -> B` and `A`, infer `B`.
*   **Modus Tollens (MT)**: Given `A -> B` and `~B`, infer `~A`. 
    *   *Constraint*: Must reject Denying the Antecedent.
*   **Disjunctive Syllogism (DS)**: Given `A | B` and `~A`, infer `B`.
    *   *Constraint*: Must reject Affirming a Disjunct.