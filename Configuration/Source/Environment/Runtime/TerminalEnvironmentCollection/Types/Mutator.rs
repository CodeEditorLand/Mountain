//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Types::Mutator: A single environment variable mutation registered by an extension

/// A single environment variable mutation registered by an extension.
///
/// Carries the variable name, the value to apply, and the mutation strategy.
#[derive(Clone, Debug)]
pub struct TypesMutator {
	/// The name of the environment variable to mutate.
	pub Variable: String,

	/// The value to set, append, or prepend.
	pub Value: String,

	/// The mutation strategy (Replace, Append, or Prepend).
	pub Kind: MutatorType,
}

use std::sync::OnceLock;

use serde_json::{Value, json};

use super::MutatorType::TypesMutatorType as MutatorType;
