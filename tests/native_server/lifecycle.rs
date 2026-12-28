use super::*;

#[test]
fn real_http_external_watcher_sse_reconnect_heartbeat_and_shutdown() {
    let f = Fixture::new();
    let s = Server::new(&f);
    let mut stream = s.events();
    f.write(
        "projects/p/docs/external.md",
        "# Externally added\n\nwatcherneedle\n",
    );
    let event = until(&mut stream, "event: reload");
    assert!(event.contains("reload"));
    assert_eq!(
        s.ok("/api/search?q=watcherneedle")[0]["title"],
        "Externally added"
    );
    drop(stream);
    let mut reconnect = s.events();
    until(&mut reconnect, "heartbeat");
    f.write(
        "projects/p/docs/external.md",
        "# Externally changed\n\nchangedneedle\n",
    );
    until(&mut reconnect, "event: reload");
    assert_eq!(
        s.ok("/api/search?q=changedneedle")[0]["title"],
        "Externally changed"
    );
    let start = Instant::now();
    s.app.shutdown.send_replace(true);
    let mut remainder = String::new();
    reconnect.read_to_string(&mut remainder).unwrap();
    assert!(start.elapsed() < Duration::from_secs(2));
}
#[test]
fn native_server_startup_failure_and_signals_close_active_sse() {
    let f = Fixture::new();
    let rejects_startup = |hub: &Path, port: &str, message: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_bn"))
            .env("BN_NO_UPDATE_CHECK", "1")
            .env_remove("BEANS_PROJECT")
            .env("BEANS_HOME", f.root.join("home"))
            .current_dir(&f.root)
            .arg("--hub")
            .arg(hub)
            .args(["serve", "--port", port, "--launch-url-file", "launch"])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(4);
        while child.try_wait().unwrap().is_none() {
            if Instant::now() >= until {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("expected startup refusal within deadline");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let output = child.wait_with_output().unwrap();
        let diagnostic = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(diagnostic.to_ascii_lowercase().contains(message));
        assert!(!diagnostic.contains("Serving "));
        assert!(!f.root.join("launch").exists());
    };
    let nested = f.hub.join("nested");
    fs::create_dir_all(nested.join(".git")).unwrap();
    assert_eq!(git(&nested, &["rev-parse", "--show-prefix"]), "nested/");
    rejects_startup(&nested, "0", "worktree root");
    let other = f.root.join("other");
    fs::create_dir(&other).unwrap();
    git(
        &f.hub,
        &["config", "core.worktree", other.to_str().unwrap()],
    );
    rejects_startup(&f.hub, "0", "worktree root");
    git(&f.hub, &["config", "--unset", "core.worktree"]);
    let occupied = TcpListener::bind("127.0.0.1:0").unwrap();
    rejects_startup(
        &f.hub,
        &occupied.local_addr().unwrap().port().to_string(),
        "address already in use",
    );
    git(&f.root, &["init", "-q"]);
    for (signal, env_project, flag, project, source) in [
        (libc::SIGINT, "q", None, "q", "environment"),
        (libc::SIGTERM, "q", Some("p"), "p", "flag"),
        (libc::SIGTERM, "", None, "", "hub_wide"),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let log = f.root.join("serve.log");
        let out = f.root.join("serve.out");
        let mut child = Command::new(env!("CARGO_BIN_EXE_bn"))
            .env("BN_NO_UPDATE_CHECK", "1")
            .env("BEANS_PROJECT", env_project)
            .args(flag.into_iter().flat_map(|p| ["--project", p]))
            .args([
                "--hub",
                f.hub.to_str().unwrap(),
                "--no-sync",
                "serve",
                "--launch-url-file",
                "launch",
                "--port",
                &address.port().to_string(),
            ])
            .env("BEANS_HOME", f.root.join("home"))
            .current_dir(&f.root)
            .stderr(fs::File::create(&log).unwrap())
            .stdout(fs::File::create(&out).unwrap())
            .spawn()
            .unwrap();
        let start = Instant::now();
        let mut stream = loop {
            if fs::read_to_string(&log)
                .unwrap()
                .contains(&format!("Serving http://{address}\n"))
                && fs::read_to_string(f.root.join("launch")).is_ok_and(|s| s.ends_with('\n'))
                && let Ok(s) = TcpStream::connect(address)
            {
                break s;
            }
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(20));
        };
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let launch = fs::read_to_string(f.root.join("launch")).unwrap();
        let token = launch.trim().split_once("#bn-token=").unwrap().1;
        let mut health = TcpStream::connect(address).unwrap();
        health
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        write!(health, "GET /api/health HTTP/1.1\r\nHost: {address}\r\nX-Bn-Token: {token}\r\nConnection: close\r\n\r\n").unwrap();
        let mut reply = String::new();
        health.read_to_string(&mut reply).unwrap();
        let (_, body) = reply.split_once("\r\n\r\n").unwrap();
        let health: Value = serde_json::from_str(body).unwrap();
        assert_eq!(health["project"], project);
        assert_eq!(health["project_source"], source);
        write!(
            stream,
            "GET /api/events HTTP/1.1\r\nHost: {address}\r\nX-Bn-Token: {token}\r\n\r\n"
        )
        .unwrap();
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert!(line.contains("200"));
        let before_upload = git(&f.hub, &["rev-parse", "HEAD"]);
        let mut upload = TcpStream::connect(address).unwrap();
        upload
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        write!(upload, "POST /api/projects/p/issues HTTP/1.1\r\nHost: {address}\r\nX-Bn-Token: {token}\r\nContent-Type: application/json\r\nContent-Length: 100\r\nExpect: 100-continue\r\n\r\n").unwrap();
        let mut pending = BufReader::new(upload);
        line.clear();
        pending.read_line(&mut line).unwrap();
        assert!(line.contains("100 Continue"));
        unsafe {
            libc::kill(child.id() as i32, signal);
        }
        let deadline = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if deadline.elapsed() > Duration::from_secs(3) {
                child.kill().unwrap();
                panic!("server did not drain SSE on signal");
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let mut response = String::new();
        pending.read_to_string(&mut response).unwrap();
        assert!(response.contains("503 Service Unavailable") && response.contains("shutting_down"));
        assert_eq!(git(&f.hub, &["rev-parse", "HEAD"]), before_upload);
        assert!(status.success());
        assert!(!f.root.join("launch").exists());
        for stream in [&log, &out] {
            assert!(!fs::read_to_string(stream).unwrap().contains(token));
        }
        let mut remaining = String::new();
        reader.read_to_string(&mut remaining).unwrap();
    }
}
#[test]
fn native_watcher_config_new_directory_burst_plan_updates_and_removal() {
    let f = Fixture::new();
    let s = Server::new(&f);
    let baseline = *s.app.reload.borrow();
    for name in ["burst-a", "burst-b", "burst-c"] {
        f.write(
            &format!("projects/p/docs/{name}.md"),
            &format!("# {name}\n"),
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(
        *s.app.reload.borrow() - baseline,
        1,
        "burst must yield one debounced index rebuild"
    );
    for name in ["burst-a", "burst-b", "burst-c"] {
        assert_eq!(s.ok(&format!("/api/search?q={name}"))[0]["title"], name);
    }
    let baseline = *s.app.reload.borrow();
    f.write(
        "projects/p/beans.toml",
        "name = \"p\"\nprefix = \"p\"\n[workflow]\nactive = [\"open\", \"blocked\"]\n",
    );
    f.write(
        "projects/p/docs/new-directory/late.md",
        "# Newly watched directory\n",
    );
    wait_reload(&s, baseline);
    assert!(
        s.ok("/api/projects")[0]["workflow"]["active"]
            .as_array()
            .unwrap()
            .contains(&json!("blocked"))
    );
    assert_eq!(
        s.ok("/api/search?q=Newly+watched")[0]["title"],
        "Newly watched directory"
    );
    let baseline = *s.app.reload.borrow();
    f.write(
        "projects/p/plans/p-plan-a3f2-add/sections/context.md",
        "# Updated context\n\nSection watcher proof.\n",
    );
    wait_reload(&s, baseline);
    assert!(
        s.ok("/api/plans/p-plan-a3f2")["sections"][0]["html"]
            .as_str()
            .unwrap()
            .contains("Section watcher proof")
    );
    let baseline = *s.app.reload.borrow();
    fs::remove_dir_all(f.hub.join("projects/p/plans/p-plan-a3f2-add")).unwrap();
    wait_reload(&s, baseline);
    assert_eq!(s.request("GET", "/api/plans/p-plan-a3f2", "").0, 404);
    assert_eq!(s.ok("/api/projects/p/plans"), json!([]));
}
fn wait_reload(s: &Server, baseline: u64) {
    let deadline = Instant::now();
    while *s.app.reload.borrow() == baseline {
        assert!(
            deadline.elapsed() < Duration::from_secs(3),
            "watcher failed to publish reload"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}
#[test]
fn native_snapshot_reload_and_reads_are_serialized_without_recovery() {
    let f = Fixture::new();
    let app = f.app();
    f.write(
        "projects/p/plans/.p-plan-a3f2-add.backup/file",
        "backup must remain\n",
    );
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let app = app.clone();
            std::thread::spawn(move || {
                for _ in 0..100 {
                    let index = app.index.read().unwrap();
                    assert_eq!(index.ready(b"p", false).len(), 1);
                    assert_eq!(index.lookup(b"guide").unwrap().title, b"Guide");
                }
            })
        })
        .collect();
    for _ in 0..20 {
        app.refresh().unwrap();
    }
    for thread in threads {
        thread.join().unwrap();
    }
    assert_eq!(
        fs::read_to_string(f.hub.join("projects/p/plans/.p-plan-a3f2-add.backup/file")).unwrap(),
        "backup must remain\n"
    );
    let output = Command::new(env!("CARGO_BIN_EXE_bn"))
        .env("BN_NO_UPDATE_CHECK", "1")
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        format!("bn {}", env!("BN_VERSION"))
    );
    assert!(!env!("BN_VERSION").is_empty());
}
