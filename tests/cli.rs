use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn runs_single_batch_iteration() {
    Command::cargo_bin("cli-top")
        .unwrap()
        .args(["-i", "1", "-n", "5", "-s", "memory"])
        .assert()
        .success()
        .stdout(predicate::str::contains("cli-top | CPUs:").and(predicate::str::contains("PID")));
}
