//! # LibraryMountain::IPC::ReactorCodecs::Test::DomainCanonicalCodecs: domain descriptors derive canonical method codecs
//!
//! ## Contract
//!
//! - Every canonical descriptor owned by `CommandDescriptor::Domain` carries a
//!   synthesized signature and has exactly one `MethodCodec` derived by
//!   `Codecs::From_Schema` / reachable through `Codecs::Current()`.
//! - The codec's parameters follow the descriptor's `ArgSpec` declaration order
//!   with the declared name, optional flag (`!required`), no rest flag and the
//!   structural shape of the declared `ArgKind` through the shared
//!   `Shape_For_Domain_ArgKind` mapping.
//! - The return shape is the tolerant parse of `result_layout` and
//!   `return_kind` is `ReturnKind::Classify(result_layout)`.
//! - The canonical method codec agrees with `DescriptorCodec` on argument
//!   names, required flags and shapes; `DescriptorCodec` remains the wire
//!   authority for `ArgSource` positions.
//! - Positional arguments generated in declaration order and named arguments
//!   keyed by parameter name validate; a wrong-typed positional argument fails
//!   at its positional path with the shape description as `expected`.
//!
//! ## Limits
//!
//! - Metadata and structural validation only; no domain handler or production
//!   decoder is invoked.

/// A valid JSON value for one declared domain argument kind.
fn Valid_Value(Kind: ArgKind::ArgumentKind) -> Value {
	match Kind {
		ArgKind::ArgumentKind::Path | ArgKind::ArgumentKind::String => {
			json!("/tmp/example")
		},

		ArgKind::ArgumentKind::JSON => json!({"any": [1, "two", null]}),

		ArgKind::ArgumentKind::Bool => json!(true),

		ArgKind::ArgumentKind::Number => json!(1),

		ArgKind::ArgumentKind::Content => json!("content"),
	}
}

/// A wrong-typed JSON value for one declared argument kind, when one exists.
fn Invalid_Value(Kind: ArgKind::ArgumentKind) -> Option<Value> {
	match Kind {
		ArgKind::ArgumentKind::Path | ArgKind::ArgumentKind::String => {
			Some(json!(42))
		},

		ArgKind::ArgumentKind::JSON => None,

		ArgKind::ArgumentKind::Bool => Some(json!("yes")),

		ArgKind::ArgumentKind::Number => Some(json!("1")),

		ArgKind::ArgumentKind::Content => Some(json!(true)),
	}
}

#[test]
fn Every_Domain_Row_Has_A_Canonical_Method_Codec() {
	let Schema = Canonical::Current();

	let Codecs = Codecs::From_Schema(Schema);

	let mut Owned = 0usize;

	for Command in Domain_All::Fn() {
		let Descriptor = Schema
			.find(Command.wire)
			.unwrap_or_else(|| panic!("missing descriptor {}", Command.wire));

		if Descriptor.source != "CommandDescriptor::Domain" {
			// An earlier schema source owns the id; the domain row adds
			// nothing and keeps the earlier descriptor and codec.
			continue;
		}

		Owned += 1;

		assert_eq!(Descriptor.mechanism, Mechanism::Descriptor);

		let Signature = Descriptor.signature.as_ref().unwrap_or_else(|| {
			panic!("no synthesized signature for {}", Command.wire)
		});

		let Method = Codecs.find(Command.wire).unwrap_or_else(|| {
			panic!("no canonical method codec for {}", Command.wire)
		});

		assert_eq!(Method.id, Command.wire);

		assert_eq!(Method.params.len(), Command.args.len());

		assert_eq!(Method.params.len(), Signature.params.len());

		assert_eq!(Method.returns, Shape::Parse(Command.result_layout));

		assert_eq!(
			Method.return_kind,
			ReturnKind::Classify(Command.result_layout)
		);

		assert_eq!(Method.return_kind, Signature.return_kind);

		let Wire = DescriptorCodec::For(Command.wire).unwrap_or_else(|| {
			panic!("no descriptor codec for {}", Command.wire)
		});

		assert_eq!(Wire.args.len(), Method.params.len());

		for (Index, ((Param, Argument), Arg)) in Method
			.params
			.iter()
			.zip(Command.args.iter())
			.zip(Wire.args.iter())
			.enumerate()
		{
			assert_eq!(
				Param.name, Argument.name,
				"{} param {Index}",
				Command.wire
			);

			assert_eq!(
				Param.optional, !Argument.required,
				"{} param {Index}",
				Command.wire
			);

			assert!(!Param.rest, "{} param {Index}", Command.wire);

			assert_eq!(
				Param.shape,
				Shape_For_Domain_ArgKind(Argument.kind),
				"{} param {}",
				Command.wire,
				Param.name
			);

			assert_eq!(Arg.name, Param.name, "{} param {Index}", Command.wire);

			assert_eq!(
				Arg.required, !Param.optional,
				"{} param {Index}",
				Command.wire
			);

			assert_eq!(
				Arg.shape, Param.shape,
				"{} param {Index}",
				Command.wire
			);
		}

		assert_eq!(
			Method.Min_Args(),
			Command.args.iter().filter(|Arg| Arg.required).count(),
			"{}",
			Command.wire
		);

		assert_eq!(
			Method.Max_Args(),
			Some(Command.args.len()),
			"{}",
			Command.wire
		);

		assert_eq!(
			Codecs::Current().find(Command.wire),
			Some(Method),
			"{}",
			Command.wire
		);
	}

	assert!(Owned > 0, "no domain-owned canonical descriptors");

	assert!(Owned <= Domain_All::Fn().len());
}

