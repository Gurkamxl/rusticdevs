use assert_cmd::Command;
use predicates::prelude::*;
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_basic_search() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = NamedTempFile::new()?;
    writeln!(file, "apple\nbanana\ncherry")?;

    let mut cmd = Command::cargo_bin("rfzf")?;
    cmd.pipe_stdin(file)?
        .assert()
        .success();

    Ok(())
}

#[test]
fn test_no_input() {
    let mut cmd = Command::cargo_bin("rfzf")?;
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("No input provided"));
}
