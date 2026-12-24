//! # LibraryMountain::Binary::Initialize::StateBuild::Test: state-build tests
//!
//! ## Contract
//!
//! - `MUST` prove `BuildMinimal::Fn` yields the default workspace identifier
//!   and memento paths; each child owns one proof.
//!
//! ## Limits
//!
//! - Test-only; no production behaviour.

mod TestStateBuild;

mod TestStateBuildMinimal;
