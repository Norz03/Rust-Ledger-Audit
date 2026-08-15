mod logic;

fn main() {
    println!("Processing /app/inbox/ledger.csv...");
    // Simulate reading the CSV line by line
    let cases = vec![
        ("ModusTollens", "A->B", "~A", "~B"),
        ("DisjunctiveSyllogism", "A|B", "A", "B"),
    ];
    
    for (rule, p1, p2, concl) in cases {
        match logic::verify_step(rule, p1, p2, concl) {
            Ok(_) => println!("ACCEPTED: {} derivation valid.", rule),
            Err(e) => println!("{}", e),
        }
    }
}