mod collector;
mod docker;
mod model;
mod stacks;

use axum::{
    extract::{Path, Query, State},
    http::{header, Request, StatusCode},
    middleware::{self, Next},
    response::{sse::{Event, Sse}, IntoResponse, Json},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::convert::Infallible;
use std::fs;
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use collector::{canonicalize_safe, Collector};
use docker::DockerClient;
use model::*;

#[derive(Clone)]
struct AppState {
    tx: tokio::sync::broadcast::Sender<Snapshot>,
    history: Arc<Mutex<VecDeque<HistoryPoint>>>,
    collector: Arc<Mutex<Collector>>,
    docker: Arc<Mutex<DockerClient>>,
    last_snapshot: Arc<Mutex<Option<Snapshot>>>,
    docker_cache: Arc<Mutex<Option<(DockerInfo, Vec<ContainerInfo>, Option<GpuInfo>)>>>,
    gpu_cache: Arc<Mutex<Option<GpuInfo>>>,
    gpu_stats: Arc<Mutex<GpuStats>>,
    auth_token: Arc<String>,
}

#[derive(Deserialize)]
struct FilesQuery {
    path: Option<String>,
}

#[derive(Deserialize)]
struct LoginReq {
    token: String,
}

#[derive(Serialize)]
struct LoginResp {
    ok: bool,
}

/// Constant-time-ish comparison to avoid leaking token length via timing.
fn token_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn cookie_token(req: &Request<axum::body::Body>) -> Option<String> {
    let header = req.headers().get(header::COOKIE)?.to_str().ok()?;
    for part in header.split(';') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("vigil_token=") {
            return Some(v.to_string());
        }
    }
    None
}

async fn auth_middleware(
    State(state): State<AppState>,
    req: Request<axum::body::Body>,
    next: Next,
) -> axum::response::Response {
    if state.auth_token.is_empty() || req.uri().path() == "/api/login" || req.uri().path() == "/api/logout" || req.uri().path() == "/healthz" || req.uri().path() == "/" || req.uri().path() == "/app.js" || req.uri().path() == "/app.css" || req.uri().path() == "/favicon.ico" {
        return next.run(req).await;
    }
    let ok = cookie_token(&req)
        .map(|t| token_eq(&t, &state.auth_token))
        .unwrap_or(false)
        || req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .map(|t| token_eq(t, &state.auth_token))
            .unwrap_or(false);
    if ok {
        next.run(req).await
    } else {
        (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "unauthorized"}))).into_response()
    }
}

async fn login_handler(State(state): State<AppState>, Json(body): Json<LoginReq>) -> axum::response::Response {
    if state.auth_token.is_empty() {
        return (StatusCode::OK, Json(LoginResp { ok: true })).into_response();
    }
    if token_eq(&body.token, &state.auth_token) {
        let mut resp = (StatusCode::OK, Json(LoginResp { ok: true })).into_response();
        resp.headers_mut().insert(
            header::SET_COOKIE,
            format!(
                "vigil_token={}; HttpOnly; SameSite=Strict; Max-Age=2592000; Path=/",
                body.token
            )
            .parse()
            .unwrap(),
        );
        resp
    } else {
        (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "invalid token"}))).into_response()
    }
}

async fn logout_handler() -> axum::response::Response {
    let mut resp = (StatusCode::OK, Json(LoginResp { ok: true })).into_response();
    resp.headers_mut().insert(
        header::SET_COOKIE,
        "vigil_token=; HttpOnly; SameSite=Strict; Max-Age=0; Path=/".parse().unwrap(),
    );
    resp
}

async fn index() -> axum::response::Response {
    axum::response::Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(include_str!("../static/index.html").into())
        .unwrap()
}

