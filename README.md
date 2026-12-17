# llmserde-typed

**Smallest typed entry points over `llmserde`.**

> **Public source for 0.1.0.** Use the [source setup](CONTRIBUTING.md) while
> publication to crates.io is pending. See the [family release checklist](https://github.com/llmserde/llmserde/blob/main/docs/LAUNCH.md).

`llmserde-typed` exists for the narrow case where you want the intended
developer-facing API for turning messy LLM output into Rust values without
reaching for the broader `llmserde` surface up front.

It provides typed entry points over the core:

- `from_llm_with_report::<T>(raw, config)` and `from_llm_with_outcome`
- `from_llm::<T>(raw)`
- `from_llm_with::<T>(raw, ParseConfig)`
- the `FromLlm` trait and the `impl_from_llm!` macro that implements it

The recommended evidence-carrying entry point is
`from_llm_with_report::<T>(raw, ParseConfig::new())` (or
`T::from_llm_with_report(raw)` with `FromLlm`). It returns the typed value and a
serializable partial acceptance report. Recovery is visible; unobserved
transformations, custom deserializer effects and preservation remain unknown.
See the [checked-value quickstart](https://github.com/llmserde/llmserde/blob/main/docs/GETTING_STARTED.md).
`from_llm_with_outcome` also retains the original core metadata. The value-only
helpers below discard it.

Everything else stays in the existing crates:

- `llmserde` owns extraction, normalization, repair, parsing, `JsonSanitizer`,
  `ParseOutcome`, and SSE utilities
- `llmserde-providers` owns provider adapters and canonical chat types
- `llmserde-jsonschema` owns schema generation

## Example

```rust
use llmserde_typed::FromLlm;
use serde::Deserialize;

#[derive(Deserialize)]
struct Action {
    tool: String,
    args: Vec<String>,
}

impl FromLlm for Action {}

let raw = "```json\n{\"tool\":\"read_file\",\"args\":[\"Cargo.toml\",],}\n```";
let action = Action::from_llm(raw)?;
# Ok::<(), llmserde_typed::SanitizeError>(())
```

`impl_from_llm!(Action, Summary, Note);` covers several types in one line, and
`impl_from_llm!(<T> Envelope<T> where T: DeserializeOwned);` covers generic ones.

If you never want the trait, `from_llm::<Action>(raw)` works on any
`DeserializeOwned` type with no impl at all.

## Per-type parsing behaviour

`FromLlm` is opt-in rather than a blanket `impl<T: DeserializeOwned>`. The one
line above is what buys the `parse_config` hook: a type that knows how its
model behaves says so once, instead of every call site repeating it.

```rust
use llmserde_typed::{CandidateSelection, FromLlm, ParseConfig};
use serde::Deserialize;

#[derive(Deserialize)]
struct FinalAnswer {
    tool: String,
}

impl FromLlm for FinalAnswer {
    // This model drafts before it commits; take the last object, not the first.
    fn parse_config() -> ParseConfig {
        let mut config = ParseConfig::default();
        config.candidate_selection = CandidateSelection::Last;
        config
    }
}

let raw = r#"draft: {"tool":"draft"} final: {"tool":"ship"}"#;
assert_eq!(FinalAnswer::from_llm(raw)?.tool, "ship");
# Ok::<(), llmserde_typed::SanitizeError>(())
```

A blanket impl would make this permanently impossible: coherence forbids a
downstream `impl FromLlm for MyType` once a blanket impl covers the type, and
the blanket could never be removed later without breaking every call site.

If you need `JsonSanitizer`, `ParseOutcome`, schema helpers, provider adapters,
or runtime composition, use the companion crates directly.

## Contact

General questions go to [hello@llmserde.org](mailto:hello@llmserde.org).
Report suspected vulnerabilities privately to [security@llmserde.org](mailto:security@llmserde.org).
