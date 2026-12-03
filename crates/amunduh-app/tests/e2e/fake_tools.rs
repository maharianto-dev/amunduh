//! Temporary search PATHs with the fake binary standing in for yt-dlp and ffmpeg.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::sync::OnceLock;

use amunduh_app::ToolEnv;
use amunduh_core::store::Store;
use tempfile::TempDir;

static FAKE: OnceLock<PathBuf> = OnceLock::new();

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
    }
}

/// Builds the fake once per test run and returns its path.
fn fake_binary() -> &'static Path {
    FAKE.get_or_init(|| {
        let status = Command::new(env!("CARGO"))
            .args(["build", "-p", "amunduh-fake-ytdlp"])
            .status()
            .expect("running cargo build for the fake");
        assert!(status.success(), "building amunduh-fake-ytdlp failed");
        target_dir()
            .join("debug")
            .join(format!("fake-yt-dlp{}", std::env::consts::EXE_SUFFIX))
    })
}

/// A temp dir with `bin/` (the search path) and `scenarios/`.
pub(crate) struct FakeTools {
    root: TempDir,
}

impl FakeTools {
    pub(crate) fn new() -> Self {
        let root = tempfile::Builder::new()
            .prefix("e2e-tools-")
            // Inside the target dir so hard links to the fake binary stay on one filesystem.
            .tempdir_in(target_dir())
            .expect("creating a temp dir in the target dir");
        fs::create_dir_all(root.path().join("bin")).unwrap();
        fs::create_dir_all(root.path().join("scenarios")).unwrap();
        Self { root }
    }

    /// Adds a fake Tool named `name` (e.g. "yt-dlp") whose version flag prints `version` and exits 0.
    pub(crate) fn with_tool(self, name: &str, version: &str) -> Self {
        self.add_tool(name, version);
        self
    }

    /// Adds a fake Tool named `name` (e.g. "yt-dlp") whose version flag prints `version` and exits 0.
    pub(crate) fn add_tool(&self, name: &str, version: &str) {
        let stdout = format!("{version}\n");
        self.install(&self.root.path().join("bin"), name, name, &stdout, "", "0");
    }

    /// Adds a broken Tool named `name`: the exe goes in `root/broken/` (NOT on the search path) and its scenario fails with exit code 1.
    pub(crate) fn broken_tool(&self, name: &str) -> PathBuf {
        self.install(
            &self.root.path().join("broken"),
            name,
            &format!("{name}-broken"),
            "",
            "boom: not a real tool\n",
            "1",
        )
    }

    /// The path where `add_tool`/`with_tool` install the exe for `name`.
    pub(crate) fn bin_path(&self, name: &str) -> PathBuf {
        self.root
            .path()
            .join("bin")
            .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
    }

    /// A ToolEnv that searches only our `bin/`, with no Store and a picker that always cancels.
    pub(crate) fn env(&self) -> ToolEnv {
        let bin = self.root.path().join("bin");
        ToolEnv::new(None, OsString::from(bin), Rc::new(|_| None))
    }

    /// Like `env`, but the picker always returns `picked`.
    pub(crate) fn env_picking(&self, picked: PathBuf) -> ToolEnv {
        let bin = self.root.path().join("bin");
        ToolEnv::new(
            None,
            OsString::from(bin),
            Rc::new(move |_| Some(picked.clone())),
        )
    }

    /// A working fake installed in `root/spare/` (NOT on the search path).
    pub(crate) fn spare_tool(&self, name: &str, version: &str) -> PathBuf {
        self.install(
            &self.root.path().join("spare"),
            name,
            &format!("{name}-spare"),
            &format!("{version}\n"),
            "",
            "0",
        )
    }

    /// Like `env`, but backed by the Store at `root/db.sqlite`; the picker always returns `picked`.
    pub(crate) fn env_with_store(&self, store: Rc<Store>, picked: Option<PathBuf>) -> ToolEnv {
        let bin = self.root.path().join("bin");
        ToolEnv::new(
            Some(store),
            OsString::from(bin),
            Rc::new(move |_| picked.clone()),
        )
    }

    /// Opens `root/db.sqlite`; each call opens a new connection to the same file.
    pub(crate) fn store(&self) -> Rc<Store> {
        Rc::new(
            Store::open(self.root.path().join("db.sqlite").as_path())
                .expect("opening the e2e store"),
        )
    }

    /// Hard links the fake binary into `dir` as `<name><EXE_SUFFIX>` with a scenario under `scenarios/<scenario>/version/`.
    fn install(
        &self,
        dir: &Path,
        name: &str,
        scenario: &str,
        stdout: &str,
        stderr: &str,
        exit_code: &str,
    ) -> PathBuf {
        let scenario_root = self.root.path().join("scenarios").join(scenario);
        let version_dir = scenario_root.join("version");
        fs::create_dir_all(&version_dir).unwrap();
        fs::write(version_dir.join("stdout.txt"), stdout).unwrap();
        fs::write(version_dir.join("stderr.txt"), stderr).unwrap();
        fs::write(version_dir.join("exit_code"), exit_code).unwrap();

        // Hard link, never copy: writing an executable while other test threads may fork is ETXTBSY.
        let exe_name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
        fs::create_dir_all(dir).unwrap();
        let bin = dir.join(&exe_name);
        fs::hard_link(fake_binary(), &bin).unwrap();
        // Sidecar next to the executable: `<exe file name>.scenario` holding the scenario dir.
        fs::write(
            dir.join(format!("{exe_name}.scenario")),
            scenario_root.to_string_lossy().into_owned(),
        )
        .unwrap();

        bin
    }

    /// Sets what the fake `name` (installed with `with_tool`/`add_tool`) replays for `-J`.
    pub(crate) fn with_metadata(
        self,
        name: &str,
        stdout: &str,
        stderr: &str,
        exit_code: &str,
    ) -> Self {
        let metadata_dir = self
            .root
            .path()
            .join("scenarios")
            .join(name)
            .join("metadata");
        fs::create_dir_all(&metadata_dir).unwrap();
        fs::write(metadata_dir.join("stdout.txt"), stdout).unwrap();
        fs::write(metadata_dir.join("stderr.txt"), stderr).unwrap();
        fs::write(metadata_dir.join("exit_code"), exit_code).unwrap();
        self
    }

    /// Sets what the fake `name` replays for a download, with `delay_ms` between stdout lines.
    pub(crate) fn with_download(
        self,
        name: &str,
        stdout: &str,
        stderr: &str,
        exit_code: &str,
        delay_ms: Option<u64>,
    ) -> Self {
        self.set_download(name, stdout, stderr, exit_code, delay_ms);
        self
    }

    /// Replaces what the fake `name` replays for a download, from the next run on.
    pub(crate) fn set_download(
        &self,
        name: &str,
        stdout: &str,
        stderr: &str,
        exit_code: &str,
        delay_ms: Option<u64>,
    ) {
        let dir = self
            .root
            .path()
            .join("scenarios")
            .join(name)
            .join("download");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("stdout.txt"), stdout).unwrap();
        fs::write(dir.join("stderr.txt"), stderr).unwrap();
        fs::write(dir.join("exit_code"), exit_code).unwrap();
        let delay_path = dir.join("line_delay_ms");
        match delay_ms {
            Some(delay) => fs::write(&delay_path, delay.to_string()).unwrap(),
            None if delay_path.exists() => fs::remove_file(&delay_path).unwrap(),
            None => {}
        }
    }
}