async fn favicon() -> axum::response::Response {
    axum::response::Response::builder()
        .header(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")
        .body("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\"><circle cx=\"16\" cy=\"16\" r=\"14\" fill=\"none\" stroke=\"#2ea6ff\" stroke-width=\"3\"/><circle cx=\"16\" cy=\"16\" r=\"5\" fill=\"#22c55e\"/></svg>".into())
        .unwrap()
}

async fn app_js() -> axum::response::Response {
    axum::response::Response::builder()
        .header(header::CONTENT_TYPE, "text/javascript; charset=utf-8")
        .body(include_str!("../static/app.js").into())
        .unwrap()
}
async fn app_css() -> axum::response::Response {
    axum::response::Response::builder()
        .header(header::CONTENT_TYPE, "text/css; charset=utf-8")
        .body(include_str!("../static/app.css").into())
        .unwrap()
}

async fn healthz(State(state): State<AppState>) -> impl IntoResponse {
    let has = state.last_snapshot.lock().unwrap().is_some();
    if has {
        (StatusCode::OK, "ok").into_response()
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "warming up").into_response()
    }
}

async fn snapshot_handler(State(state): State<AppState>) -> impl IntoResponse {
    if let Some(snap) = state.last_snapshot.lock().unwrap().clone() {
        return (StatusCode::OK, axum::Json(snap));
    }
    // No snapshot yet: return an empty snapshot instead of blocking on collection.
    let (docker_info, containers) = {
        let cached = state.docker_cache.lock().unwrap().clone();
        match cached {
            Some((info, conts, _)) => (info, conts),
            None => (DockerInfo::default(), Vec::new()),
        }
    };
    let gpu = state.gpu_cache.lock().unwrap().clone();
    let gpu_stats = state.gpu_stats.lock().unwrap().clone();
    let history: Vec<HistoryPoint> = state.history.lock().unwrap().iter().cloned().collect();
    (StatusCode::OK, axum::Json(Snapshot {
        ts: collector::now(),
        host: None,
        gpu,
        gpu_stats,
        docker: docker_info,
        containers,
        history,
    }))
}

async fn stream_handler(State(state): State<AppState>) -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|msg| {
        let snap = msg.ok()?;
        Some(Event::default().data(serde_json::to_string(&snap).unwrap()))
    }).map(|event| Ok::<_, Infallible>(event));
    Sse::new(stream).keep_alive(axum::response::sse::KeepAlive::new().interval(Duration::from_secs(15)))
}

async fn files_handler(Query(q): Query<FilesQuery>) -> impl IntoResponse {
    let requested = q.path.unwrap_or_else(|| "/".to_string());
    let Some(canon) = canonicalize_safe(&requested) else {
        return (StatusCode::BAD_REQUEST, axum::Json(FilesResponse {
            path: requested,
            parent: None,
            entries: vec![],
            error: Some("forbidden or nonexistent path".into()),
        }));
    };
    if !canon.is_dir() {
        return (StatusCode::BAD_REQUEST, axum::Json(FilesResponse {
            path: canon.to_string_lossy().to_string(),
            parent: None,
            entries: vec![],
            error: Some("not a directory".into()),
        }));
    }
    let mut entries = Vec::new();
    if let Ok(rd) = fs::read_dir(&canon) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let meta = e.metadata();
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            let modified = match &meta {
                Ok(m) => m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64),
                Err(_) => None,
            };
            entries.push(FileEntry {
                path: e.path().to_string_lossy().to_string(),
                name,
                is_dir,
                size,
                modified,
            });
        }
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    let parent = canon.parent().map(|p| p.to_string_lossy().to_string());
    (StatusCode::OK, axum::Json(FilesResponse {
        path: canon.to_string_lossy().to_string(),
        parent,
        entries,
        error: None,
    }))
}

async fn container_action(Path((id, action)): Path<(String, String)>) -> impl IntoResponse {
    if id.len() < 12 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return (StatusCode::BAD_REQUEST, "invalid container id").into_response();
    }
    let endpoint = match action.as_str() {
        "start" => format!("/containers/{}/start", id),
        "stop" => format!("/containers/{}/stop", id),
        "restart" => format!("/containers/{}/restart", id),
        _ => return (StatusCode::BAD_REQUEST, "unknown action").into_response(),
    };
    let mut stream = match std::os::unix::net::UnixStream::connect("/var/run/docker.sock") {
        Ok(s) => s,
        Err(_) => return (StatusCode::SERVICE_UNAVAILABLE, "docker socket unavailable").into_response(),
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let req = format!("POST {} HTTP/1.1\r\nHost: docker\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", endpoint);
    if stream.write_all(req.as_bytes()).is_err() {
        return (StatusCode::BAD_GATEWAY, "docker did not respond").into_response();
    }
    let mut buf = Vec::new();
    let _ = stream.read_to_end(&mut buf);
    let status_line = String::from_utf8_lossy(&buf);
    if status_line.contains(" 204") || status_line.contains(" 200") || status_line.contains(" 304") {
        (StatusCode::OK, "ok").into_response()
    } else {
        (StatusCode::BAD_GATEWAY, "docker rejected the action").into_response()
    }
}

