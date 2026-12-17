use llmserde_typed::{
    from_llm, from_llm_with, impl_from_llm, CandidateSelection, FromLlm, ParseConfig,
};
use serde::de::DeserializeOwned;
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
struct Action {
    tool: String,
    args: Vec<String>,
}

impl FromLlm for Action {}

#[test]
fn from_llm_parses_fenced_json() {
    let raw = "```json\n{\"tool\":\"read_file\",\"args\":[\"Cargo.toml\",],}\n```";

    let action: Action = from_llm(raw).expect("should parse");

    assert_eq!(
        action,
        Action {
            tool: "read_file".to_owned(),
            args: vec!["Cargo.toml".to_owned()],
        }
    );
}

#[test]
fn trait_matches_function() {
    let raw = "{\"tool\":\"read_file\",\"args\":[\"src/lib.rs\"]}";

    let via_fn: Action = from_llm(raw).expect("function should parse");
    let via_trait = Action::from_llm(raw).expect("trait should parse");

    assert_eq!(via_fn, via_trait);
}

#[test]
fn from_llm_with_honors_candidate_selection() {
    let raw = r#"draft: {"tool":"draft","args":[]} final: {"tool":"ship","args":[]}"#;
    let mut config = ParseConfig::default();
    config.candidate_selection = CandidateSelection::Last;

    let action: Action = from_llm_with(raw, config).expect("last candidate should parse");

    assert_eq!(action.tool, "ship");
}

#[test]
fn sanitize_error_helpers_pass_through() {
    let err = from_llm::<Action>(r#"{"tool":,"args":[]}"#).expect_err("should fail to parse");

    assert_eq!(err.kind(), "parse_failed");
    assert!(err.should_retry());
    assert_eq!(err.sanitized_input(), Some(r#"{"tool":,"args":[]}"#));
}

#[derive(Debug, Deserialize, PartialEq)]
struct LastWins {
    tool: String,
}

impl FromLlm for LastWins {
    fn parse_config() -> ParseConfig {
        let mut config = ParseConfig::default();
        config.candidate_selection = CandidateSelection::Last;
        config
    }
}

#[test]
fn per_type_parse_config_overrides_the_default() {
    let raw = r#"draft: {"tool":"draft"} final: {"tool":"ship"}"#;

    // Default selection refuses ambiguity; only the explicit policy chooses.
    assert_eq!(
        from_llm::<LastWins>(raw).unwrap_err().kind(),
        "ambiguous_candidates"
    );

    // ...while the type's own config selects the last one. This is exactly what
    // the blanket impl made impossible.
    assert_eq!(
        LastWins::from_llm(raw).expect("trait should parse").tool,
        "ship"
    );
}

#[test]
fn from_llm_with_bypasses_the_per_type_config() {
    let raw = r#"draft: {"tool":"draft"} final: {"tool":"ship"}"#;

    let explicit = LastWins::from_llm_with(
        raw,
        ParseConfig::default().with_candidate_selection(CandidateSelection::First),
    )
    .expect("explicit config should parse");

    assert_eq!(explicit.tool, "draft");
}

#[derive(Debug, Deserialize, PartialEq)]
struct Summary {
    text: String,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Note {
    body: String,
}

impl_from_llm!(Summary, Note);

#[test]
fn impl_from_llm_covers_several_types() {
    assert_eq!(
        Summary::from_llm(r#"{"text":"ok"}"#).expect("summary").text,
        "ok"
    );
    assert_eq!(Note::from_llm(r#"{"body":"hi"}"#).expect("note").body, "hi");
}

#[derive(Debug, Deserialize, PartialEq)]
struct Envelope<T> {
    result: T,
}

impl_from_llm!(<T> Envelope<T> where T: DeserializeOwned);

#[test]
fn impl_from_llm_covers_generic_types() {
    let envelope: Envelope<u32> = Envelope::from_llm(r#"{"result":7}"#).expect("envelope");

    assert_eq!(envelope.result, 7);
}

#[test]
fn typed_report_carries_recovery_and_opaque_type_boundary() {
    let raw = "{\"tool\":\"read\",\"args\":[\"a\"";
    let result = llmserde_typed::from_llm_with_report::<Action>(
        raw,
        ParseConfig::new().with_repair_truncated(true),
    )
    .unwrap();
    assert_eq!(result.value.tool, "read");
    assert_eq!(result.report.disposition, "recovered");
    assert_eq!(result.report.outcome["was_repaired"], true);
    assert_eq!(result.report.preservation["status"], "unknown");
    assert!(Action::from_llm_with_report("{\"tool\":1}").is_err());
}
