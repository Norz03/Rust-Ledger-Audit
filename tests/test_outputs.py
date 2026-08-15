"""Verification suite for the Rust Proof Ledger task."""
import subprocess
from pathlib import Path

def test_rust_worker_snapshot_match():
    """Verify that the Rust worker logic fixes perfectly match the pnpm snapshot test."""
    
    # Run the offline pnpm test script which executes cargo and checks the snapshot
    result = subprocess.run(
        ["pnpm", "run", "test"],
        cwd="/app",
        capture_output=True,
        text=True
    )
    
    # If the logic is fixed, the JS snapshot script will exit 0
    assert result.returncode == 0, f"Snapshot test failed. Output:\n{result.stdout}\n{result.stderr}"
    assert "Snapshots match perfectly!" in result.stdout, "Missing confirmation string from snapshot tester."