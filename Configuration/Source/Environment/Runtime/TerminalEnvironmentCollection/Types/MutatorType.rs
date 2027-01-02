//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Types::MutatorType: supported environment variable mutation operations

/// Supported environment variable mutation operations.
///
/// Mirrors VS Code's `EnvironmentVariableMutatorType`:
/// `Replace` sets the value outright, `Append` adds to the inherited value,
/// `Prepend` prefixes the inherited value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TypesMutatorType {
	/// Replaces the variable value entirely, discarding the inherited value.
	Replace = 1,

	/// Appends the value to the inherited variable value.
	Append = 2,

	/// Prepends the value before the inherited variable value.
	Prepend = 3,
}

use std::sync::OnceLock;

use serde_json::{Value, json};

use super::super::Mutations::{
	Append::Fn as Append,
	Prepend::Fn as Prepend,
	Replace::Fn as Replace,
};
