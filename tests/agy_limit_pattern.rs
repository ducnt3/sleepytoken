use std::process::Command;

fn run_agy(reply: &str) -> String {
    let root = tempfile::tempdir().unwrap();
    let config = root.path().join("config.toml");
    let echo = format!("echo '{reply}'");
    std::fs::write(
        &config,
        format!("[agents.agy]\ncommand = [\"sh\", \"-c\", \"{echo}\", \"{{prompt}}\"]\n"),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_sleepytoken"))
        .env("NO_COLOR", "1")
        .env("SLEEPYTOKEN_NO_NOTIFY", "1")
        .env("HOME", root.path())
        .env("SLEEPYTOKEN_HOME", root.path())
        .arg("--config")
        .arg(&config)
        .args(["run", "--agents", "agy", "--for", "3m", "--out"])
        .arg(root.path().join("out"))
        .arg("Stop idle uploads")
        .output()
        .unwrap();
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn agy_reply_mentioning_a_five_hour_limit_is_not_a_limit_hit() {
    let text = run_agy("Uploads now stop after a 5-hour limit of inactivity. Tests pass.");
    assert!(!text.contains("hit its limit"), "{text}");
}

#[test]
fn agy_five_hour_limit_reached_is_still_a_limit_hit() {
    let text = run_agy("5-hour limit reached");
    assert!(text.contains("hit its limit"), "{text}");
}
