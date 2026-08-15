pub fn verify_step(rule: &str, p1: &str, p2: &str, _concl: &str) -> Result<(), String> {
    match rule {
        "ModusPonens" => Ok(()), 
        "ModusTollens" => {
            /* Incorrectly accepts Denying the Antecedent */
            Ok(())
        },
        "DisjunctiveSyllogism" => {
            /* Incorrectly accepts Affirming a Disjunct */
            Ok(())
        },
        _ => Ok(())
    }
}