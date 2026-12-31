use tvg_domain::state::{AppState, PreviewSubscription};
use axum::{
    Json, Router,
    body::Body,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use bytes::Bytes;
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

pub async fn serve(listener: tokio::net::TcpListener, state: Arc<AppState>) -> anyhow::Result<()> {
    let app = Router::new()
        .route("/", get(index))
        .route("/api/status", get(status))
        .route("/api/config", get(config))
        .route("/api/events", get(events))
        .route("/api/stream.mjpg", get(stream))
        .route("/api/arm", post(arm))
        .route("/api/disarm", post(disarm))
        .route("/api/parent", post(parent_mode))
        .route("/api/parent/clear", post(parent_clear))
        .route("/api/zone", post(zone))
        .route("/api/test/voice", post(test_voice))
        .route("/api/test/pause", post(test_pause))
        .route("/api/test/block", post(test_block))
        .route("/api/test/resume", post(test_resume))
        .with_state(state);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../../../assets/dashboard.html"))
}

#[derive(Deserialize)]
struct StreamQuery {
    token: Option<String>,
}

#[derive(Deserialize)]
struct EventsQuery {
    limit: Option<usize>,
}

fn authorized(state: &AppState, headers: &HeaderMap) -> bool {
    let token = state.config.read().web.auth_token.clone();
    if token.trim().is_empty() {
        return true;
    }
    headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .map(|value| value == format!("Bearer {token}"))
        .unwrap_or(false)
}

fn unauthorized() -> Response {
    (StatusCode::UNAUTHORIZED, "unauthorized").into_response()
}

async fn status(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    Json(state.snapshot()).into_response()
}

async fn config(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    Json(state.config.read().redacted()).into_response()
}

async fn events(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<EventsQuery>,
) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    Json(state.events.recent(query.limit.unwrap_or(50).min(300))).into_response()
}

async fn stream(State(state): State<Arc<AppState>>, Query(query): Query<StreamQuery>) -> Response {
    let token = state.config.read().web.auth_token.clone();
    if !token.trim().is_empty() && query.token.as_deref() != Some(token.as_str()) {
        return unauthorized();
    }
    let stream = async_stream::stream! {
        let _subscription = PreviewSubscription::new(state.clone());
        let mut generation = state.subscribe_jpeg();
        let first = state.latest_jpeg();
        if !first.is_empty() {
            let header = format!(
                "--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                first.len()
            );
            yield Ok::<Bytes, std::io::Error>(Bytes::from(header));
            yield Ok(Bytes::copy_from_slice(&first));
            yield Ok(Bytes::from_static(b"\r\n"));
        }
        loop {
            if generation.changed().await.is_err() {
                break;
            }
            let jpeg = state.latest_jpeg();
            if jpeg.is_empty() {
                continue;
            }
            let header = format!(
                "--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                jpeg.len()
            );
            yield Ok::<Bytes, std::io::Error>(Bytes::from(header));
            yield Ok(Bytes::copy_from_slice(&jpeg));
            yield Ok(Bytes::from_static(b"\r\n"));
        }
    };
    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "multipart/x-mixed-replace; boundary=frame")
        .header("Cache-Control", "no-store")
        .body(Body::from_stream(stream))
        .unwrap()
}

#[derive(Deserialize)]
struct ZoneRequest {
    polygon: Vec<[f32; 2]>,
}

async fn zone(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<ZoneRequest>,
) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    if request.polygon.len() < 3
        || request
            .polygon
            .iter()
            .any(|point| !(0.0..=1.0).contains(&point[0]) || !(0.0..=1.0).contains(&point[1]))
    {
        return (StatusCode::BAD_REQUEST, "polygon 至少 3 个点且坐标在 0..1").into_response();
    }
    let mut updated = state.config().as_ref().clone();
    updated.zone.polygon = request.polygon;
    let to_save = updated.clone();
    let save_path = state.config_path.clone();
    let save_result = tokio::task::spawn_blocking(move || to_save.save(&save_path)).await;
    match save_result {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("保存配置失败: {error:#}"),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("保存配置任务失败: {error}"),
            )
                .into_response();
        }
    }
    let mut config = state.config.write();
    *config = Arc::new(updated);
    drop(config);
    state.push_event("info", "config", "近区多边形已更新");
    Json(json!({"ok": true})).into_response()
}

async fn arm(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    state.set_armed(true);
    state.push_event("info", "control", "手动布防");
    Json(json!({"ok": true, "armed": true})).into_response()
}

async fn disarm(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    state.set_armed(false);
    state.push_event("info", "control", "手动撤防");
    Json(json!({"ok": true, "armed": false})).into_response()
}

#[derive(Deserialize)]
struct ParentRequest {
    minutes: Option<u64>,
}

async fn parent_mode(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<ParentRequest>,
) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    let minutes = request.minutes.unwrap_or(30).clamp(1, 720);
    state.set_parent_mode(Duration::from_secs(minutes * 60));
    state.push_event("info", "control", format!("家长模式 {minutes} 分钟"));
    Json(json!({"ok": true, "minutes": minutes})).into_response()
}

async fn parent_clear(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    state.clear_parent_mode();
    state.push_event("info", "control", "退出家长模式");
    Json(json!({"ok": true})).into_response()
}

async fn test_voice(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    state
        .voice
        .speak("测试语音：小朋友，离电视远一点，保护眼睛哦。");
    state.push_event("info", "test", "测试语音");
    Json(json!({"ok": true})).into_response()
}

async fn test_pause(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    let results = state.tv.pause_all().await;
    state.push_event("info", "test", "测试暂停电视");
    Json(json!({"ok": results.iter().all(|r| r.is_ok()), "count": results.len()})).into_response()
}

async fn test_block(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    let results = state.tv.block_all().await;
    state.push_event("info", "test", "测试遮挡电视");
    Json(json!({"ok": results.iter().all(|r| r.is_ok()), "count": results.len()})).into_response()
}

async fn test_resume(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return unauthorized();
    }
    let results = state.tv.resume_all().await;
    state.push_event("info", "test", "测试恢复电视");
    Json(json!({"ok": results.iter().all(|r| r.is_ok()), "count": results.len()})).into_response()
}
