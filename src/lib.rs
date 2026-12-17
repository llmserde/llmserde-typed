#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! # llmserde-typed
//!
//! Smallest typed entry points over [`llmserde`].
//!
//! `llmserde-typed` is intentionally tiny:
//!
//! - it delegates all parsing to `llmserde`
//! - it reuses `ParseConfig` and `SanitizeError` directly
//! - it does not own schema generation, provider logic, streaming, or runtime orchestration
//!
//! Use `from_llm_with_report` to retain acceptance evidence. Reach for
//! `llmserde` directly for the lower-level extraction and SSE surfaces.
//!
//! ## Examples
//!
//! ```rust
//! use llmserde_typed::FromLlm;
//! use serde::Deserialize;
//!
//! #[derive(Debug, Deserialize, PartialEq)]
//! struct Action {
//!     tool: String,
//!     args: Vec<String>,
//! }
//!
//! // One line opts a type into the trait; see `FromLlm` for why this is not
//! // a blanket impl, and `impl_from_llm!` for covering several types at once.
//! impl FromLlm for Action {}
//!
//! let raw = r#"Sure:
//! ```json
//! {"tool":"read_file","args":["Cargo.toml",],}
//! ```"#;
//!
//! let action = Action::from_llm(raw)?;
//! assert_eq!(action.tool, "read_file");
//! # Ok::<(), llmserde_typed::SanitizeError>(())
//! ```
//!
//! ```rust
//! use llmserde_typed::{from_llm_with, CandidateSelection, ParseConfig};
//! use serde::Deserialize;
//!
//! #[derive(Debug, Deserialize, PartialEq)]
//! struct Action {
//!     tool: String,
//! }
//!
//! let raw = r#"draft: {"tool":"draft"} final: {"tool":"ship"}"#;
//! let mut config = ParseConfig::default();
//! config.candidate_selection = CandidateSelection::Last;
//! let action: Action = from_llm_with(raw, config)?;
//!
//! assert_eq!(action.tool, "ship");
//! # Ok::<(), llmserde_typed::SanitizeError>(())
//! ```

use serde::de::DeserializeOwned;

pub use llmserde::{
    Acceptance, AcceptanceReport, CandidateSelection, ParseConfig, ParseOutcome, ParseRejection,
    SanitizeError,
};

/// Recommended evidence-carrying path. Custom type conversion remains opaque.
///
/// ```
/// use llmserde_typed::{from_llm_with_report, ParseConfig};
/// #[derive(serde::Deserialize)]
/// #[serde(deny_unknown_fields)]
/// struct Answer { count: u32 }
/// let result = from_llm_with_report::<Answer>(r#"prefix {"count":2,}"#, ParseConfig::new())?;
/// assert_eq!(result.value.count, 2);
/// assert_eq!(result.report.preservation["status"], "unknown");
/// assert!(from_llm_with_report::<Answer>(r#"{"count":"two"}"#, ParseConfig::new()).is_err());
/// # Ok::<(), Box<llmserde_typed::ParseRejection>>(())
/// ```
pub fn from_llm_with_report<T: DeserializeOwned>(
    raw: &str,
    config: ParseConfig,
) -> Result<Acceptance<T>, Box<ParseRejection>> {
    llmserde::parse_with_report(raw, config)
}

/// Carry the original core outcome without discarding its recovery flags.
pub fn from_llm_with_outcome<T: DeserializeOwned>(
    raw: &str,
    config: ParseConfig,
) -> Result<ParseOutcome<T>, SanitizeError> {
    llmserde::JsonSanitizer::with_config(config).parse_with_outcome(raw)
}

/// Value-only convenience using the defaults; discards acceptance evidence.
/// Use [`from_llm_with_report`] for the recommended report-returning path.
pub fn from_llm<T: DeserializeOwned>(raw: &str) -> Result<T, SanitizeError> {
    llmserde::parse_llm_json(raw)
}

/// Value-only convenience with a caller configuration; discards acceptance evidence.
pub fn from_llm_with<T: DeserializeOwned>(
    raw: &str,
    config: ParseConfig,
) -> Result<T, SanitizeError> {
    llmserde::JsonSanitizer::with_config(config).parse(raw)
}

