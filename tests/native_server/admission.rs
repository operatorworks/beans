use super::*;
use std::sync::atomic::AtomicUsize;

#[test]
fn denials_precede_private_reads_subscriptions_body_and_writes() {
    static WRITES: AtomicUsize = AtomicUsize::new(0);
    let f = Fixture::new();
    let seed = git(&f.root.join("remote.git"), &["rev-parse", "main"]);
    let mut app = f.app();
    Arc::get_mut(&mut app).unwrap().write_issue = |_, _| {
        WRITES.fetch_add(1, Ordering::SeqCst);
        Err(beans::domain::frontmatter::Error::new("recorded".into()))
    };
    let s = Server::with_app(app);
    let h = format!("Host: {}\r\n", s.address);
    let t = format!("X-Bn-Token: {}\r\n", s.token);
    let media = "Content-Type: application/json\r\n";
    let issue = "/api/projects/p/issues";
    let body = r#"{"title":"control"}"#;
    for (path, method, fields, status) in [
        (
            issue,
            "POST",
            format!("Host: invalid.example\r\n{t}{media}"),
            421,
        ),
        (issue, "POST", format!("{h}{t}{media}Origin: null\r\n"), 403),
        (issue, "POST", format!("{h}{media}"), 401),
        (issue, "POST", format!("{h}{t}"), 415),
        (issue, "POST", format!("{h}{t}{media}{media}"), 415),
        (issue, "OPTIONS", format!("{h}Origin: null\r\n"), 403),
        (
            "/api/health",
            "GET",
            format!(
                "{h}{t}Origin: http://{}\r\nOrigin: http://{}\r\n",
                s.address, s.address
            ),
            403,
        ),
        (
            "/api/health",
            "GET",
            format!(
                "{h}{t}Sec-Fetch-Site: none\r\nSec-Fetch-Mode: navigate\r\nSec-Fetch-Dest: document\r\n"
            ),
            403,
        ),
        (
            "/",
            "GET",
            format!(
                "{h}Sec-Fetch-Site: none\r\nSec-Fetch-Mode: navigate\r\nSec-Fetch-Dest: document\r\n"
            ),
            ui_entry_status(),
        ),
        (
            "/",
            "GET",
            format!(
                "{h}Sec-Fetch-Site: none\r\nSec-Fetch-Mode: navigate\r\nSec-Fetch-Dest: document\r\nSec-Fetch-Dest: document\r\n"
            ),
            403,
        ),
        (
            "/assets/app.js",
            "GET",
            format!("{h}Sec-Fetch-Site: same-site\r\n"),
            403,
        ),
        (issue, "OPTIONS", h.clone(), 405),
        ("/api/events", "GET", h.clone(), 401),
        ("/api/unknown", "GET", h.clone(), 401),
        ("/api", "GET", h.clone(), 401),
        ("/api/", "HEAD", h.clone(), 401),
        (
            "/api/assets/projects/p/docs/img.png",
            "HEAD",
            h.clone(),
            401,
        ),
        ("/api/health", "GET", format!("{h}{h}{t}"), 421),
        ("/api/health", "GET", format!("{h}{t}{t}"), 401),
        ("/api/%65vents", "GET", format!("{h}{t}"), 400),
        ("/%61pi/events", "GET", format!("{h}{t}"), 400),
        ("/api%2Fevents", "GET", format!("{h}{t}"), 400),
        ("/api/%2e%2e/issues", "GET", format!("{h}{t}"), 400),
        ("/apifoo", "GET", h.clone(), ui_entry_status()),
        (
            "/issues/test",
            "GET",
            format!("{h}Sec-Fetch-Site: cross-site\r\n"),
            403,
        ),
    ] {
        let (code, headers, response) = s.raw(method, path, &fields, body);
        assert_eq!(code, status, "{method} {path}");
        assert!(!headers.to_lowercase().contains("access-control-"));
        assert!(!response.contains("First"));
        if method == "HEAD" {
            assert!(response.is_empty())
        }
        assert_eq!(WRITES.load(Ordering::SeqCst), 0);
        assert_eq!(s.app.reload.receiver_count(), 0);
    }
    // A declared oversized representation must fail on authentication without waiting for its bytes.
    let mut stream = TcpStream::connect(s.address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    write!(
        stream,
        "POST {issue} HTTP/1.1\r\n{h}{media}Content-Length: 5000000\r\n\r\n"
    )
    .unwrap();
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    assert!(line.contains("401"));
    assert_eq!(WRITES.load(Ordering::SeqCst), 0);
    for method in ["GET", "HEAD"] {
        s.request(method, "/api/issues/p-aaaa/close", "");
        assert_eq!(WRITES.load(Ordering::SeqCst), 0);
    }
    assert_eq!(
        git(&f.root.join("remote.git"), &["rev-parse", "main"]),
        seed
    );
    assert!(git(&f.hub, &["status", "--porcelain"]).is_empty());
    s.request("POST", issue, body);
    assert_eq!(WRITES.load(Ordering::SeqCst), 1);
}
