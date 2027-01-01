//! # LibraryMountain::IPC::CommandRuntime::Slice: descriptor slice parameter
//!
//! ## Contract
//!
//! - `Enum::File` selects the `ReactorCommands` file descriptor slice and
//!   `Enum::Domain` the `ReactorDomainCommands` non-file slice.
//! - `Descriptors()` returns the compiled descriptor table of the slice, or an
//!   empty slice when the slice's Cargo feature is not compiled.
//! - `FeatureGate()` names the Cargo feature that compiles the slice;
//!   `Find(Wire)` binary-searches only that slice's descriptor table.
//! - `Admits(Need, Context)` is the slice's context gate: the file slice always
//!   admits (read-only commands call the runtime-free native handlers and
//!   mutating commands carry the documented detached filesystem fallback when
//!   no runtime is carried), the domain slice admits only when
//!   `ExecutionContext::Struct::Satisfies(Need)` holds.
//! - `Trait` is the typed slice parameter: `Selector`, `Command`,
//!   `Descriptors`, `Admits` and `Decode`. `File` and `Domain` are the two
//!   slice markers, each compiled only with its Cargo feature.
//!
//! ## Limits
//!
//! - The selector value is always available (both variants exist) so feature-
//!   gated callers keep one path; a slice whose feature is off has no
//!   descriptors, no marker type and no typed commands.

/// Closed descriptor slice selector: file commands or non-file domain commands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Enum {
	/// File command descriptor slice (`ReactorCommands`).
	File,

	/// Non-file command descriptor slice (`ReactorDomainCommands`).
	Domain,
}

impl Enum {
	/// Cargo feature that compiles this slice.
	pub fn FeatureGate(self) -> &'static str {
		match self {
			Self::File => "ReactorCommands",

			Self::Domain => "ReactorDomainCommands",
		}
	}

	/// Compiled descriptor rows of this slice, or an empty slice when the
	/// slice's feature is not compiled.
	pub fn Descriptors(self) -> &'static [CommandDescriptor::Struct] {
		match self {
			#[cfg(feature = "ReactorCommands")]
			Self::File => crate::IPC::CommandDescriptor::All::File::Fn(),

			#[cfg(not(feature = "ReactorCommands"))]
			Self::File => &[],

			#[cfg(feature = "ReactorDomainCommands")]
			Self::Domain => crate::IPC::CommandDescriptor::All::Domain::Fn(),

			#[cfg(not(feature = "ReactorDomainCommands"))]
			Self::Domain => &[],
		}
	}

	/// Binary-searches this slice's descriptor table for `Wire`.
	pub fn Find(
		self,

		Wire: &str,
	) -> Option<&'static CommandDescriptor::Struct> {
		let Descriptors = self.Descriptors();

		Descriptors
			.binary_search_by(|Descriptor| Descriptor.wire.cmp(Wire))
			.ok()
			.map(|Index| &Descriptors[Index])
	}

	/// Whether this slice's dispatch accepts `Context` for a descriptor whose
	/// runtime context need is `Need`.
	pub fn Admits(
		self,

		Need: CommandDescriptor::Context::CommandDescriptorContext,

		Context: &ExecutionContext::Struct,
	) -> bool {
		match self {
			Self::File => true,

			Self::Domain => Context.Satisfies(Need),
		}
	}
}

/// Typed descriptor slice parameter for the command runtime entries.
pub trait Trait: 'static {
	/// Selector value of this slice.
	const Selector: Enum;

	/// Typed decoded command enum of this slice.
	type Command: super::Command::Trait;

	/// Compiled descriptor rows of this slice.
	fn Descriptors() -> &'static [CommandDescriptor::Struct] {
		Self::Selector.Descriptors()
	}

	/// Whether the carried context is admitted for a descriptor context need.
	fn Admits(
		Need: CommandDescriptor::Context::CommandDescriptorContext,

		Context: &ExecutionContext::Struct,
	) -> bool {
		Self::Selector.Admits(Need, Context)
	}

	/// Decodes `Wire` and `Arguments` into this slice's typed command.
	fn Decode(
		Wire: &str,

		Arguments: &[serde_json::Value],
	) -> Result<Option<Self::Command>, String>;
}

/// File command slice (`ReactorCommands`).
#[cfg(feature = "ReactorCommands")]
pub struct File;

#[cfg(feature = "ReactorCommands")]
impl Trait for File {
	const Selector: Enum = Enum::File;

	type Command = super::Command::File::Enum;

	fn Decode(
		Wire: &str,

		Arguments: &[serde_json::Value],
	) -> Result<Option<Self::Command>, String> {
		super::Decode::Fn::File(Wire, Arguments)
	}
}

/// Non-file domain command slice (`ReactorDomainCommands`).
#[cfg(feature = "ReactorDomainCommands")]
pub struct Domain;

#[cfg(feature = "ReactorDomainCommands")]
impl Trait for Domain {
	const Selector: Enum = Enum::Domain;

	type Command = super::Command::Domain::Enum;

	fn Decode(
		Wire: &str,

		Arguments: &[serde_json::Value],
	) -> Result<Option<Self::Command>, String> {
		super::Decode::Fn::Domain(Wire, Arguments)
	}
}

use crate::IPC::CommandDescriptor;
use super::ExecutionContext;
