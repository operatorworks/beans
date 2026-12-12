use super::api;
use crate::domain::frontmatter::Error;
use axum::{
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, Method},
    middleware::Next,
    response::Response,
};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use subtle::ConstantTimeEq;

pub fn bind_address(host: &str, port: &str) -> Result<SocketAddr, Error> {
    let ip = match host {
        "127.0.0.1" | "localhost" => IpAddr::V4(Ipv4Addr::LOCALHOST),
        "::1" | "[::1]" => IpAddr::V6(Ipv6Addr::LOCALHOST),
        _ => return Err(Error::new("serve requires a loopback host".into())),
    };
    let port = port
        .parse::<u16>()
        .ok()
        .filter(|_| port.bytes().all(|b| b.is_ascii_digit()))
        .ok_or_else(|| Error::new("expected a decimal port from 0 to 65535".into()))?;
    check_port(port)?;
    Ok(SocketAddr::new(ip, port))
}
fn check_port(port: u16) -> Result<(), Error> {
    if port == 80 {
        Err(Error::new(
            "choose a port other than 80 for explicit browser authority".into(),
        ))
    } else {
        Ok(())
    }
}
#[derive(Clone)]
pub struct Admission {
    address: SocketAddr,
    secret: [u8; 32],
}
impl Admission {
    pub fn new(address: SocketAddr) -> Result<Self, Error> {
        Self::generate(address, getrandom::fill)
    }
    fn generate(
        address: SocketAddr,
        fill: impl FnOnce(&mut [u8]) -> Result<(), getrandom::Error>,
    ) -> Result<Self, Error> {
        check_port(address.port())?;
        if address.port() == 0
            || !(address.ip() == Ipv4Addr::LOCALHOST || address.ip() == Ipv6Addr::LOCALHOST)
        {
            return Err(Error::new("expected bound loopback socket".into()));
        }
        let mut secret = [0; 32];
        fill(&mut secret).map_err(|_| Error::new("launch credential generation failed".into()))?;
        Ok(Self { address, secret })
    }
    pub fn launch_url(&self) -> String {
        let hex: String = self.secret.iter().map(|b| format!("{b:02x}")).collect();
        format!("http://{}/#bn-token={hex}", self.address)
    }
    fn accepts(&self, value: &str) -> bool {
        if value.len() != 64
            || !value
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return false;
        }
        let mut decoded = [0; 32];
        for (i, b) in decoded.iter_mut().enumerate() {
            *b = u8::from_str_radix(&value[i * 2..i * 2 + 2], 16).unwrap();
        }
        self.secret.ct_eq(&decoded).into()
    }
}
fn single<'a>(headers: &'a HeaderMap, name: &str) -> Result<Option<&'a str>, ()> {
    let mut values = headers.get_all(name).iter();
    let value = values
        .next()
        .map(|v| v.to_str())
        .transpose()
        .map_err(|_| ())?;
    if values.next().is_some() {
        Err(())
    } else {
        Ok(value)
    }
}
fn json_type(value: &str) -> bool {
    let mut pieces = value.split(';');
    if !pieces
        .next()
        .unwrap()
        .trim_end()
        .eq_ignore_ascii_case("application/json")
    {
        return false;
    }
    match pieces.next() {
        None => true,
        Some(param) => {
            pieces.next().is_none()
                && ["charset=utf-8", "charset=\"utf-8\""]
                    .iter()
                    .any(|s| param.trim().eq_ignore_ascii_case(s))
        }
    }
}
type Denial = (u16, &'static str, &'static str);
const HOST: Denial = (421, "invalid_host", "invalid request authority");
const ORIGIN: Denial = (403, "forbidden", "forbidden request provenance");
const PATH: Denial = (400, "invalid_path", "invalid request path");
const METHOD: Denial = (405, "method_not_allowed", "method not allowed");
const AUTH: Denial = (401, "unauthorized", "launch credential required");
const MEDIA: Denial = (415, "unsupported_media_type", "JSON content type required");