async fn stacks_handler() -> impl IntoResponse {
    (StatusCode::OK, axum::Json(stacks::list_stacks()))
}

async fn stack_yaml_handler(Path(project): Path<String>) -> impl IntoResponse {
    match stacks::read_stack_yaml(&project) {
        Some(y) => (StatusCode::OK, axum::Json(y)).into_response(),
        None => (StatusCode::NOT_FOUND, axum::Json(serde_json::json!({"error": "stack not found or unsafe path"}))).into_response(),
    }
}

async fn stack_validate_handler(Json(body): Json<stacks::SaveReq>) -> impl IntoResponse {
    match stacks::validate_yaml(&body.yaml) {
        Ok(()) => (StatusCode::OK, axum::Json(serde_json::json!({"ok": true}))).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, axum::Json(serde_json::json!({"ok": false, "error": e}))).into_response(),
    }
}

async fn stack_save_handler(Json(body): Json<stacks::SaveReq>) -> impl IntoResponse {
    let resp = stacks::save_stack_yaml(&body.project, &body.yaml);
    if resp.ok {
        (StatusCode::OK, axum::Json(resp)).into_response()
    } else {
        (StatusCode::BAD_REQUEST, axum::Json(resp)).into_response()
    }
}

async fn stack_deploy_handler(Path(project): Path<String>) -> impl IntoResponse {
    match stacks::deploy_stack(&project) {
        Ok(msg) => (StatusCode::OK, axum::Json(serde_json::json!({"ok": true, "message": msg}))).into_response(),
        Err(e) => (StatusCode::BAD_GATEWAY, axum::Json(serde_json::json!({"ok": false, "error": e}))).into_response(),
    }
}

async fn stack_templates_handler() -> impl IntoResponse {
    (StatusCode::OK, axum::Json(stacks::templates()))
}

