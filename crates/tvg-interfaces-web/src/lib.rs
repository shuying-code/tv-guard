use tvg_domain::state::{AppState, PreviewSubscription}; // 引入模块 tvg_domain::state::
use axum::{ // 引入模块 axum::
    Json, Router, // 构造或分支 Json
    body::Body, // 字段/参数 body
    extract::{Query, State}, // 字段/参数 extract
    http::{HeaderMap, StatusCode}, // 字段/参数 http
    response::{Html, IntoResponse, Response}, // 字段/参数 response
    routing::{get, post}, // 字段/参数 routing
}; // 结束代码块
use bytes::Bytes; // 引入模块 bytes::Bytes
use serde::Deserialize; // 引入模块 serde::Deserialize
use serde_json::json; // 引入模块 serde_json::json
use std::sync::Arc; // 引入模块 std::sync::Arc
use std::time::Duration; // 引入模块 std::time::Duration

pub async fn serve(listener: tokio::net::TcpListener, state: Arc<AppState>) -> anyhow::Result<()> { // 定义公开异步函数 serve
    let app = Router::new() // 绑定变量 app
        .route("/", get(index)) // 调用方法 route
        .route("/api/status", get(status)) // 调用方法 route
        .route("/api/config", get(config)) // 调用方法 route
        .route("/api/events", get(events)) // 调用方法 route
        .route("/api/stream.mjpg", get(stream)) // 调用方法 route
        .route("/api/arm", post(arm)) // 调用方法 route
        .route("/api/disarm", post(disarm)) // 调用方法 route
        .route("/api/parent", post(parent_mode)) // 调用方法 route
        .route("/api/parent/clear", post(parent_clear)) // 调用方法 route
        .route("/api/zone", post(zone)) // 调用方法 route
        .route("/api/test/voice", post(test_voice)) // 调用方法 route
        .route("/api/test/pause", post(test_pause)) // 调用方法 route
        .route("/api/test/block", post(test_block)) // 调用方法 route
        .route("/api/test/resume", post(test_resume)) // 调用方法 route
        .with_state(state); // 调用方法 with_state
    axum::serve(listener, app).await?; // 字段/参数 axum
    Ok(()) // 返回成功结果
} // 结束代码块

async fn index() -> Html<&'static str> { // 定义异步函数 index
    Html(include_str!("../../../assets/dashboard.html")) // 调用 Html
} // 结束代码块

#[derive(Deserialize)] // 派生常用特征实现
struct StreamQuery { // 定义结构体 StreamQuery
    token: Option<String>, // 字段/参数 token
} // 结束代码块

#[derive(Deserialize)] // 派生常用特征实现
struct EventsQuery { // 定义结构体 EventsQuery
    limit: Option<usize>, // 字段/参数 limit
} // 结束代码块

