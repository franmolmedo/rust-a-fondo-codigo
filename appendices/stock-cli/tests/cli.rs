use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use clap::CommandFactory;
use stock_cli::cli::Cli;

fn fixture(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "fixtures", name]
        .iter()
        .collect();
    path.into_os_string().into_string().unwrap()
}

fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_stock"));
    command.env_remove("STOCK_CONFIG");
    command
}

fn stock(args: &[&str]) -> Output {
    command().args(args).output().unwrap()
}

fn stderr(output: &Output) -> &str {
    std::str::from_utf8(&output.stderr).unwrap()
}

#[test]
fn argument_definition_is_consistent() {
    Cli::command().debug_assert();
}

#[test]
fn summary_defaults_to_text() {
    let output = stock(&["summary", &fixture("inventory.csv")]);
    assert!(output.status.success());
    assert_eq!(output.stdout, b"adaptador,4\ncable,7\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn flags_override_the_file_and_the_file_overrides_defaults() {
    let input = fixture("inventory.csv");
    let config = fixture("stock.toml");
    let from_file = stock(&["low", &input, "--config", &config]);
    assert_eq!(
        from_file.stdout,
        b"{\"items\":[{\"name\":\"adaptador\",\"quantity\":4}]}\n"
    );
    let from_flags = stock(&[
        "--config", &config, "low", &input, "--below", "8", "--format", "text",
    ]);
    assert_eq!(from_flags.stdout, b"adaptador,4\ncable,7\n");
    let from_defaults = stock(&["low", &input]);
    assert_eq!(from_defaults.stdout, b"adaptador,4\n");
}

#[test]
fn a_flag_wins_over_the_environment() {
    let input = fixture("inventory.csv");
    let from_environment = command()
        .env("STOCK_CONFIG", fixture("stock.toml"))
        .args(["summary", &input])
        .output()
        .unwrap();
    assert!(from_environment.stdout.starts_with(b"{"));
    let from_flag = command()
        .env("STOCK_CONFIG", fixture("missing.toml"))
        .args(["summary", &input, "--config", &fixture("stock.toml")])
        .output()
        .unwrap();
    assert!(from_flag.stdout.starts_with(b"{"));
}

#[test]
fn dash_reads_standard_input() {
    let mut child = command()
        .args(["summary", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"tornillo,3")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"tornillo,3\n");
}

#[test]
fn import_errors_name_the_file_and_leave_stdout_empty() {
    let output = stock(&["summary", &fixture("invalid.csv"), "--format", "json"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(stderr(&output).contains("invalid.csv: line 2"));
}

#[test]
fn check_reports_every_invalid_file() {
    let output = stock(&[
        "check",
        &fixture("invalid.csv"),
        &fixture("inventory.csv"),
        &fixture("missing.csv"),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let message = stderr(&output);
    assert!(message.contains("invalid.csv"));
    assert!(message.contains("missing.csv"));
    assert!(message.contains("2 of 3 inputs failed"));
}

#[test]
fn invocation_errors_use_status_two() {
    let input = fixture("inventory.csv");
    for args in [
        &["summary"][..],
        &["check"],
        &["sumary", &input],
        &["low", &input, "--below", "0"],
        &["summary", &input, "--format", "xml"],
    ] {
        let output = stock(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
    }
    let help = stock(&["--help"]);
    assert!(help.status.success());
    assert!(help.stderr.is_empty());
}

#[test]
fn a_misspelled_setting_is_not_ignored() {
    let path = std::env::temp_dir().join(format!("stock-config-{}.toml", std::process::id()));
    std::fs::write(&path, "low_stok = 9\n").unwrap();
    let output = command()
        .args(["summary", &fixture("inventory.csv"), "--config"])
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("low_stok"));
}
