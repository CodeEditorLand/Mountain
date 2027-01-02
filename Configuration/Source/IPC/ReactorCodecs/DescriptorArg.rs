//! # LibraryMountain::IPC::ReactorCodecs::DescriptorArgument: one command argument codec
//!
//! ## Contract
//!
//! - `name`, `required` and `source` mirror the `ArgSpec` row verbatim for both
//!   the `ReactorCommands` file rows and the `ReactorDomainCommands` domain
//!   rows; `shape` is derived from the declared `ArgKind`.
//! - `DescriptorArgumentSource` is the codec-local, feature-independent copy of
//!   both `CommandDescriptor::ArgSource` and `CommandDescriptor::ArgSource`:
//!   `Positional(index)` reads `args[index]`, `Named(key)` reads `args[0][key]`
//!   and `Field { index, key }` reads `args[index][key]`.
//!
//! ## Limits
//!
//! - Source positions are declared metadata; no runtime lookup is performed
//!   here.

/// Where a descriptor argument is read from the positional IPC argument list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DescriptorArgumentSource {
	/// Read `args[index]`.
	Positional(usize),

	/// Read `args[0][key]`.
	Named(&'static str),

	/// Read `args[index][key]`.
	Field {
		/// Index of the argument object in the positional list.
		index: usize,

		/// Key inside that argument object.
		key: &'static str,
	},
}

impl DescriptorArgumentSource {
	/// Convert a `ReactorCommands` argument source into the codec source.
	#[cfg(feature = "ReactorCommands")]
	pub fn From_ArgSource(
		Source: crate::IPC::CommandDescriptor::ArgSource::ArgumentSource,
	) -> Self {
		use crate::IPC::CommandDescriptor::ArgSource::ArgumentSource;

		match Source {
			ArgumentSource::Positional(Index) => Self::Positional(Index),

			ArgumentSource::Named(Key) => Self::Named(Key),

			ArgumentSource::Field { index, key } => Self::Field { index, key },
		}
	}

	/// Convert a `ReactorDomainCommands` argument source into the codec
	/// source.
	#[cfg(feature = "ReactorDomainCommands")]
	pub fn From_Domain_ArgSource(
		Source: crate::IPC::CommandDescriptor::ArgSource::ArgumentSource,
	) -> Self {
		use crate::IPC::CommandDescriptor::ArgSource::ArgumentSource;

		match Source {
			ArgumentSource::Positional(Index) => Self::Positional(Index),

			ArgumentSource::Named(Key) => Self::Named(Key),

			ArgumentSource::Field { index, key } => Self::Field { index, key },
		}
	}
}

/// One declared argument of a command descriptor codec.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescriptorArgument {
	/// Human-facing argument name verbatim from `ArgSpec`.
	pub name: String,

	/// Structural shape derived from the declared `ArgKind`.
	pub shape: Shape,

	/// Whether a missing argument is an error.
	pub required: bool,

	/// Where the argument value is read from.
	pub source: DescriptorArgumentSource,
}

use Reactor::Codec::Shape::Shape;