#[tokio::main]
async fn main() {
    let (tx, _) = tokio::sync::broadcast::channel::<Snapshot>(16);
    let auth_token = Arc::new(std::env::var("VIGIL_TOKEN").unwrap_or_default());
    let state = AppState {
        tx: tx.clone(),
        history: Arc::new(Mutex::new(VecDeque::new())),
        collector: Arc::new(Mutex::new(Collector::new())),
        docker: Arc::new(Mutex::new(DockerClient::new())),
        last_snapshot: Arc::new(Mutex::new(None)),
        docker_cache: Arc::new(Mutex::new(None)),
        gpu_cache: Arc::new(Mutex::new(None)),
        gpu_stats: Arc::new(Mutex::new(GpuStats::default())),
        auth_token: auth_token.clone(),
    };
    if auth_token.is_empty() {
        eprintln!("WARNING: VIGIL_TOKEN is not set — authentication is disabled.");
    }

    let host_interval = std::env::var("HOST_INTERVAL_SECS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(1);
    let docker_interval = std::env::var("DOCKER_INTERVAL_SECS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(15);
    let gpu_interval = std::env::var("GPU_INTERVAL_SECS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(5);
    {
        let state = state.clone();
        tokio::spawn(async move {
            loop {
                let (docker_info, containers) = {
                    let cached = state.docker_cache.lock().unwrap().clone();
                    match cached {
                        Some((info, conts, _)) => (info, conts),
                        None => (DockerInfo::default(), Vec::new()),
                    }
                };
                let gpu = state.gpu_cache.lock().unwrap().clone();
                let gpu_stats = state.gpu_stats.lock().unwrap().clone();
                let snap = {
                    let mut collector = state.collector.lock().unwrap();
                    let host = collector.collect();
                    let mut hist = state.history.lock().unwrap();
                    hist.push_back(HistoryPoint {
                        ts: host.ts,
                        cpu: host.cpu.total,
                        mem_pct: host.mem.percent,
                        rx_bps: host.net.iter().map(|n| n.rx_bps).sum(),
                        tx_bps: host.net.iter().map(|n| n.tx_bps).sum(),
                        gpu_temp: gpu.as_ref().and_then(|g| g.temp_c),
                        gpu_util: gpu.as_ref().and_then(|g| g.util_pct),
                        gpu_mem_pct: gpu.as_ref().and_then(|g| g.mem_used_mib.and_then(|u| g.mem_total_mib.map(|t| if t > 0.0 { u / t * 100.0 } else { 0.0 }))),
                    });
                    while hist.len() > 360 {
                        hist.pop_front();
                    }
                    let history: Vec<HistoryPoint> = hist.iter().cloned().collect();
                    Snapshot {
                        ts: host.ts,
                        host: Some(host),
                        gpu,
                        gpu_stats,
                        docker: docker_info,
                        containers,
                        history,
                    }
                };
                let _ = state.tx.send(snap.clone());
                *state.last_snapshot.lock().unwrap() = Some(snap);
                tokio::time::sleep(Duration::from_secs(host_interval)).await;
            }
        });
    }

    {
        let state = state.clone();
        tokio::spawn(async move {
            loop {
                let result = {
                    let docker = state.docker.lock().unwrap();
                    (docker.info(), docker.containers(), docker.gpu())
                };
                *state.docker_cache.lock().unwrap() = Some(result);
                tokio::time::sleep(Duration::from_secs(docker_interval)).await;
            }
        });
    }

    {
        let state = state.clone();
        tokio::spawn(async move {
            loop {
                let gpu = {
                    let docker = state.docker.lock().unwrap();
                    docker.gpu()
                };
                if let Some(g) = &gpu {
                    let mut stats = state.gpu_stats.lock().unwrap();
                    stats.samples += 1;
                    if let Some(t) = g.temp_c {
                        stats.temp_min = Some(stats.temp_min.map(|m| m.min(t)).unwrap_or(t));
                        stats.temp_max = Some(stats.temp_max.map(|m| m.max(t)).unwrap_or(t));
                    }
                    if let Some(u) = g.util_pct {
                        stats.util_min = Some(stats.util_min.map(|m| m.min(u)).unwrap_or(u));
                        stats.util_max = Some(stats.util_max.map(|m| m.max(u)).unwrap_or(u));
                    }
                    if let (Some(u), Some(t)) = (g.mem_used_mib, g.mem_total_mib) {
                        if t > 0.0 {
                            let pct = u / t * 100.0;
                            stats.mem_min_pct = Some(stats.mem_min_pct.map(|m| m.min(pct)).unwrap_or(pct));
                            stats.mem_max_pct = Some(stats.mem_max_pct.map(|m| m.max(pct)).unwrap_or(pct));
                        }
                    }
                }
                *state.gpu_cache.lock().unwrap() = gpu;
                tokio::time::sleep(Duration::from_secs(gpu_interval)).await;
            }
        });
    }

    let app = Router::new()
        .route("/", get(index))
        .route("/healthz", get(healthz))
        .route("/app.js", get(app_js))
        .route("/app.css", get(app_css))
        .route("/favicon.ico", get(favicon))
        .route("/api/login", post(login_handler))
        .route("/api/logout", post(logout_handler))
        .route("/api/snapshot", get(snapshot_handler))
        .route("/api/stream", get(stream_handler))
        .route("/api/files", get(files_handler))
        .route("/api/containers/{id}/{action}", post(container_action))
        .route("/api/stacks", get(stacks_handler))
        .route("/api/stacks/{project}/yaml", get(stack_yaml_handler))
        .route("/api/stacks/validate", post(stack_validate_handler))
        .route("/api/stacks/save", post(stack_save_handler))
        .route("/api/stacks/{project}/deploy", post(stack_deploy_handler))
        .route("/api/stacks/templates", get(stack_templates_handler))
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware))
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8888".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .expect("cannot listen on port");
    println!("vigil-monitor listening on 0.0.0.0:{}", port);
    axum::serve(listener, app).await.unwrap();
}
