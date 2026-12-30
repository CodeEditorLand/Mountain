//! # Lowering: one projection into formatted Rust tokens
//!
//! ## Contract
//!
//! - `Entry::Plan::Fn(<Text>) -> Result<String, String>`: parses `<Text>` as
//!   JSON, requires `Schema == Contract::Schema::Const`, and expands it through
//!   `Entry::Expand::Fn`.
//! - `Entry::Expand::Fn(<JSON>) -> Result<String, String>`: lowers the
//!   projection to tokens, parses them with `syn` and returns formatted Rust
//!   source.
//! - `MUST` reject a schema other than `Land.BehaviouralIR/0` before lowering
//!   anything.
//! - `MUST` record a member with no body in the generated `UNSUPPORTED` list
//!   instead of emitting it.
//! - `MUST` emit crate paths without a leading `::` (`core::option::Option`,
//!   `std::vec::Vec`) so a type or value after `:` never forms `: ::`, which
//!   `rustfmt.toml`'s `space_after_colon = false` collapses into invalid `:::`.
//! - Refuses invalid JSON, a foreign or missing schema, an unsupported type,
//!   partial parameter defaults, an unknown delegate base, a record literal
//!   missing a field, a constructor arity mismatch and malformed closure
//!   spellings (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - Does not read files, parse TypeScript or name OXC: it takes a string
//!   literal holding a projection and returns tokens.
//! - Lowers only `U32`, `I32`, `Boolean`, `String`, `Unit`, `Option:`,
//!   `Vec<...>` and `Fn~...~...`; any other type is a build error.
//! - Does not express partial default sets: all parameters must have a default
//!   or none may.
//! - Reads only the projection fields it declares; unknown JSON fields are
//!   ignored by serde.
//!
//! Because: the consumer build closure stays free of `Maintain` and OXC, and
//! the schema is declared on both sides because `Common` depends on Tauri,
//! Tokio and Prometheus.

pub mod Contract;

pub mod Entry;

pub mod Lower;

pub mod Type;

pub mod Operation;

pub mod Statement;
