//! # Command::Composition: what this build carries
//!
//! ## What this is
//!
//! The seam between the derived composition (`Store::Composition`,
//! `Store::Capability`) and the code: one type per composed capability, so a
//! signature can name the seam whether or not the capability is compiled in.
//!
//! ## Why it exists
//!
//! `Capability/CommandRelay` decides whether `Command::Relay` exists at all.
//! Registration still takes a relay argument in every composition; without the
//! capability that argument is `()`, and nothing behind it - no trait, no
//! impl, no `sky://` string - is compiled.
//!
//! ## What it refuses
//!
//! A default. A composition either composes the capability or it does not, and
//! the type says which without a runtime `Option`.

/// The composition's UI-side command bridge, or `()` where none is composed.
#[LandRail::when("Capability/CommandRelay")]
pub type Relay = Option<std::sync::Arc<dyn super::Relay::CommandRelay>>;

/// The composition's UI-side command bridge, or `()` where none is composed.
#[LandRail::unless("Capability/CommandRelay")]
pub type Relay = ();
