//! # LibraryMountain::IPC::ReactorCodecs::DescriptorCodec: codecs from command descriptors
//!
//! ## Contract
//!
//! - `For(wire)` derives a codec for one compiled command descriptor and
//!   returns `None` for an unsupported wire. It searches the
//!   `ReactorCommands::Descriptor::All::Fn()` table when `ReactorCommands` is
//!   enabled and the `ReactorDomainCommands::Descriptor::All::Fn()` table when
//!   `ReactorDomainCommands` is enabled. `All()` derives one codec per row of
//!   every enabled table and returns them in ascending wire order: 12 file rows
//!   with `ReactorCommands` alone, 161 domain rows with `ReactorDomainCommands`
//!   alone, 173 rows with both, and an empty vector when neither feature is
//!   enabled.
//! - Each argument keeps the declared name, required flag and `ArgSource`
//!   (`From_ArgSource` for file rows, `From_Domain_ArgSource` for domain rows),
//!   and gets its shape from the shared `ArgKind` mapping (`Shape_For_ArgKind`
//!   for file rows, `Shape_For_Domain_ArgKind` for domain rows); the result
//!   shape is `Any` and `result_layout` is kept as metadata text.
//! - `Validate_Args` locates every declared argument by its source and
//!   validates it against its shape at the source path (`args[i]`,
//!   `args[0].key` or `args[i].key`). A required missing argument is an error;
//!   an optional missing argument is skipped. Undeclared extra positional
//!   arguments are ignored.
//! - `Validate_Args_With(args, mode)` selects the validation posture:
//!   `Validation::Strict` is exactly `Validate_Args`; `Validation::Decode`
//!   additionally accepts any value for an optional boolean argument because
//!   `ReactorCommands::Decode::DecodeArg` coerces a present non-boolean
//!   optional flag to `false`. `Validate_Args_For_Decode` is the
//!   `Validation::Decode` convenience used by
//!   `ReactorCommands::Decode::Validate` and
//!   `ReactorDomainCommands::Decode::Validate`.
//! - `Validate_Result` accepts every JSON value because descriptor result
//!   layouts are human-readable metadata, not machine schemas.
//!
//! ## Limits
//!
//! - `Validate_Args`/`Validate_Args_With` are structural gates only; the
//!   runtime `PathExtraction` and `BufferBytes` decoders remain authoritative
//!   for exact acceptance and error text. `Path` object shapes are a superset
//!   (non-empty field and `file://` scheme rules are runtime-only) and content
//!   arrays are not byte-range checked.
//! - Strict validation rejects an optional `bool` field with a non-boolean
//!   value, while `DecodeArg` coerces it to `false`; use `Validation::Decode` /
//!   `Validate_Args_For_Decode` for wire arguments.
//! - `ReactorCommands::Decode::Fn::Fn` and
//!   `ReactorDomainCommands::Decode::Fn::Fn` run `Validation::Decode` only
//!   after the manual decode succeeds, so existing error strings are never
//!   rewritten and validation can only reject input the manual decoder accepted
//!   (a drift guard, not a second decoder).

use serde_json::Value;

use Reactor::Codec::{CodecError, Shape};

use super::{DescriptorArg, DescriptorArgSource};

