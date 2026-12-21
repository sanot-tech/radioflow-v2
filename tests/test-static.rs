//! 🧪 Static UI + security boundary tests: embedded assets, signed relay rejection.
mod support;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use support::{test_app, test_state};
use tower::ServiceExt;

async fn get(app: axum::Router, path: &str) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let req = Request::builder().method("GET").uri(path).body(Body::empty()).expect("req");
    let res = app.oneshot(req).await.expect("res");
    let status = res.status();
    let headers = res.headers().clone();
    let body = axum::body::to_bytes(res.into_body(), 2 * 1024 * 1024).await.expect("body").to_vec();
    (status, headers, body)
}
#[tokio::test]
async fn index_is_html_and_has_shell() {
    let (status, headers, body) = get(test_app(), "/").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()), Some("text/html; charset=utf-8"));
    let html = String::from_utf8_lossy(&body);
    assert!(html.contains("id=\"rf-app\""));
    assert!(html.contains("type=\"module\""));
}
#[tokio::test]
async fn main_js_served_as_module() {
    let (status, headers, body) = get(test_app(), "/ui/main.js").await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").contains("javascript"));
    assert!(String::from_utf8_lossy(&body).contains("initRouter"));
}
#[tokio::test]
async fn css_cube_served() {
    let (status, _, _) = get(test_app(), "/ui/styles/cube-tokens.css").await;
    assert_eq!(status, StatusCode::OK);
}
#[tokio::test]
async fn manifest_and_sw_served() {
    assert_eq!(get(test_app(), "/manifest.webmanifest").await.0, StatusCode::OK);
    assert_eq!(get(test_app(), "/sw.js").await.0, StatusCode::OK);
    assert_eq!(get(test_app(), "/favicon.svg").await.0, StatusCode::OK);
}
#[tokio::test]
async fn unknown_asset_is_404() {
    assert_eq!(get(test_app(), "/ui/does-not-exist.js").await.0, StatusCode::NOT_FOUND);
}
#[tokio::test]
async fn path_traversal_is_404() {
    let (status, _, _) = get(test_app(), "/ui/../Cargo.toml").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
#[tokio::test]
async fn relay_bad_token_is_400() {
    let (status, _, _) = get(test_app(), "/s/not-a-valid-token").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn relay_private_url_token_is_blocked() {
    let signer = radioflow::cubes::gate::cube_token::TokenSigner::new("test-secret");
    let token = signer.sign("http://127.0.0.1:9000/secret");
    let (status, _, body) = get(test_state().into_router_for_test(), &format!("/s/{token}")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(String::from_utf8_lossy(&body).contains("blocked"));
}
trait IntoRouter {
    fn into_router_for_test(self) -> axum::Router;
}
impl IntoRouter for radioflow::AppState {
    fn into_router_for_test(self) -> axum::Router {
        radioflow::build_router(self)
    }
}
#[tokio::test]
async fn bad_image_token_is_400() {
    let (status, _, _) = get(test_app(), "/img/not-a-valid-token").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn media_responses_are_never_gzip_encoded() {
    let req = Request::builder().method("GET").uri("/test/tone.wav").header(header::ACCEPT_ENCODING, "gzip, br").body(Body::empty()).expect("req");
    let res = test_app().oneshot(req).await.expect("res");
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res.headers().get(header::CONTENT_ENCODING).is_none(), "audio must stream uncompressed");
    let req = Request::builder().method("GET").uri("/").header(header::ACCEPT_ENCODING, "gzip").body(Body::empty()).expect("req");
    let res = test_app().oneshot(req).await.expect("res");
    assert_eq!(res.headers().get(header::CONTENT_ENCODING).and_then(|v| v.to_str().ok()), Some("gzip"));
}