#[test]
fn Domain_Method_Codecs_Validate_Declared_Arguments() {
	let Schema = Canonical::Current();

	let Codecs = Codecs::From_Schema(Schema);

	let mut Checked = 0usize;

	for Command in Domain_All::Fn() {
		let Some(Method) = Codecs.find(Command.wire) else {
			continue;
		};

		if Schema
			.find(Command.wire)
			.unwrap_or_else(|| panic!("missing descriptor {}", Command.wire))
			.source
			!= "CommandDescriptor::Domain"
		{
			continue;
		}

		Checked += 1;

		// Positional arguments in declaration order validate.
		let Positional: Vec<Value> = Command
			.args
			.iter()
			.map(|Argument| Valid_Value(Argument.kind))
			.collect();

		if let Err(Error) = Method.Validate_Args(&Positional) {
			panic!(
				"generated valid positional args failed for {}: {} (args: {:?})",
				Command.wire, Error, Positional
			);
		}

		// Named arguments keyed by the declared parameter name validate.
		let mut Named: Map<String, Value> = Map::new();

		for (Param, Argument) in Method.params.iter().zip(Command.args.iter()) {
			Named.insert(Param.name.clone(), Valid_Value(Argument.kind));
		}

		if let Err(Error) = Method.Validate_Named_Args(&Named) {
			panic!(
				"generated valid named args failed for {}: {} (args: {:?})",
				Command.wire, Error, Named
			);
		}

		// The first declared argument that has a wrong-typed value fails at its
		// positional path.
		for (Index, Argument) in Command.args.iter().enumerate() {
			let Some(Bad) = Invalid_Value(Argument.kind) else {
				continue;
			};

			let mut Bad_Args = Positional.clone();

			Bad_Args[Index] = Bad;

			let Error = match Method.Validate_Args(&Bad_Args) {
				Ok(()) => {
					panic!(
						"invalid arg accepted for {} at index {Index}",
						Command.wire
					)
				},

				Err(Error) => Error,
			};

			assert_eq!(
				Error.path,
				vec!["args".to_string(), format!("[{Index}]")],
				"{} index {Index}",
				Command.wire
			);

			assert_eq!(
				Error.expected,
				Method.params[Index].shape.Describe(),
				"{} index {Index}",
				Command.wire
			);

			break;
		}

		// Every parameter shape describes and re-parses deterministically.
		for Param in &Method.params {
			assert_eq!(
				Shape::Parse(&Param.shape.Describe()),
				Param.shape,
				"{} param {}",
				Command.wire,
				Param.name
			);
		}

		assert_eq!(
			Shape::Parse(&Method.returns.Describe()),
			Method.returns,
			"return of {}",
			Command.wire
		);
	}

	assert!(Checked > 0, "no domain-owned canonical method codecs checked");
}

use Reactor::Codec::Shape::Shape;
use Reactor::Schema::Mechanism::Mechanism;
use Reactor::Schema::ReturnKind::ReturnKind;
use serde_json::{Map, Value, json};

use crate::IPC::{
	CommandDescriptor::{All::Domain as Domain_All, ArgKind},
	ReactorCodecs::{Codecs, DescriptorCodec, Shape_For_Domain_ArgKind},
	ReactorSchema::Canonical::Canonical,
};
