//! # Track: the dispatcher derived from its own source
//!
//! ## Contract
//!
//! - `DISPATCHER`: the `Try!`/`TryDeclining!` sequence, relative to Mountain's
//!   root.
//! - `DOMAIN_ROOT`: the domain modules' directory, relative to Mountain's root.
//! - `REGISTRATION`: the registration module, relative to Mountain's root.
//! - `CLAIMS`: the generated effect-claim table, relative to Mountain's root;
//!   the `Matches` predicates delegate to it, so it is a derivation input.
//! - `MUST` declare its children and own no derivation of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Derive` owns the model,
//!   `Generate` its lowering and `Emit` the single build-script entry.
//!
//! Schema index: this file declares its children and owns only the three path
//! constants above.

pub mod Arms;

pub mod Claims;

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

/// The generated effect-claim table, relative to Mountain's root.
pub const CLAIMS:&str = "Configuration/Source/Generated/EffectClaims.rs";
