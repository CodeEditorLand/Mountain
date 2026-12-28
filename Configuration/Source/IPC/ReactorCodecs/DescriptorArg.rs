//! # LibraryMountain::IPC::ReactorCodecs::DescriptorArg: one command argument codec
//!
//! ## Contract
//!
//! - `name`, `required` and `source` mirror the `ArgSpec` row verbatim for both
//!   the `ReactorCommands` file rows and the `ReactorDomainCommands` domain
//!   rows; `shape` is derived from the declared `ArgKind`.
//! - `DescriptorArgSource` is the codec-local, feature-independent copy of both
//!   `ReactorCommands::Descriptor::ArgSource` and
//!   `ReactorDomainCommands::Descriptor::ArgSource`: `Positional(index)` reads
//!   `args[index]`, `Named(key)` reads `args[0][key]` and `Field { index, key
//!   }` reads `args[index][key]`.
//!
//! ## Limits
//!
//! - Source positions are declared metadata; no runtime lookup is performed
//!   here.

use Reactor::Codec::Shape;

/// Where a descriptor argument is read from the positional IPC argument list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DescriptorArgSource {

	/// Read `args[index]`.
	Positional(usize),

	/// Read `args[0][key]`.
	Named(&'static str),

	/// Read `args[index][key]`.
	Field {
		/// Index of the argument object in the positional list.
		index:usize,

		/// Key inside that argument object.
		key:&'static str,
	},
}

impl DescriptorArgSource {

	/// Convert a `ReactorCommands` argument source into the codec source.
	#[cfg(feature = "ReactorCommands")]
	pub fn From_ArgSource(
		Source:crate::IPC::ReactorCommands::Descriptor::ArgSource::Enum,
	) -> Self {
		use crate::IPC::ReactorCommands::Descriptor::ArgSource::Enum;

		match Source {
			Enum::Positional(Index) => Self::Positional(Index),

			Enum::Named(Key) => Self::Named(Key),

			Enum::Field { index, key } => Self::Field { index, key },
		}
	}

	/// Convert a `ReactorDomainCommands` argument source into the codec
	/// source.
	#[cfg(feature = "ReactorDomainCommands")]
	pub fn From_Domain_ArgSource(
		Source:crate::IPC::ReactorDomainCommands::Descriptor::ArgSource::Enum,
	) -> Self {
		use crate::IPC::ReactorDomainCommands::Descriptor::ArgSource::Enum;

		match Source {
			Enum::Positional(Index) => Self::Positional(Index),

			Enum::Named(Key) => Self::Named(Key),

			Enum::Field { index, key } => Self::Field { index, key },
		}
	}
}

/// One declared argument of a command descriptor codec.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescriptorArg {

	/// Human-facing argument name verbatim from `ArgSpec`.
	pub name:String,

	/// Structural shape derived from the declared `ArgKind`.
	pub shape:Shape,

	/// Whether a missing argument is an error.
	pub required:bool,

	/// Where the argument value is read from.
	pub source:DescriptorArgSource,
}
