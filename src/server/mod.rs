//! Native HTTP adapter. Git and parsing effects stay off Tokio's reactor threads.
mod admission;
mod api;
mod launch;
pub use admission::Admission;
mod files;
mod mutations;
mod wire;
use crate::{
    domain::frontmatter::Error,
    gitops::Hub,
    vault::{Index, LoadOptions, ProjectSource, Resolved},
};
use axum::{
    Router,
    body::{Bytes, HttpBody},
    extract::{FromRequest, Request, State},
    http::{Method, Uri},
    response::{
        IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::get,
};
use notify::Watcher;
use std::{
    sync::{
        Arc, RwLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::sync::{mpsc, watch};
include!(concat!(env!("OUT_DIR"), "/assets.rs"));
pub type IssueWriter =
    fn(&Hub, &mut crate::ops::IssueMutation) -> Result<crate::gitops::MutationResult, Error>;
pub struct App {
    pub write_issue: IssueWriter,
    pub hub: Hub,
    project: String,
    project_source: ProjectSource,
    pub index: RwLock<Index>,
    pub reload: watch::Sender<u64>,
    pub shutdown: watch::Sender<bool>,
    pub options: LoadOptions,
    refresh_lock: std::sync::Mutex<()>,
}
impl App {
    pub fn new(hub: Hub, project: String) -> Result<Arc<Self>, Error> {
        let source = if project.is_empty() {
            ProjectSource::HubWide
        } else {
            ProjectSource::Flag
        };
        Self::with_project(hub, project, source)
    }

    fn from_resolution(hub: Hub, resolved: Resolved) -> Result<Arc<Self>, Error> {
        match resolved.project_source {
            ProjectSource::HubWide | ProjectSource::Candidate => Self::new(hub, String::new()),
            source => {
                let name = String::from_utf8(resolved.project)
                    .map_err(|_| Error::new("selected project name is not UTF-8".into()))?;
                Self::with_project(hub, name, source)
            }
        }
    }

    fn with_project(
        hub: Hub,
        project: String,
        project_source: ProjectSource,
    ) -> Result<Arc<Self>, Error> {
        let options = LoadOptions {
            explicit_workflow: std::env::var_os("BN_CONFIG")
                .filter(|s| !s.is_empty())
                .map(Into::into),
        };
        let index = Index::load_snapshot(&hub.dir, options.clone())?;
        if !project.is_empty() && !index.projects.contains_key(project.as_bytes()) {
            return Err(Error::new(format!(
                "selected project {project} is absent from the hub snapshot"
            )));
        }
        let (reload, _) = watch::channel(0);
        let (shutdown, _) = watch::channel(false);
        Ok(Arc::new(Self {
            write_issue: |hub, op| hub.mutate(op),
            hub,
            project,
            project_source,
            index: RwLock::new(index),
            reload,
            shutdown,
            options,
            refresh_lock: std::sync::Mutex::new(()),
        }))
    }
    pub fn refresh(&self) -> Result<(), Error> {
        let _lock = self.refresh_lock.lock().unwrap();
        let index = Index::load_snapshot(&self.hub.dir, self.options.clone())?;
        *self.index.write().unwrap() = index;
        self.reload.send_modify(|n| *n += 1);
        Ok(())
    }
}
pub fn router(app: Arc<App>, policy: Admission) -> Router {
    Router::new()
        .route("/api/events", get(events))
        .fallback(handle)
        .with_state(app)
        .layer(axum::middleware::from_fn_with_state(
            policy,
            admission::admit,
        ))
}
async fn handle(
    State(app): State<Arc<App>>,
    method: Method,
    uri: Uri,
    axum::Extension(path): axum::Extension<String>,
    request: Request,
) -> Response {
    let mut shutdown = app.shutdown.subscribe();
    let body = tokio::select! {
        biased;
        _ = shutdown.wait_for(|stopped|*stopped) => return api::error(503,"shutting_down","server shutting down"),
        body = Bytes::from_request(request,&app) => body,
    };
    let body = match body {
        Ok(body) => body,
        Err(e) => return api::error(e.status().as_u16(), "invalid_body", &e.to_string()),
    };
    let head = method == Method::HEAD;
    match tokio::task::spawn_blocking(move || {
        let _scope = crate::gitops::diagnostics::scope(app.hub.executor.policy.diagnostics, "http");
        let at = std::time::Instant::now();
        let response = api::handle(&app, &method, &uri, &path, &body);
        crate::gitops::diagnostics::emit(
            app.hub.executor.policy.diagnostics,
            "operation",
            "http",
            at.elapsed(),
            if response.status().is_success() {
                "success"
            } else {
                "failure"
            },
            None,
        );
        response
    })
    .await
    {
        Ok(mut response) => {
            if head {
                if !response.headers().contains_key("content-length")
                    && let Some(size) = response.body().size_hint().exact()
                {
                    response
                        .headers_mut()
                        .insert("content-length", size.to_string().parse().unwrap());
                }
                *response.body_mut() = axum::body::Body::empty();
            }
            response
        }
        Err(_) => api::error(500, "internal_error", "request worker failed"),
    }
}
struct Events(mpsc::Receiver<Result<Event, std::convert::Infallible>>);
impl futures_core::Stream for Events {
    type Item = Result<Event, std::convert::Infallible>;
    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        self.0.poll_recv(cx)
    }
}
async fn events(State(app): State<Arc<App>>) -> Response {
    let (sender, receiver) = mpsc::channel(8);
    let mut reload = app.reload.subscribe();
    let mut shutdown = app.shutdown.subscribe();
    tokio::spawn(async move {
        if *shutdown.borrow() {
            return;
        }
        loop {
            tokio::select! {
                r = reload.changed() => {
                    if r.is_err() { break; }
                    let event = Event::default().event("reload").id(reload.borrow().to_string()).data("{}");
                    tokio::select! { _ = shutdown.changed() => break, result = sender.send(Ok(event)) => if result.is_err() { break; } }
                }
                _ = shutdown.changed() => break,
                _ = sender.closed() => break,
            }
        }
    });
    Sse::new(Events(receiver))
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("heartbeat"),
        )
        .into_response()
}
/// Own the recursive watcher until shutdown; ignore Git internals and debounce bursts.
pub fn watcher(app: Arc<App>, stop: Arc<AtomicBool>) -> Result<std::thread::JoinHandle<()>, Error> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        let _ = sender.send(event);
    })
    .map_err(|e| Error::new(e.to_string()))?;
    watcher
        .watch(&app.hub.dir, notify::RecursiveMode::Recursive)
        .map_err(|e| Error::new(e.to_string()))?;
    Ok(std::thread::spawn(move || {
        let _watcher = watcher;
        while !stop.load(Ordering::Relaxed) {
            if let Ok(Ok(event)) = receiver.recv_timeout(Duration::from_millis(100)) {
                if !event.kind.is_modify() && !event.kind.is_create() && !event.kind.is_remove() {
                    continue;
                }
                if event.paths.iter().all(|p| {
                    p.strip_prefix(&app.hub.dir)
                        .is_ok_and(|r| r.components().any(|c| c.as_os_str() == ".git"))
                }) {
                    continue;
                }
                // A bounded debounce cannot starve under continuous external edits.
                std::thread::sleep(Duration::from_millis(100));
                while receiver.try_recv().is_ok() {}
                if let Err(e) = app.refresh() {
                    eprintln!("bn: watcher reload: {e}");
                }
            }
        }
    }))
}
pub(crate) fn run(
    hub: Hub,
    resolved: Resolved,
    host: &str,
    port: &str,
    output: Option<&std::path::Path>,
) -> Result<(), Error> {
    let address = admission::bind_address(host, port)?;
    if output.is_some()
        && hub.git(&["rev-parse", "--is-inside-work-tree", "--show-prefix"])? != "true"
    {
        return Err(Error::new(
            "the hub must be the Git worktree root for launch-file delivery".into(),
        ));
    }
    let app = App::from_resolution(hub, resolved)?;
    tokio::runtime::Runtime::new()
        .map_err(|e| Error::new(e.to_string()))?
        .block_on(async {
            let listener = tokio::net::TcpListener::bind(&address)
                .await
                .map_err(|e| Error::new(e.to_string()))?;
            let address = listener
                .local_addr()
                .map_err(|e| Error::new(e.to_string()))?;
            let policy = Admission::new(address)?;
            let stop = Arc::new(AtomicBool::new(false));
            let watcher = watcher(app.clone(), stop.clone())?;
            let result = async {
                use std::io::Write;
                use tokio::signal::unix::{SignalKind, signal};
                let mut term = signal(SignalKind::terminate())?;
                let mut interrupt = signal(SignalKind::interrupt())?;
                let _file = launch::deliver(output, &policy.launch_url(), &app.hub.dir)?;
                writeln!(std::io::stderr().lock(), "Serving http://{address}")?;
                let shutdown_app = app.clone();
                axum::serve(listener, router(app.clone(), policy))
                    .with_graceful_shutdown(async move {
                        tokio::select! { _ = interrupt.recv() => (), _ = term.recv() => () }
                        shutdown_app.shutdown.send_replace(true);
                    })
                    .await
            }
            .await;
            app.shutdown.send_replace(true);
            stop.store(true, Ordering::Relaxed);
            let _ = watcher.join();
            result.map_err(|e| Error::new(e.to_string()))
        })
}
