//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Types::MutatorType: leaf

/// Supported environment variable mutation operations.
///
/// Mirrors VS Code's `EnvironmentVariableMutatorType`:
/// `Replace` sets the value outright, `Append` adds to the inherited value,
/// `Prepend` prefixes the inherited value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Enum {
	/// Replaces the variable value entirely, discarding the inherited value.
	Replace = 1,

	/// Appends the value to the inherited variable value.
	Append = 2,

	/// Prepends the value before the inherited variable value.
	Prepend = 3,
}

use std::{collections::HashMap, sync::OnceLock};
use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::super::Mutations::Replace::Fn as Replace;
use super::super::Mutations::Append::Fn as Append;
use super::super::Mutations::Prepend::Fn as Prepend;
