//! # LibraryMountain::IPC::ReactorCodecs::DescriptorCodec: codecs from command descriptors
//!
//! ## Contract
//!
//! - `For(wire)` derives a codec for one `ReactorCommands` descriptor and
//!   returns `None` for an unsupported wire; `All()` derives one per row of
//!   `ReactorCommands::Descriptor::All::Fn()` in table (ascending wire) order.
//!   Without the `ReactorCommands` feature `For` always returns `None` and
//!   `All` is empty.
//! - Each argument keeps the declared name, required flag and `ArgSource`, and
//!   gets its shape from `Shape_For_ArgKind`; the result shape is `Any` and
//!   `result_layout` is kept as metadata text.
//! - `Validate_Args` locates every declared argument by its source and
//!   validates it against its shape at the source path (`args[i]`,
//!   `args[0].key` or `args[i].key`). A required missing argument is an error;
//!   an optional missing argument is skipped. Undeclared extra positional
//!   arguments are ignored.
//! - `Validate_Result` accepts every JSON value because descriptor result
//!   layouts are human-readable metadata, not machine schemas.
//!
//! ## Limits
//!
//! - Does not hook into production decode or dispatch; existing decoders stay
//!   authoritative.
//! - `Path` arguments are modeled as strings; Uri-like path objects accepted by
//!   the runtime `PathExtraction` are not modeled here.
//! - Optional `bool` fields with a non-boolean value are rejected here, while
//!   `DecodeArg` coerces them to `false`.

use serde_json::Value;
use Reactor::Codec::{CodecError, Shape};

use super::{DescriptorArg, DescriptorArgSource};

/// Structural argument codec derived from one command descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescriptorCodec {
	/// Wire method string, for example `file:readFile`.
	pub wire:String,

	/// Declared arguments in descriptor order.
	pub args:Vec<DescriptorArg>,

	/// Result shape; always `Shape::Any` for descriptor codecs.
	pub result:Shape,

	/// Human-readable result layout text verbatim from the descriptor.
	pub result_layout:String,
}

impl DescriptorCodec {
	/// Derive the codec for one wire, or `None` when the wire is unsupported.
	#[cfg(feature = "ReactorCommands")]
	pub fn For(Wire:&str) -> Option<Self> {
		crate::IPC::ReactorCommands::Descriptor::Find::Fn(Wire)
			.map(Self::From_Descriptor)
	}

	/// Without `ReactorCommands` no descriptor codecs exist.
	#[cfg(not(feature = "ReactorCommands"))]
	pub fn For(_Wire:&str) -> Option<Self> { None }

	/// Derive codecs for every compiled command descriptor, in table order.
	#[cfg(feature = "ReactorCommands")]
	pub fn All() -> Vec<Self> {
		crate::IPC::ReactorCommands::Descriptor::All::Fn()
			.iter()
			.map(Self::From_Descriptor)
			.collect()
	}

	/// Without `ReactorCommands` no descriptor codecs exist.
	#[cfg(not(feature = "ReactorCommands"))]
	pub fn All() -> Vec<Self> { Vec::new() }

	/// Derive a codec from one static command descriptor row.
	#[cfg(feature = "ReactorCommands")]
	pub fn From_Descriptor(
		Command:&'static crate::IPC::ReactorCommands::Descriptor::CommandDescriptor::Struct,
	) -> Self {
		let Args:Vec<DescriptorArg> = Command
			.args
			.iter()
			.map(|Spec| {
				DescriptorArg {
					name:Spec.name.to_string(),

					shape:super::Shape_For_ArgKind(Spec.kind),

					required:Spec.required,

					source:DescriptorArgSource::From_ArgSource(Spec.source),
				}
			})
			.collect();

		Self {
			wire:Command.wire.to_string(),

			args:Args,

			result:Shape::Any,

			result_layout:Command.result_layout.to_string(),
		}
	}

	/// Validate positional arguments against the declared argument sources.
	pub fn Validate_Args(&self, Args:&[Value]) -> Result<(), CodecError> {
		for Arg in &self.args {
			let (Path, Found):(Vec<String>, Option<&Value>) = match Arg.source {
				DescriptorArgSource::Positional(Index) => {
					(
						vec!["args".to_string(), format!("[{Index}]")],
						Args.get(Index),
					)
				},

				DescriptorArgSource::Named(Key) => {
					(
						vec![
							"args".to_string(),
							"[0]".to_string(),
							Key.to_string(),
						],
						Args.first()
							.and_then(Value::as_object)
							.and_then(|Map| Map.get(Key)),
					)
				},

				DescriptorArgSource::Field { index, key } => {
					(
						vec![
							"args".to_string(),
							format!("[{index}]"),
							key.to_string(),
						],
						Args.get(index)
							.and_then(Value::as_object)
							.and_then(|Map| Map.get(key)),
					)
				},
			};

			match Found {
				Some(Value) => Arg.shape.Validate_At(Value, &Path)?,

				None if Arg.required => {
					return Err(CodecError::new(
						&Path,
						&Arg.shape.Describe(),
						"missing",
						&format!("missing required argument \"{}\"", Arg.name),
					));
				},

				None => {},
			}
		}

		Ok(())
	}

	/// Validate a result value; descriptor results are always `Any`.
	pub fn Validate_Result(&self, Value:&Value) -> Result<(), CodecError> {
		self.result.Validate(Value)
	}
}