fn inspect(policy: &Admission, req: &Request) -> Result<(String, bool), Denial> {
    let h = req.headers();
    let port = policy.address.port();
    let host = single(h, "host").ok().flatten().ok_or(HOST)?;
    let authority = [
        format!("127.0.0.1:{port}"),
        format!("localhost:{port}"),
        format!("[::1]:{port}"),
    ]
    .into_iter()
    .find(|a| a.eq_ignore_ascii_case(host))
    .ok_or(HOST)?;
    let uri = req.uri();
    if !uri.path().starts_with('/')
        || uri.path().starts_with("//")
        || uri.scheme_str().is_some_and(|s| s != "http")
        || uri
            .authority()
            .is_some_and(|a| !a.as_str().eq_ignore_ascii_case(host))
    {
        return Err(HOST);
    }
    if single(h, "origin")
        .map_err(|_| ORIGIN)?
        .is_some_and(|o| o != format!("http://{authority}"))
    {
        return Err(ORIGIN);
    }
    let read = matches!(*req.method(), Method::GET | Method::HEAD);
    let navigation = match single(h, "sec-fetch-site").map_err(|_| ORIGIN)? {
        None | Some("same-origin") => false,
        Some("none")
            if read
                && single(h, "sec-fetch-mode") == Ok(Some("navigate"))
                && single(h, "sec-fetch-dest") == Ok(Some("document")) =>
        {
            true
        }
        _ => return Err(ORIGIN),
    };
    let raw = uri.path();
    let path = api::decode(raw).ok_or(PATH)?;
    let protected = path == "/api" || path.starts_with("/api/");
    if navigation && protected {
        return Err(ORIGIN);
    }
    if path.split('/').any(|s| matches!(s, "." | ".."))
        || path.starts_with("//")
        || (protected && raw != "/api" && !raw.starts_with("/api/"))
        || (path == "/api/events" && path != raw)
    {
        return Err(PATH);
    }
    if !read
        && !(protected
            && matches!(
                *req.method(),
                Method::POST | Method::PUT | Method::PATCH | Method::DELETE
            ))
    {
        return Err(METHOD);
    }
    if protected
        && !single(h, "x-bn-token")
            .ok()
            .flatten()
            .is_some_and(|t| policy.accepts(t))
    {
        return Err(AUTH);
    }
    if !read
        && !single(h, "content-type")
            .ok()
            .flatten()
            .is_some_and(json_type)
    {
        return Err(MEDIA);
    }
    Ok((path, protected))
}
pub(super) async fn admit(
    State(policy): State<Admission>,
    mut req: Request,
    next: Next,
) -> Response {
    let mut response = match inspect(&policy, &req) {
        Ok((path, protected)) => {
            req.extensions_mut().insert(path);
            let response = next.run(req).await;
            if !protected && response.status().is_success() {
                return response;
            }
            response
        }
        Err((status, code, message)) => {
            let mut response = api::error(status, code, message);
            if req.method() == Method::HEAD {
                *response.body_mut() = Body::empty()
            }
            response
        }
    };
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().unwrap());
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;
    #[test]
    fn bind_scope_and_rotation() {
        for host in ["127.0.0.1", "localhost", "[::1]", "::1"] {
            assert!(bind_address(host, "0").unwrap().ip().is_loopback());
        }
        for host in [
            "0.0.0.0",
            "::",
            "::ffff:127.0.0.1",
            "127.0.0.2",
            "example.test",
        ] {
            assert!(bind_address(host, "3000").is_err());
        }
        for port in ["80", "+1", "65536", ""] {
            assert!(bind_address("localhost", port).is_err());
        }
        let addr = bind_address("localhost", "3000").unwrap();
        assert!(Admission::generate(addr, |_| Err(getrandom::Error::UNSUPPORTED)).is_err());
        let first = Admission::new(addr).unwrap();
        let launch = first.launch_url();
        let token = launch.split_once('=').unwrap().1;
        assert!(first.accepts(token));
        assert!(!Admission::new(addr).unwrap().accepts(token));
        for invalid in [&token[1..], &format!(" {token}"), &"f".repeat(64)] {
            assert!(!first.accepts(invalid));
        }
    }
    #[test]
    fn authority_provenance_and_media() {
        let policy = Admission::new(bind_address("localhost", "3000").unwrap()).unwrap();
        let launch = policy.launch_url();
        let token = launch.split_once('=').unwrap().1;
        let request = |host: &str| {
            Request::builder()
                .uri("/api/health")
                .header("host", host)
                .header("x-bn-token", token)
                .body(Body::empty())
                .unwrap()
        };
        for host in [
            "localhost",
            "localhost:03000",
            "localhost.:3000",
            "user@localhost:3000",
            "localhost: 3000",
            "localhost:3000,localhost:3000",
            "127.1:3000",
            "foo.localhost:3000",
            "localhost:3001",
        ] {
            assert_eq!(inspect(&policy, &request(host)).unwrap_err(), HOST)
        }
        for host in ["[::1]:3000", "127.0.0.1:3000", "LOCALHOST:3000"] {
            let mut req = request(host);
            req.headers_mut().insert(
                "origin",
                format!("http://{}", host.to_ascii_lowercase())
                    .parse()
                    .unwrap(),
            );
            assert!(inspect(&policy, &req).is_ok());
        }
        let mut req = request("localhost:3000");
        req.headers_mut()
            .insert("host", HeaderValue::from_bytes(&[0xff]).unwrap());
        assert_eq!(inspect(&policy, &req).unwrap_err(), HOST);
        for origin in [
            "null",
            "http://localhost:3000/",
            "https://localhost:3000",
            "http://localhost:3001",
        ] {
            let mut req = request("localhost:3000");
            req.headers_mut().insert("origin", origin.parse().unwrap());
            assert_eq!(inspect(&policy, &req).unwrap_err(), ORIGIN);
        }
        for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
            let mut req = request("localhost:3000");
            *req.method_mut() = method;
            for media in [
                "",
                "text/plain",
                "application/problem+json",
                "application/json;charset=utf-8;charset=utf-8",
                "application/json;foo=x",
                "application/json;",
            ] {
                req.headers_mut()
                    .insert("content-type", media.parse().unwrap());
                assert_eq!(inspect(&policy, &req).unwrap_err(), MEDIA);
            }
            req.headers_mut().insert(
                "content-type",
                "Application/JSON; Charset=\"UTF-8\"".parse().unwrap(),
            );
            assert!(inspect(&policy, &req).is_ok());
        }
    }
    #[tokio::test]
    async fn denied_read_never_reaches_downstream() {
        use axum::{Router, middleware::from_fn_with_state, routing::get};
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };
        use tower::ServiceExt;
        let count = Arc::new(AtomicUsize::new(0));
        let reads = count.clone();
        let policy = Admission::new(bind_address("localhost", "3000").unwrap()).unwrap();
        let launch = policy.launch_url();
        let router = Router::new()
            .route(
                "/api/read",
                get(move || async move {
                    reads.fetch_add(1, Ordering::Relaxed);
                    "private"
                }),
            )
            .layer(from_fn_with_state(policy, admit));
        for (token, status) in [("", 401), (launch.split_once('=').unwrap().1, 200)] {
            let request = Request::builder()
                .uri("/api/read")
                .header("host", "localhost:3000")
                .header("x-bn-token", token)
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                router.clone().oneshot(request).await.unwrap().status(),
                status
            );
            assert_eq!(count.load(Ordering::Relaxed), usize::from(status == 200));
        }
    }
}
