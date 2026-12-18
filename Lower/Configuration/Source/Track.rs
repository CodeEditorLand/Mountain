//! # Track: the dispatcher derived from its own source
//!
//! ## What this is
//!
//! Reads `CreateEffectForRequest.rs` for the ordered `Try!` / `TryDeclining!`
//! sequence, then each domain module for the predicate its `Matches` states,
//! the operations its `CreateEffect` implements, and whether it declares that
//! it may decline a claimed method. Emits the model as ordinary Rust.
//!
//! ## Why it exists
//!
//! The dispatcher already contains the architecture; what it does not contain
//! is one place where its decisions can be read. Four lists decide what a
//! method name becomes - precedence, predicate, handlers, decline convention -
//! and three of them live in different files. Deriving the record at build time
//! keeps the source as the only authority: there is no frozen copy to go stale
//! and no second registry to maintain.
//!
//! ## What it refuses
//!
//! - A textual scan: only the outer `match MethodName` is read, so a
//!   handler-internal match cannot be mistaken for an external operation.
//! - A widened predicate: an unclassified form is `Unsupported`, which
//!   evaluates to `Unknown`, never to `Prefix` and never to `False`.
//! - A disagreement between the two spellings of the decline convention: a
//!   module dispatched with `TryDeclining!` must declare `DECLINING`, and a
//!   module that declares it must be dispatched with `TryDeclining!`.
//! - A registration its own predicate does not claim.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod Arms;

pub mod Declines;

pub mod Derive;

pub mod Domain;

pub mod Emit;

pub mod Enumeration;

pub mod Evaluate;

pub mod Evaluation;

pub mod Exact;

pub mod Extraction;

pub mod Finding;

pub mod Find;

pub mod Forms;

pub mod Function;

pub mod Generate;

pub mod Matches;

pub mod Observation;

pub mod Order;

pub mod Patterns;

pub mod Predicate;

pub mod Provider;

pub mod Read;

pub mod Reachability;

pub mod Record;

pub mod Step;

pub mod Table;

/// The dispatcher, relative to Mountain's root.
pub const DISPATCHER:&str =
	"Configuration/Source/Track/Effect/CreateEffectForRequest.rs";

/// The domain modules' directory, relative to Mountain's root.
pub const DOMAIN_ROOT:&str =
	"Configuration/Source/Track/Effect/CreateEffectForRequest";

/// The registration module, relative to Mountain's root.
pub const REGISTRATION:&str = "Configuration/Source/Track/Effect/\
                               CreateEffectForRequest/LanguageFeatures.rs";
