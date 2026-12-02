use std::fs;
use std::path::Path;
use std::process::Command;

fn cmd() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fake-yt-dlp"));
    command.env_remove("FAKE_YTDLP_SCENARIO");
    command.env_remove("FAKE_YTDLP_ARGS_LOG");
    command
}

fn write_fixture(
    root: &Path,
    mode: &str,
    stdout: &str,
    stderr: &str,
    exit_code: &str,
    delay: Option<&str>,
) {
    let dir = root.join(mode);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("stdout.txt"), stdout).unwrap();
    fs::write(dir.join("stderr.txt"), stderr).unwrap();
    fs::write(dir.join("exit_code"), exit_code).unwrap();
    if let Some(delay) = delay {
        fs::write(dir.join("line_delay_ms"), delay).unwrap();
    }
}

#[test]
fn version_mode_replays_stdout_and_exit_code() {
    let tmp = tempfile::tempdir().unwrap();
    write_fixture(tmp.path(), "version", "2026.11.01\n", "", "0", None);
    let output = cmd()
        .env("FAKE_YTDLP_SCENARIO", tmp.path())
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"2026.11.01\n");
}

#[test]
fn sidecar_scenario_is_used_when_env_unset() {
    let tmp = tempfile::tempdir().unwrap();
    let scenario_dir = tmp.path().join("scenario");
    fs::create_dir_all(&scenario_dir).unwrap();
    write_fixture(&scenario_dir, "version", "2026.11.01\n", "", "0", None);

    // Copy the binary under a different name next to a sidecar file; on unix
    // fs::copy preserves the exec bit, and keeping EXE_SUFFIX keeps it runnable on Windows.
    let exe_path = tmp
        .path()
        .join(format!("yt-dlp{}", std::env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_fake-yt-dlp"), &exe_path).unwrap();

    // Sidecar name is the full file name (incl. any extension) plus ".scenario".
    let mut sidecar_name = exe_path.file_name().unwrap().to_os_string();
    sidecar_name.push(".scenario");
    let sidecar_path = tmp.path().join(sidecar_name);
    fs::write(&sidecar_path, format!("{}\n", scenario_dir.display())).unwrap();

    let output = Command::new(&exe_path)
        .env_remove("FAKE_YTDLP_SCENARIO")
        .env_remove("FAKE_YTDLP_ARGS_LOG")
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"2026.11.01\n");
}

#[test]
fn metadata_mode_replays_stderr_and_failure_code() {
    let tmp = tempfile::tempdir().unwrap();
    write_fixture(
        tmp.path(),
        "metadata",
        "",
        "ERROR: Private video\n",
        "1\n",
        None,
    );
    let output = cmd()
        .env("FAKE_YTDLP_SCENARIO", tmp.path())
        .args(["-J", "https://youtu.be/abc"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stderr, b"ERROR: Private video\n");
}

#[test]
fn download_mode_replays_lines_in_order_with_delay() {
    let tmp = tempfile::tempdir().unwrap();
    write_fixture(tmp.path(), "download", "a\nb\nc\n", "", "0", Some("1"));
    let output = cmd()
        .env("FAKE_YTDLP_SCENARIO", tmp.path())
        .args(["-f", "best", "https://youtu.be/abc"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"a\nb\nc\n");
}

#[test]
fn missing_scenario_env_fails_loudly() {
    let output = cmd().arg("--version").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("FAKE_YTDLP_SCENARIO"));
}

#[test]
fn missing_fixture_file_fails_loudly() {
    let tmp = tempfile::tempdir().unwrap();
    let output = cmd()
        .env("FAKE_YTDLP_SCENARIO", tmp.path())
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("stdout.txt"));
}

#[test]
fn args_are_logged_as_json_lines() {
    let tmp = tempfile::tempdir().unwrap();
    write_fixture(tmp.path(), "version", "", "", "0", None);
    write_fixture(tmp.path(), "metadata", "", "", "0", None);
    let log_path = tmp.path().join("args.log");
    cmd()
        .env("FAKE_YTDLP_SCENARIO", tmp.path())
        .env("FAKE_YTDLP_ARGS_LOG", &log_path)
        .arg("--version")
        .output()
        .unwrap();
    cmd()
        .env("FAKE_YTDLP_SCENARIO", tmp.path())
        .env("FAKE_YTDLP_ARGS_LOG", &log_path)
        .args(["-J", "x"])
        .output()
        .unwrap();
    let logged = fs::read_to_string(&log_path).unwrap();
    assert_eq!(logged, "[\"--version\"]\n[\"-J\",\"x\"]\n");
}
