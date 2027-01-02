//! # LibraryMountain::IPC::ReactorCodecs::MethodCodec: derived call validation
//!
//! ## Contract
//!
//! - `From_Descriptor` derives a codec from one `Reactor::Schema::Descriptor`
//!   and its `Signature`; no per-method validator is hand-authored.
//! - `Validate_Args` validates positional arguments: arity is checked first
//!   (required non-rest parameters set the minimum; a rest parameter makes the
//!   maximum unbounded, otherwise the maximum is the parameter count), then
//!   each argument is validated against its parameter shape at `args[i]`. Rest
//!   parameters consume every remaining argument, each validated against
//!   `ParamCodec::Rest_Element` at `args[j]`.
//! - `Validate_Named_Args` validates an object keyed by parameter name at the
//!   parameter name path; unknown keys are ignored.
//! - `Validate_Result` validates a result value against the return shape.
//! - `CallCodec` is the alias under which the same validation surface is
//!   exposed.
//!
//! ## Limits
//!
//! - Positional only for `Validate_Args`; named arguments are validated by
//!   `Validate_Named_Args` and are not accepted by `Validate_Args`.
//! - Shapes are structural: opaque named types accept any JSON value.
//! - Synthesized command parameters (`ReactorCommands` and
//!   `ReactorDomainCommands` descriptors) take their shape from the declared
//!   `ArgKind`, not from the type-label text, and their return shape is parsed
//!   tolerantly from the informal `result_layout`; `DescriptorCodec` remains
//!   authoritative for wire arguments and results.

/// A derived method codec: parameters, return shape and return kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodCodec {
	/// Canonical descriptor id, for example `authentication.getAccounts`.
	pub id: String,

	/// Parameters in declaration order.
	pub params: Vec<ParamCodec>,

	/// Structural shape of the return type.
	pub returns: Shape,

	/// Coarse return classification copied from the signature.
	pub return_kind: ReturnKind,
}

/// The call-validation alias of [`MethodCodec`].
pub type CallCodec = MethodCodec;

impl MethodCodec {
	/// Derive a method codec from one canonical descriptor and its signature.
	pub fn From_Descriptor(
		Descriptor: &Descriptor,

		Signature: &Signature,
	) -> Self {
		let Params: Vec<ParamCodec> = Signature
			.params
			.iter()
			.enumerate()
			.map(|(Index, Param)| {
				ParamCodec {
					name: Param.name.clone(),

					shape: Param_Shape(Descriptor, Index, Param),

					optional: Param.optional,

					rest: Param.rest,
				}
			})
			.collect();

		Self {
			id: Descriptor.id.clone(),

			params: Params,

			returns: Shape::Parse(&Signature.returns),

			return_kind: Signature.return_kind,
		}
	}

	/// Look up one parameter by exact name.
	pub fn Find_Param(&self, Name: &str) -> Option<&ParamCodec> {
		self.params.iter().find(|Param| Param.name == Name)
	}

	/// Minimum number of positional arguments: required non-rest parameters.
	pub fn Min_Args(&self) -> usize {
		self.params
			.iter()
			.filter(|Param| !Param.optional && !Param.rest)
			.count()
	}

	/// Maximum number of positional arguments, or `None` with a rest param.
	pub fn Max_Args(&self) -> Option<usize> {
		if self.params.iter().any(|Param| Param.rest) {
			None
		} else {
			Some(self.params.len())
		}
	}

	/// Validate positional arguments against the declared parameters.
	pub fn Validate_Args(
		&self,

		Args: &[serde_json::Value],
	) -> Result<(), CodecError> {
		let Min = self.Min_Args();

		let Max = self.Max_Args();

		let Args_Path = vec!["args".to_string()];

		if Args.len() < Min {
			let Missing = self
				.params
				.iter()
				.enumerate()
				.skip(Args.len())
				.find(|(_, Param)| !Param.optional && !Param.rest)
				.map(|(_, Param)| Param.name.clone())
				.unwrap_or_default();

			return Err(CodecError::new(
				&Args_Path,
				&format!("at least {}", Plural(Min)),
				&Plural(Args.len()),
				&format!("missing required argument \"{Missing}\""),
			));
		}

		if let Some(Max) = Max {
			if Args.len() > Max {
				return Err(CodecError::new(
					&Args_Path,
					&format!("at most {}", Plural(Max)),
					&Plural(Args.len()),
					&format!(
						"too many arguments: expected at most {Max}, got {}",
						Args.len()
					),
				));
			}
		}

		for (Index, Param) in self.params.iter().enumerate() {
			if Param.rest {
				for (Offset, Value) in Args.iter().enumerate().skip(Index) {
					let Path = vec!["args".to_string(), format!("[{Offset}]")];

					Param.Rest_Element().Validate_At(Value, &Path)?;
				}

				return Ok(());
			}

			match Args.get(Index) {
				Some(Value) => {
					Param.shape.Validate_At(
						Value,
						&vec!["args".to_string(), format!("[{Index}]")],
					)?;
				},

				None => {
					if !Param.optional {
						return Err(CodecError::new(
							&vec!["args".to_string(), format!("[{Index}]")],
							&Param.shape.Describe(),
							"missing",
							&format!(
								"missing required argument \"{}\"",
								Param.name
							),
						));
					}
				},
			}
		}

		Ok(())
	}

