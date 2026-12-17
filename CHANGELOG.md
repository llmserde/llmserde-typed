# Changelog

All notable changes to `llmserde-typed` are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.0 — unreleased

Minimal ergonomic typed parsing layer over `llmserde`.

### Added

- `FromLlm` trait, opted into per type (`impl FromLlm for MyType {}`), with a
  `parse_config` hook that binds parsing behaviour to the type instead of
  repeating it at every call site.
- `impl_from_llm!` macro for implementing `FromLlm` across several types in
  one line, including generic types written with their parameters and an
  optional `where` clause.
- `from_llm_with_report` (and `FromLlm::from_llm_with_report`), the
  recommended entry point: returns the typed value together with a
  serializable partial acceptance report.
- `from_llm_with_outcome`, which retains the original `llmserde` core
  outcome instead of the report.
- `from_llm` and `from_llm_with`, value-only convenience functions that
  discard acceptance evidence.
- Re-exports of `Acceptance`, `AcceptanceReport`, `CandidateSelection`,
  `ParseConfig`, `ParseOutcome`, `ParseRejection`, and `SanitizeError` from
  `llmserde`, so callers depend on this crate alone for the typed path.
- Optional `json5` feature, forwarded to `llmserde/json5`.
