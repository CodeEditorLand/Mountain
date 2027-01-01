//! # Command::Composition: what this build carries
//!
//! ## Contract
//!
//! - `Relay` (with `Capability/CommandRelay`): `Option<Arc<dyn
//!   super::Relay::CommandRelay::RelayCommandRelay>>`; without the capability:
//!   `()`.
//! - `MUST` be selected at compile time by `#[Rail::when]`/`#[Rail::unless]` so
//!   a signature can name the seam in every composition.
//! - No default value exists: a composition either composes the capability or
//!   it does not.
//!
//! ## Limits
//!
//! - Does not define the relay trait or implementation; `Command::Relay` owns
//!   both.
//! - The composed variant is a runtime `Option`: `None` means no relay was
//!   provided.
//!
//! Because: the capability decides whether `Command::Relay` exists at all, so
//! the seam must name a type either way.

/// The composition's UI-side command bridge, or `None` where no relay is
/// provided.
#[Rail::when("Capability/CommandRelay")]
pub type Relay =
	Option<std::sync::Arc<dyn super::Relay::CommandRelay::RelayCommandRelay>>;

/// Placeholder seam type in compositions without the `CommandRelay`
/// capability.
#[Rail::unless("Capability/CommandRelay")]
pub type Relay = ();