/// Opt-in trait for the ergonomic type-driven parsing path.
///
/// Implement it for your own types — the body is empty, because every method
/// has a default:
///
/// ```rust
/// use llmserde_typed::FromLlm;
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct Action {
///     tool: String,
/// }
///
/// impl FromLlm for Action {}
///
/// let action = Action::from_llm(r#"{"tool":"read_file"}"#)?;
/// assert_eq!(action.tool, "read_file");
/// # Ok::<(), llmserde_typed::SanitizeError>(())
/// ```
///
/// Use [`impl_from_llm!`] to cover several types at once.
///
/// # Why this is not a blanket impl
///
/// An earlier design carried `impl<T: DeserializeOwned> FromLlm for T`, which
/// removed the one-line impl above. It also made per-type behaviour
/// permanently impossible: coherence forbids a downstream `impl FromLlm for
/// MyType` once a blanket impl covers it, and the blanket could never be
/// removed afterwards without breaking every call site.
///
/// The one line buys the [`parse_config`] hook, which is the point: a type
/// that knows how its model behaves can say so once, and every
/// `MyType::from_llm(..)` call site picks it up.
///
/// ```rust
/// use llmserde_typed::{CandidateSelection, FromLlm, ParseConfig};
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct FinalAnswer {
///     tool: String,
/// }
///
/// impl FromLlm for FinalAnswer {
///     // This model drafts before it commits; take the last object, not the first.
///     fn parse_config() -> ParseConfig {
///         let mut config = ParseConfig::default();
///         config.candidate_selection = CandidateSelection::Last;
///         config
///     }
/// }
///
/// let raw = r#"draft: {"tool":"draft"} final: {"tool":"ship"}"#;
/// assert_eq!(FinalAnswer::from_llm(raw)?.tool, "ship");
/// # Ok::<(), llmserde_typed::SanitizeError>(())
/// ```
///
/// [`parse_config`]: FromLlm::parse_config
pub trait FromLlm: DeserializeOwned + Sized {
    /// Configuration [`from_llm`] uses for this type.
    ///
    /// Defaults to [`ParseConfig::default`]. Override it to bind parsing
    /// behaviour to the type rather than repeating it at every call site.
    ///
    /// [`from_llm`]: FromLlm::from_llm
    #[must_use]
    fn parse_config() -> ParseConfig {
        ParseConfig::default()
    }

    /// Parse with a serializable partial acceptance report.
    fn from_llm_with_report(raw: &str) -> Result<Acceptance<Self>, Box<ParseRejection>> {
        crate::from_llm_with_report(raw, Self::parse_config())
    }

    /// Parse `Self` from raw LLM output using [`Self::parse_config`].
    fn from_llm(raw: &str) -> Result<Self, SanitizeError> {
        crate::from_llm_with(raw, Self::parse_config())
    }

    /// Parse `Self` from raw LLM output using a caller-supplied `ParseConfig`,
    /// bypassing [`Self::parse_config`].
    fn from_llm_with(raw: &str, config: ParseConfig) -> Result<Self, SanitizeError> {
        crate::from_llm_with(raw, config)
    }
}

/// Implement [`FromLlm`] with default behaviour for one or more types.
///
/// ```rust
/// use llmserde_typed::{impl_from_llm, FromLlm};
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct Action {
///     tool: String,
/// }
/// #[derive(Deserialize)]
/// struct Summary {
///     text: String,
/// }
///
/// impl_from_llm!(Action, Summary);
///
/// assert_eq!(Action::from_llm(r#"{"tool":"ls"}"#)?.tool, "ls");
/// assert_eq!(Summary::from_llm(r#"{"text":"ok"}"#)?.text, "ok");
/// # Ok::<(), llmserde_typed::SanitizeError>(())
/// ```
///
/// Generic types are written with their parameters and an optional `where`
/// clause, as in a normal `impl`:
///
/// ```rust
/// use llmserde_typed::{impl_from_llm, FromLlm};
/// use serde::de::DeserializeOwned;
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct Envelope<T> {
///     result: T,
/// }
///
/// impl_from_llm!(<T> Envelope<T> where T: DeserializeOwned);
///
/// let envelope: Envelope<u32> = Envelope::from_llm(r#"{"result":7}"#)?;
/// assert_eq!(envelope.result, 7);
/// # Ok::<(), llmserde_typed::SanitizeError>(())
/// ```
#[macro_export]
macro_rules! impl_from_llm {
    (<$($generic:ident),+ $(,)?> $ty:ty $(where $($where_clause:tt)+)?) => {
        impl <$($generic),+> $crate::FromLlm for $ty $(where $($where_clause)+)? {}
    };
    ($ty:ty where $($where_clause:tt)+) => {
        impl $crate::FromLlm for $ty where $($where_clause)+ {}
    };
    ($($ty:ty),+ $(,)?) => {
        $(impl $crate::FromLlm for $ty {})+
    };
}