/// Validation posture for [`DescriptorCodec::Validate_Args_With`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Validation {

	/// Every declared argument that is present must satisfy its structural
	/// shape.
	Strict,

	/// Decode-compatible validation: an optional boolean argument accepts any
	/// JSON value because the runtime decoder coerces non-booleans to `false`.
	Decode,
}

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

	/// Derive the codec for one wire, or `None` when the wire is unsupported
	/// by every compiled descriptor table.
	pub fn For(Wire:&str) -> Option<Self> {
		#[cfg(feature = "ReactorCommands")]
		if let Some(Command) =
			crate::IPC::ReactorCommands::Descriptor::Find::Fn(Wire)

		{
			return Some(Self::From_Descriptor(Command));
		}

		#[cfg(feature = "ReactorDomainCommands")]
		if let Some(Command) =
			crate::IPC::ReactorDomainCommands::Descriptor::Find::Fn(Wire)

		{
			return Some(Self::From_Domain_Descriptor(Command));
		}

		#[cfg(not(any(
			feature = "ReactorCommands",
			feature = "ReactorDomainCommands"
		)))]
		let _ = Wire;

		None
	}

	/// Derive codecs for every compiled command descriptor, in ascending wire
	/// order.
	pub fn All() -> Vec<Self> {
		#[cfg(any(
			feature = "ReactorCommands",
			feature = "ReactorDomainCommands"
		))]
		{
			let mut Codecs:Vec<Self> = Vec::new();

			#[cfg(feature = "ReactorCommands")]
			Codecs.extend(
				crate::IPC::ReactorCommands::Descriptor::All::Fn()
					.iter()
					.map(Self::From_Descriptor),
			);

			#[cfg(feature = "ReactorDomainCommands")]
			Codecs.extend(
				crate::IPC::ReactorDomainCommands::Descriptor::All::Fn()
					.iter()
					.map(Self::From_Domain_Descriptor),
			);

			Codecs.sort_by(|Left, Right| Left.wire.cmp(&Right.wire));

			Codecs
		}

		#[cfg(not(any(
			feature = "ReactorCommands",
			feature = "ReactorDomainCommands"
		)))]
		{
			Vec::new()
		}
	}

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

		Self::From_Args(Command.wire, Args, Command.result_layout)
	}

	/// Derive a codec from one static domain command descriptor row.
	#[cfg(feature = "ReactorDomainCommands")]
	pub fn From_Domain_Descriptor(
		Command:&'static crate::IPC::ReactorDomainCommands::Descriptor::CommandDescriptor::Struct,
	) -> Self {
		let Args:Vec<DescriptorArg> = Command
			.args
			.iter()
			.map(|Spec| {
				DescriptorArg {
					name:Spec.name.to_string(),

					shape:super::Shape_For_Domain_ArgKind(Spec.kind),

					required:Spec.required,

					source:DescriptorArgSource::From_Domain_ArgSource(
						Spec.source,
					),
				}
			})
			.collect();

		Self::From_Args(Command.wire, Args, Command.result_layout)
	}

	/// Assemble a descriptor codec from already mapped arguments.
	#[cfg(any(feature = "ReactorCommands", feature = "ReactorDomainCommands"))]
	fn From_Args(
		Wire:&str,
		Args:Vec<DescriptorArg>,
		Result_Layout:&str,
	) -> Self {
		Self {
			wire:Wire.to_string(),

			args:Args,

			result:Shape::Any,

			result_layout:Result_Layout.to_string(),
		}
	}

	/// Validate positional arguments against the declared argument sources.
	pub fn Validate_Args(&self, Args:&[Value]) -> Result<(), CodecError> {
		self.Validate_Args_With(Args, Validation::Strict)
	}

	/// Validate positional arguments using the requested `Mode`.
	pub fn Validate_Args_With(
		&self,

		Args:&[Value],

		Mode:Validation,
	) -> Result<(), CodecError> {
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
				Some(Value) => {
					if Mode == Validation::Decode
						&& !Arg.required
						&& Arg.shape == Shape::Boolean
					{
						continue;
					}

					Arg.shape.Validate_At(Value, &Path)?;
				},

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

	/// Validate wire arguments with the runtime decoder's coercion rules.
	pub fn Validate_Args_For_Decode(
		&self,

		Args:&[Value],
	) -> Result<(), CodecError> {
		self.Validate_Args_With(Args, Validation::Decode)
	}

	/// Validate a result value; descriptor results are always `Any`.
	pub fn Validate_Result(&self, Value:&Value) -> Result<(), CodecError> {
		self.result.Validate(Value)
	}
}
