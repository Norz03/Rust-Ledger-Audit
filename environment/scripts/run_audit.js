const { execSync } = require('child_process');
const fs = require('fs');

try {
    const output = execSync('cargo run --quiet', { encoding: 'utf-8' }).trim();
    const snapshot = fs.readFileSync('snapshots/audit_output.txt', 'utf-8').trim();
    
    if (output === snapshot) {
        console.log("Snapshots match perfectly!");
        process.exit(0);
    } else {
        console.error("Mismatch!\nExpected:\n" + snapshot + "\n\nGot:\n" + output);
        process.exit(1);
    }
} catch (e) {
    console.error("Test execution failed.", e.message);
    process.exit(1);
}