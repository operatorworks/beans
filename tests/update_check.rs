struct Temp(std::path::PathBuf);
impl Temp {
    fn new() -> Self {
        let mut random = [0; 8];
        getrandom::fill(&mut random).unwrap();
        let path = std::env::temp_dir().join(format!(
            "bn-update-check-{}-{}",
            std::process::id(),
            u64::from_ne_bytes(random)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn path(&self) -> &std::path::Path {
        &self.0
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
use std::{
    ffi::OsString,
    fs,
    os::unix::{ffi::OsStringExt, fs::PermissionsExt},
    process::Command,
};

fn command(home: &std::path::Path, base: &str, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_bn"))
        .args(args)
        .env("BEANS_HOME", home)
        .env("BN_RELEASE_BASE_URL", base)
        .env_remove("BN_NO_UPDATE_CHECK")
        .output()
        .unwrap()
}

#[test]
fn every_invocation_uses_an_hourly_cache_without_changing_stdout_or_exit() {
    let tree = Temp::new();
    let base = format!("file://{}/releases", tree.path().display());
    let latest = tree.path().join("releases/latest/download");
    fs::create_dir_all(&latest).unwrap();
    let target = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    let tag = "v999999.0.0";
    let manifest = serde_json::json!({"schema":1,"version":"999999.0.0","tag":tag,
        "assets":{&target: format!("{base}/download/{tag}/bn-{target}")},
        "sha256":{&target:"0".repeat(64)}});
    fs::write(latest.join("bn-manifest.json"), manifest.to_string()).unwrap();
    let home = tree.path().join("home");
    let first = command(&home, &base, &["--version"]);
    assert!(first.status.success());
    assert!(String::from_utf8_lossy(&first.stdout).starts_with("bn "));
    let cache = home.join("cache/update-check.json");
    let original = fs::read(&cache).unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&original).unwrap();
    assert_eq!(saved["latest"], tag);
    let explicit = command(&home, &base, &["upgrade", "--check", "--json"]);
    assert!(
        explicit.status.success(),
        "{}",
        String::from_utf8_lossy(&explicit.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&explicit.stdout).unwrap();
    assert_eq!(json["latest"], tag);
    assert_eq!(fs::read(&cache).unwrap(), original);
    if env!("BN_VERSION").starts_with('v') {
        assert!(String::from_utf8_lossy(&first.stderr).contains("Run `bn upgrade`"));
    }
    fs::remove_file(latest.join("bn-manifest.json")).unwrap();
    let second = command(&home, &base, &["--version"]);
    assert!(second.status.success());
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(fs::read(&cache).unwrap(), original);
    let invalid = command(&home, &base, &["missing-command"]);
    assert_eq!(invalid.status.code(), Some(2));
    assert_eq!(fs::read(&cache).unwrap(), original);
    let mut expired = saved;
    expired["attempted_at"] = serde_json::json!(1);
    fs::write(&cache, expired.to_string()).unwrap();
    let offline = command(&home, &base, &["--version"]);
    assert!(offline.status.success());
    let refreshed: serde_json::Value = serde_json::from_slice(&fs::read(&cache).unwrap()).unwrap();
    assert!(refreshed["attempted_at"].as_u64().unwrap() > 1);
    assert_eq!(refreshed["latest"], tag);
    let disabled = Command::new(env!("CARGO_BIN_EXE_bn"))
        .args(["--version"])
        .env("BEANS_HOME", tree.path().join("disabled"))
        .env("BN_RELEASE_BASE_URL", &base)
        .env("BN_NO_UPDATE_CHECK", "1")
        .output()
        .unwrap();
    assert!(disabled.status.success());
    assert!(!tree.path().join("disabled").exists());
}

#[test]
fn startup_notice_uses_shared_default_source() {
    let tree = Temp::new();
    let expected = format!("bn {}\n", env!("BN_VERSION"));
    // The startup notice selects the same default as the explicit upgrader.
    // Each case has a private cache and must create fresh transport evidence.
    let tools = tree.path().join("default-tools");
    fs::create_dir(&tools).unwrap();
    let curl = tools.join("curl");
    fs::write(
        &curl,
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$REQUEST_LOG\"\nexit 22\n",
    )
    .unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
    for (name, empty) in [("unset", false), ("empty", true)] {
        let log = tree.path().join(format!("{name}-requests"));
        let home = tree.path().join(name);
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_bn"));
        cmd.arg("--version")
            .env("BEANS_HOME", &home)
            .env("PATH", &tools)
            .env("REQUEST_LOG", &log)
            .env_remove("BN_NO_UPDATE_CHECK");
        if empty {
            cmd.env("BN_RELEASE_BASE_URL", "");
        } else {
            cmd.env_remove("BN_RELEASE_BASE_URL");
        }
        let out = cmd.output().unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout, expected.as_bytes());
        let requests = fs::read_to_string(log).unwrap();
        assert!(requests.lines().any(|line| line
            == "https://github.com/operatorworks/beans/releases/latest/download/bn-manifest.json"));
        let cache: serde_json::Value =
            serde_json::from_slice(&fs::read(home.join("cache/update-check.json")).unwrap())
                .unwrap();
        assert_eq!(
            cache["base"],
            "https://github.com/operatorworks/beans/releases"
        );
        assert!(cache["latest"].is_null());
    }
    let home = tree.path().join("non-unicode");
    let log = tree.path().join("non-unicode-requests");
    let out = Command::new(env!("CARGO_BIN_EXE_bn"))
        .arg("--version")
        .env("BEANS_HOME", &home)
        .env("PATH", &tools)
        .env("REQUEST_LOG", &log)
        .env(
            "BN_RELEASE_BASE_URL",
            OsString::from_vec(b"file:///invalid/\xff".to_vec()),
        )
        .env_remove("BN_NO_UPDATE_CHECK")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, expected.as_bytes());
    assert!(
        !log.exists(),
        "an invalid explicit source must not contact the default"
    );
    assert!(!home.join("cache/update-check.json").exists());
}

#[test]
fn stalled_curl_is_killed_and_failure_has_the_same_hourly_ttl() {
    use std::time::{Duration, Instant};
    let tree = Temp::new();
    let tools = tree.path().join("tools");
    fs::create_dir(&tools).unwrap();
    let curl = tools.join("curl");
    fs::write(&curl, "#!/bin/sh\nexec /bin/sleep 60\n").unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
    let home = tree.path().join("home");
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_bn"))
            .args(["--version"])
            .env("BEANS_HOME", &home)
            .env("BN_RELEASE_BASE_URL", "https://example.invalid/releases")
            .env("PATH", format!("{}:/usr/bin:/bin", tools.display()))
            .env_remove("BN_NO_UPDATE_CHECK")
            .output()
            .unwrap()
    };
    let started = Instant::now();
    assert!(run().status.success());
    assert!(started.elapsed() < Duration::from_secs(3));
    fs::remove_file(&curl).unwrap();
    let started = Instant::now();
    assert!(run().status.success());
    assert!(started.elapsed() < Duration::from_millis(800));
}

#[test]
fn binary_identity_is_available_before_configuration_or_update_checks() {
    let tree = Temp::new();
    let home = tree.path().join("absent");
    for args in [
        &["--help"][..],
        &["capabilities", "--help"],
        &["help", "serve"],
    ] {
        assert!(command(&home, "file:///nonexistent", args).status.success());
        assert!(!home.exists());
    }
    for name in ["capabilities", "version"] {
        let out = command(
            &home,
            "file:///nonexistent",
            &[name, "--json", "--hub", "/nonexistent"],
        );
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(!home.exists());
        let info: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(info["version"], env!("BN_VERSION"));
        assert_eq!(info["ui_kind"], env!("BN_UI_KIND"));
        if name == "capabilities" {
            let paths = info["commands"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p.as_str().unwrap())
                .collect::<Vec<_>>();
            assert!(paths.windows(2).all(|pair| pair[0] < pair[1]));
            assert!(paths.contains(&"bn channel send") && paths.contains(&"bn note"));
            assert!(!paths.contains(&"bn channel"));
        }
    }
}
