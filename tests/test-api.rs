//! 🧪 HTTP API contract tests through oneshot; stub ports only, no live network.
mod support;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use support::test_app;
use tower::ServiceExt;

async fn request(method: &str, path: &str, body: Option<&str>) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut builder = Request::builder().method(method).uri(path);
    if body.is_some() {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    let req = builder.body(body.map_or_else(Body::empty, |b| Body::from(b.to_owned()))).expect("request");
    let res = test_app().oneshot(req).await.expect("response");
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = axum::body::to_bytes(res.into_body(), 4 * 1024 * 1024).await.expect("body");
    (status, headers, bytes.to_vec())
}
#[tokio::test]
async fn health_reports_ok_and_counters() {
    let (status, _, body) = request("GET", "/api/health", None).await;
    assert_eq!(status, StatusCode::OK);
    let value: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(value["ok"], true);
    assert_eq!(value["streams_max"], 2);
    assert_eq!(value["streams_in_flight"], 0);
}
#[tokio::test]
async fn stations_lists_signed_stream() {
    let (status, _, body) = request("GET", "/api/stations?limit=5&q=radio", None).await;
    assert_eq!(status, StatusCode::OK);
    let value: serde_json::Value = serde_json::from_slice(&body).expect("json");
    let first = &value["stations"][0];
    assert_eq!(first["id"], "rf-test-tone");
    assert_eq!(first["stream"], "/test/tone.wav");
}
#[tokio::test]
async fn stations_handles_empty_result() {
    let (status, _, body) = request("GET", "/api/stations?q=empty", None).await;
    assert_eq!(status, StatusCode::OK);
    let value: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(value["stations"].as_array().expect("array").len(), 0);
}
#[tokio::test]
async fn chat_returns_reply_action_and_stations() {
    let payload = r#"{"messages":[{"role":"user","content":"play jazz"}],"context":{}}"#;
    let (status, _, body) = request("POST", "/api/chat", Some(payload)).await;
    assert_eq!(status, StatusCode::OK);
    let value: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(value["reply"], "Stub reply: try Smooth Jazz");
    assert_eq!(value["action"]["type"], "play");
    assert_eq!(value["action"]["station_id"], "rf-test-tone");
    assert_eq!(value["source"], "stub");
    assert_eq!(value["stations"][0]["id"], "rf-test-tone");
}
#[tokio::test]
async fn chat_rejects_empty_messages() {
    let (status, _, _) = request("POST", "/api/chat", Some(r#"{"messages":[]}"#)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn chat_rejects_only_assistant_messages() {
    let payload = r#"{"messages":[{"role":"assistant","content":"hi"}]}"#;
    let (status, _, _) = request("POST", "/api/chat", Some(payload)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn chat_rejects_long_message() {
    let long = "a".repeat(5000);
    let payload = serde_json::json!({"messages":[{"role":"user","content":long}]}).to_string();
    let (status, _, _) = request("POST", "/api/chat", Some(&payload)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn chat_rejects_too_many_messages() {
    let messages: Vec<_> = (0..45).map(|i| serde_json::json!({"role": if i == 0 {"user"} else {"assistant"}, "content":"x"})).collect();
    let payload = serde_json::json!({"messages": messages}).to_string();
    let (status, _, _) = request("POST", "/api/chat", Some(&payload)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn tone_serves_wav_header_and_length() {
    let (status, headers, body) = request("GET", "/test/tone.wav", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()), Some("audio/wav"));
    assert_eq!(&body[0..4], b"RIFF");
    assert_eq!(&body[8..12], b"WAVE");
    assert!(body.len() > 44 + 44_100 * 2);
}
#[tokio::test]
async fn genres_endpoint_returns_list() {
    let (status, _, body) = request("GET", "/api/genres", None).await;
    assert_eq!(status, StatusCode::OK);
    let value: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert!(value["genres"].is_array());
}
#[tokio::test]
async fn countries_endpoint_returns_list() {
    let (status, _, body) = request("GET", "/api/countries", None).await;
    assert_eq!(status, StatusCode::OK);
    let value: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert!(value["countries"].is_array());
}