fn authorized(state: &AppState, headers: &HeaderMap) -> bool { // 定义函数 authorized
    let token = state.config.read().web.auth_token.clone(); // 绑定变量 token
    if token.trim().is_empty() { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    headers // 执行语句
        .get("authorization") // 调用方法 get
        .and_then(|value| value.to_str().ok()) // 映射转换值
        .map(|value| value == format!("Bearer {token}")) // 映射转换值
        .unwrap_or(false) // 调用方法 unwrap_or
} // 结束代码块

fn unauthorized() -> Response { // 定义函数 unauthorized
    (StatusCode::UNAUTHORIZED, "unauthorized").into_response() // 执行语句
} // 结束代码块

async fn status(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response { // 定义异步函数 status
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    Json(state.snapshot()).into_response() // 调用 Json
} // 结束代码块

async fn config(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response { // 定义异步函数 config
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    Json(state.config.read().redacted()).into_response() // 调用 Json
} // 结束代码块

async fn events( // 定义异步函数 events
    State(state): State<Arc<AppState>>, // 调用 State
    headers: HeaderMap, // 字段/参数 headers
    Query(query): Query<EventsQuery>, // 调用 Query
) -> Response { // 执行语句
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    Json(state.events.recent(query.limit.unwrap_or(50).min(300))).into_response() // 调用 Json
} // 结束代码块

async fn stream(State(state): State<Arc<AppState>>, Query(query): Query<StreamQuery>) -> Response { // 定义异步函数 stream
    let token = state.config.read().web.auth_token.clone(); // 绑定变量 token
    if !token.trim().is_empty() && query.token.as_deref() != Some(token.as_str()) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    let stream = async_stream::stream! { // 绑定变量 stream
        let _subscription = PreviewSubscription::new(state.clone()); // 绑定变量 _subscription
        let mut generation = state.subscribe_jpeg(); // 声明可变变量 generation
        let first = state.latest_jpeg(); // 绑定变量 first
        if !first.is_empty() { // 条件判断
            let header = format!( // 绑定变量 header
                "--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n", // 执行语句
                first.len() // 执行语句
            ); // 执行语句
            yield Ok::<Bytes, std::io::Error>(Bytes::from(header)); // 执行语句
            yield Ok(Bytes::copy_from_slice(&first)); // 执行语句
            yield Ok(Bytes::from_static(b"\r\n")); // 执行语句
        } // 结束代码块
        loop { // 持续循环
            if generation.changed().await.is_err() { // 条件判断
                break; // 跳出循环
            } // 结束代码块
            let jpeg = state.latest_jpeg(); // 绑定变量 jpeg
            if jpeg.is_empty() { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            let header = format!( // 绑定变量 header
                "--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n", // 执行语句
                jpeg.len() // 执行语句
            ); // 执行语句
            yield Ok::<Bytes, std::io::Error>(Bytes::from(header)); // 执行语句
            yield Ok(Bytes::copy_from_slice(&jpeg)); // 执行语句
            yield Ok(Bytes::from_static(b"\r\n")); // 执行语句
        } // 结束代码块
    }; // 结束代码块
    Response::builder() // 执行语句
        .status(StatusCode::OK) // 调用方法 status
        .header("Content-Type", "multipart/x-mixed-replace; boundary=frame") // 调用方法 header
        .header("Cache-Control", "no-store") // 调用方法 header
        .body(Body::from_stream(stream)) // 调用方法 body
        .unwrap() // 提取结果值
} // 结束代码块

#[derive(Deserialize)] // 派生常用特征实现
struct ZoneRequest { // 定义结构体 ZoneRequest
    polygon: Vec<[f32; 2]>, // 字段/参数 polygon
} // 结束代码块

async fn zone( // 定义异步函数 zone
    State(state): State<Arc<AppState>>, // 调用 State
    headers: HeaderMap, // 字段/参数 headers
    Json(request): Json<ZoneRequest>, // 调用 Json
) -> Response { // 执行语句
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    if request.polygon.len() < 3 // 条件判断
        || request // 执行语句
            .polygon // 调用方法 polygon
            .iter() // 调用方法 iter
            .any(|point| !(0.0..=1.0).contains(&point[0]) || !(0.0..=1.0).contains(&point[1])) // 调用方法 any
    { // 开始代码块
        return (StatusCode::BAD_REQUEST, "polygon 至少 3 个点且坐标在 0..1").into_response(); // 返回结果
    } // 结束代码块
    let mut updated = state.config().as_ref().clone(); // 声明可变变量 updated
    updated.zone.polygon = request.polygon; // 赋值 updated.zone.polygon
    let to_save = updated.clone(); // 绑定变量 to_save
    let save_path = state.config_path.clone(); // 绑定变量 save_path
    let save_result = tokio::task::spawn_blocking(move || to_save.save(&save_path)).await; // 绑定变量 save_result
    match save_result { // 模式匹配分支
        Ok(Ok(())) => {} // 返回成功结果
        Ok(Err(error)) => { // 返回成功结果
            return ( // 返回结果
                StatusCode::INTERNAL_SERVER_ERROR, // 执行语句
                format!("保存配置失败: {error:#}"), // 格式化字符串
            ) // 结束代码块
                .into_response(); // 调用方法 into_response
        } // 结束代码块
        Err(error) => { // 返回错误结果
            return ( // 返回结果
                StatusCode::INTERNAL_SERVER_ERROR, // 执行语句
                format!("保存配置任务失败: {error}"), // 格式化字符串
            ) // 结束代码块
                .into_response(); // 调用方法 into_response
        } // 结束代码块
    } // 结束代码块
    let mut config = state.config.write(); // 声明可变变量 config
    *config = Arc::new(updated); // 赋值 *config
    drop(config); // 调用 drop
    state.push_event("info", "config", "近区多边形已更新"); // 执行语句
    Json(json!({"ok": true})).into_response() // 调用 Json
} // 结束代码块

async fn arm(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response { // 定义异步函数 arm
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    state.set_armed(true); // 执行语句
    state.push_event("info", "control", "手动布防"); // 执行语句
    Json(json!({"ok": true, "armed": true})).into_response() // 调用 Json
} // 结束代码块

async fn disarm(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response { // 定义异步函数 disarm
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    state.set_armed(false); // 执行语句
    state.push_event("info", "control", "手动撤防"); // 执行语句
    Json(json!({"ok": true, "armed": false})).into_response() // 调用 Json
} // 结束代码块

#[derive(Deserialize)] // 派生常用特征实现
struct ParentRequest { // 定义结构体 ParentRequest
    minutes: Option<u64>, // 字段/参数 minutes
} // 结束代码块

async fn parent_mode( // 定义异步函数 parent_mode
    State(state): State<Arc<AppState>>, // 调用 State
    headers: HeaderMap, // 字段/参数 headers
    Json(request): Json<ParentRequest>, // 调用 Json
) -> Response { // 执行语句
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    let minutes = request.minutes.unwrap_or(30).clamp(1, 720); // 绑定变量 minutes
    state.set_parent_mode(Duration::from_secs(minutes * 60)); // 执行语句
    state.push_event("info", "control", format!("家长模式 {minutes} 分钟")); // 执行语句
    Json(json!({"ok": true, "minutes": minutes})).into_response() // 调用 Json
} // 结束代码块

async fn parent_clear(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response { // 定义异步函数 parent_clear
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    state.clear_parent_mode(); // 执行语句
    state.push_event("info", "control", "退出家长模式"); // 执行语句
    Json(json!({"ok": true})).into_response() // 调用 Json
} // 结束代码块

async fn test_voice(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response { // 定义异步函数 test_voice
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    state // 执行语句
        .voice // 调用方法 voice
        .speak("测试语音：小朋友，离电视远一点，保护眼睛哦。"); // 调用方法 speak
    state.push_event("info", "test", "测试语音"); // 执行语句
    Json(json!({"ok": true})).into_response() // 调用 Json
} // 结束代码块

async fn test_pause(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response { // 定义异步函数 test_pause
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    let results = state.tv.pause_all().await; // 绑定变量 results
    state.push_event("info", "test", "测试暂停电视"); // 执行语句
    Json(json!({"ok": results.iter().all(|r| r.is_ok()), "count": results.len()})).into_response() // 调用 Json
} // 结束代码块

async fn test_block(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response { // 定义异步函数 test_block
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    let results = state.tv.block_all().await; // 绑定变量 results
    state.push_event("info", "test", "测试遮挡电视"); // 执行语句
    Json(json!({"ok": results.iter().all(|r| r.is_ok()), "count": results.len()})).into_response() // 调用 Json
} // 结束代码块

async fn test_resume(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response { // 定义异步函数 test_resume
    if !authorized(&state, &headers) { // 条件判断
        return unauthorized(); // 返回结果
    } // 结束代码块
    let results = state.tv.resume_all().await; // 绑定变量 results
    state.push_event("info", "test", "测试恢复电视"); // 执行语句
    Json(json!({"ok": results.iter().all(|r| r.is_ok()), "count": results.len()})).into_response() // 调用 Json
} // 结束代码块
