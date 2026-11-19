//! JSON Lines ワイヤプロトコルの統合テスト。

use harness_seed::{ReActLoop, SessionPromptPolicy, SimpleRuleBrain, WIRE_VERSION};
use serde_json::Value;

#[test]
fn wire_turn_and_session_clear() {
    let mut react = ReActLoop::with_defaults(SimpleRuleBrain::new());

    let turn_out = react
        .handle_wire_json(r#"{"type":"turn","user_input":"help"}"#)
        .unwrap();
    let turn: Value = serde_json::from_str(&turn_out).unwrap();
    assert_eq!(turn["version"], WIRE_VERSION);
    assert_eq!(turn["type"], "turn");
    assert_eq!(turn["ok"], true);
    assert_eq!(turn["session_turns"], 1);

    let clear_out = react
        .handle_wire_json(r#"{"type":"session_clear"}"#)
        .unwrap();
    let clear: Value = serde_json::from_str(&clear_out).unwrap();
    assert_eq!(clear["type"], "session_clear");
    assert_eq!(clear["session_turns"], 0);
}

#[test]
fn wire_session_export_import_round_trip() {
    let mut react = ReActLoop::with_defaults(SimpleRuleBrain::new());
    let _ = react
        .handle_wire_json(r#"{"type":"turn","user_input":"help"}"#)
        .unwrap();
    react
        .session
        .set_prompt_policy(SessionPromptPolicy::IncludePrior);

    let export_out = react
        .handle_wire_json(r#"{"type":"session_export"}"#)
        .unwrap();
    let export: Value = serde_json::from_str(&export_out).unwrap();
    assert_eq!(export["type"], "session_export");
    assert_eq!(export["ok"], true);

    let _ = react.handle_wire_json(r#"{"type":"session_clear"}"#).unwrap();
    assert_eq!(react.session.len(), 0);

    let import_req = serde_json::json!({
        "type": "session_import",
        "session": export["session"],
    });
    let import_out = react.handle_wire_json(&import_req.to_string()).unwrap();
    let import: Value = serde_json::from_str(&import_out).unwrap();
    assert_eq!(import["ok"], true);
    assert_eq!(import["session_turns"], 1);
    assert!(react.session.format_for_prompt().contains("help"));
}
