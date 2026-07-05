use std::fs;
use std::io::Write;
use std::path::PathBuf;

use assert_cmd::Command;
use predicates::prelude::*;

/// A file under the system temp dir that's removed when it goes out of scope.
struct TempFile {
    path: PathBuf,
}

impl TempFile {
    fn with_contents(name: &str, contents: &str) -> Self {
        let mut path = std::env::temp_dir();
        path.push(format!("rustchef_test_{}_{name}.txt", std::process::id()));
        let mut file = fs::File::create(&path).expect("create temp file");
        file.write_all(contents.as_bytes())
            .expect("write temp file");
        Self { path }
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[test]
fn stdin_input_produces_correct_output() {
    Command::cargo_bin("rustchef")
        .unwrap()
        .arg("base64")
        .write_stdin("hello")
        .assert()
        .success()
        .stdout(predicate::str::contains("aGVsbG8="));
}

#[test]
fn file_input_produces_correct_output() {
    let file = TempFile::with_contents("file_input", "hello");

    Command::cargo_bin("rustchef")
        .unwrap()
        .arg("--file")
        .arg(&file.path)
        .arg("base64")
        .assert()
        .success()
        .stdout(predicate::str::contains("aGVsbG8="));
}

#[test]
fn invalid_input_exits_with_code_1_and_prints_error_to_stderr() {
    Command::cargo_bin("rustchef")
        .unwrap()
        .args(["not-valid-base64!!", "base64", "--decode"])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("error:"))
        .stdout(predicate::str::is_empty());
}

#[test]
fn help_lists_subcommands() {
    Command::cargo_bin("rustchef")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("base64"))
        .stdout(predicate::str::contains("hash"))
        .stdout(predicate::str::contains("xor"))
        .stdout(predicate::str::contains("rot13"))
        .stdout(predicate::str::contains("extract-ip"))
        .stdout(predicate::str::contains("extract-email"))
        .stdout(predicate::str::contains("extract-url"))
        .stdout(predicate::str::contains("stats"))
        .stdout(predicate::str::contains("entropy"));
}
