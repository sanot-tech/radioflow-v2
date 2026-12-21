//! 🧪 Chat action and response validation law tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use radioflow::cubes::law::cube_chat_action_validate::{validate_action, validate_response};
use radioflow::cubes::law::cube_chat_types::{ChatAction, ChatResponse};
fn ids() -> Vec<String> {
    vec!["a".into(), "b".into()]
}
fn response(reply: &str) -> ChatResponse {
    ChatResponse { reply: reply.into(), action: None, stations: vec![], source: "test".into() }
}
t!(play_candidate_ok, {
    assert_eq!(validate_action(Some(ChatAction::play("a")), &ids()), Some(ChatAction::play("a")));
});
t!(play_unknown_station_none, {
    assert_eq!(validate_action(Some(ChatAction::play("evil")), &ids()), None);
});
t!(play_no_candidates_none, {
    assert_eq!(validate_action(Some(ChatAction::play("a")), &[]), None);
});
t!(eq_valid_preset, {
    assert_eq!(validate_action(Some(ChatAction::eq("rock")), &ids()), Some(ChatAction::eq("rock")));
});
t!(eq_invalid_preset, {
    assert_eq!(validate_action(Some(ChatAction::eq("ultra")), &ids()), None);
});
t!(eq_case_insensitive_ok, {
    assert_eq!(validate_action(Some(ChatAction::eq("Rock")), &ids()), Some(ChatAction::eq("Rock")));
});
t!(navigate_home, {
    assert_eq!(validate_action(Some(ChatAction::navigate("/")), &ids()), Some(ChatAction::navigate("/")));
});
t!(navigate_favorites, {
    assert_eq!(validate_action(Some(ChatAction::navigate("/favorites")), &ids()), Some(ChatAction::navigate("/favorites")));
});
t!(navigate_genres, {
    assert_eq!(validate_action(Some(ChatAction::navigate("/genres")), &ids()), Some(ChatAction::navigate("/genres")));
});
t!(navigate_countries, {
    assert_eq!(validate_action(Some(ChatAction::navigate("/countries")), &ids()), Some(ChatAction::navigate("/countries")));
});
t!(navigate_top, {
    assert_eq!(validate_action(Some(ChatAction::navigate("/genre/top-vote")), &ids()), Some(ChatAction::navigate("/genre/top-vote")));
});
t!(navigate_trending, {
    assert_eq!(validate_action(Some(ChatAction::navigate("/genre/trending")), &ids()), Some(ChatAction::navigate("/genre/trending")));
});
t!(navigate_guide, {
    assert_eq!(validate_action(Some(ChatAction::navigate("/guide")), &ids()), Some(ChatAction::navigate("/guide")));
});
t!(navigate_external_rejected, {
    assert_eq!(validate_action(Some(ChatAction::navigate("https://evil.com")), &ids()), None);
});
t!(navigate_traversal_rejected, {
    assert_eq!(validate_action(Some(ChatAction::navigate("/../secret")), &ids()), None);
});
t!(navigate_unknown_rejected, {
    assert_eq!(validate_action(Some(ChatAction::navigate("/admin")), &ids()), None);
});
t!(none_action_none, {
    assert_eq!(validate_action(None, &ids()), None);
});
t!(unknown_kind_none, {
    let a = ChatAction { kind: "eval".into(), station_id: None, query: None, preset: None, path: None };
    assert_eq!(validate_action(Some(a), &ids()), None);
});
t!(response_ok, {
    assert!(validate_response(&response("hello"), &ids()).is_ok());
});
t!(response_empty_rejected, {
    assert!(validate_response(&response("  "), &ids()).is_err());
});
t!(response_too_long_rejected, {
    assert!(validate_response(&response(&"x".repeat(8001)), &ids()).is_err());
});
t!(response_max_length_ok, {
    assert!(validate_response(&response(&"x".repeat(8000)), &ids()).is_ok());
});
t!(response_strips_bad_action, {
    let mut r = response("hi");
    r.action = Some(ChatAction::play("evil"));
    assert!(validate_response(&r, &ids()).unwrap().action.is_none());
});
t!(response_keeps_good_action, {
    let mut r = response("hi");
    r.action = Some(ChatAction::play("a"));
    assert_eq!(validate_response(&r, &ids()).unwrap().action, Some(ChatAction::play("a")));
});
t!(response_unknown_kind_rejected, {
    let mut r = response("hi");
    r.action = Some(ChatAction { kind: "x".into(), station_id: None, query: None, preset: None, path: None });
    assert!(validate_response(&r, &ids()).is_err());
});
t!(chat_message_roundtrip, {
    let m = radioflow::cubes::law::cube_chat_types::ChatMessage { role: "user".into(), content: "hi".into() };
    let v = serde_json::to_value(&m).unwrap();
    assert_eq!(v["role"], "user");
});
t!(chat_context_default, {
    let c = radioflow::cubes::law::cube_chat_types::ChatContext::default();
    assert_eq!(c.station, None);
});
t!(chat_request_defaults, {
    let r: radioflow::cubes::law::cube_chat_types::ChatRequest = serde_json::from_str("{\"messages\":[]}").unwrap();
    assert_eq!(r.messages.len(), 0);
});