	/// Validate a JSON object keyed by parameter name.
	pub fn Validate_Named_Args(
		&self,

		Args: &serde_json::Map<String, serde_json::Value>,
	) -> Result<(), CodecError> {
		for Param in &self.params {
			if Param.rest {
				if let Some(Value) = Args.get(&Param.name) {
					let Some(Items) = Value.as_array() else {
						return Err(CodecError::new(
							std::slice::from_ref(&Param.name),
							&Param.shape.Describe(),
							&Actual_Label(Value),
							&format!(
								"rest argument \"{}\" must be an array",
								Param.name
							),
						));
					};

					for (Index, Item) in Items.iter().enumerate() {
						let Path =
							vec![Param.name.clone(), format!("[{Index}]")];

						Param.Rest_Element().Validate_At(Item, &Path)?;
					}
				}

				continue;
			}

			match Args.get(&Param.name) {
				Some(Value) => {
					Param.shape.Validate_At(
						Value,
						std::slice::from_ref(&Param.name),
					)?;
				},

				None if Param.optional => {},

				None => {
					return Err(CodecError::new(
						std::slice::from_ref(&Param.name),
						&Param.shape.Describe(),
						"missing",
						&format!(
							"missing required argument \"{}\"",
							Param.name
						),
					));
				},
			}
		}

		Ok(())
	}

	/// Validate a result value against the return shape.
	pub fn Validate_Result(
		&self,

		Value: &serde_json::Value,
	) -> Result<(), CodecError> {
		self.returns.Validate(Value)
	}
}

/// Shape of one parameter: `ArgKind` mapping for synthesized descriptor
/// signatures, parsed type text for every other descriptor.
fn Param_Shape(Descriptor: &Descriptor, Index: usize, Param: &Param) -> Shape {
	#[cfg(feature = "ReactorCommands")]
	{
		if Descriptor.mechanism == Reactor::Schema::Mechanism::Mechanism::Descriptor {
			if let Some(Command) =
				crate::IPC::CommandDescriptor::Find::Fn(&Descriptor.id)
			{
				if let Some(Spec) = Command.args.get(Index) {
					return super::Shape_For_ArgKind(Spec.kind);
				}
			}
		}
	}

	#[cfg(feature = "ReactorDomainCommands")]
	{
		if Descriptor.mechanism == Reactor::Schema::Mechanism::Mechanism::Descriptor {
			if let Some(Command) =
				crate::IPC::CommandDescriptor::Find::Fn(&Descriptor.id)
			{
				if let Some(Spec) = Command.args.get(Index) {
					return super::Shape_For_Domain_ArgKind(Spec.kind);
				}
			}
		}
	}

	let _ = (Descriptor, Index);

	Shape::Parse(&Param.ty)
}

/// Render a count of arguments with correct pluralization.
fn Plural(Count: usize) -> String {
	if Count == 1 {
		format!("{Count} argument")
	} else {
		format!("{Count} arguments")
	}
}

/// Short JSON kind label for diagnostics.
fn Actual_Label(Value: &serde_json::Value) -> String {
	match Value {
		serde_json::Value::Null => "null".to_string(),

		serde_json::Value::Bool(_) => "boolean".to_string(),

		serde_json::Value::Number(_) => "number".to_string(),

		serde_json::Value::String(_) => "string".to_string(),

		serde_json::Value::Array(_) => "array".to_string(),

		serde_json::Value::Object(_) => "object".to_string(),
	}
}

use Reactor::Codec::CodecError::CodecError;
use Reactor::Codec::Shape::Shape;
use Reactor::Schema::Descriptor::Descriptor;
use Reactor::Schema::Param::Param;
use Reactor::Schema::ReturnKind::ReturnKind;
use Reactor::Schema::Signature::Signature;

use super::ParamCodec;
