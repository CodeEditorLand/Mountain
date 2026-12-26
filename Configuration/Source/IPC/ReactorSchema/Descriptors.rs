//! # LibraryMountain::IPC::ReactorSchema::Descriptors: descriptors from command descriptors
//!
//! ## Contract
//!
//! - Every row of `ReactorCommands::Descriptor::All::Fn()` is registered under
//!   id = `wire`, plane `Wind`, mechanism `Descriptor`, namespace/name split at
//!   the first `:` (falling back to the last `.`), provider = handler `target`,
//!   source `ReactorCommands::Descriptor`.
//! - The contract is `Contract::ReadOnlyRequest()` when the wire verb (text
//!   after the last `:`) starts with `read`, `stat`, `exists` or `realpath`,
//!   otherwise `Contract::Request()`.
//! - The signature is synthesized from the descriptor's declared `ArgSpec` rows
//!   (parameter name verbatim, type = `ArgKind` label, optional = not required,
//!   never rest) and its `result_layout` as the verbatim return text; return
//!   kind is `ReturnKind::Classify(result_layout)`. `raw` is the synthesized
//!   text `wire(params): result_layout`.
//! - Capability and fallback are the descriptor's declared values.
//! - Every row records `Sources::Descriptor` provenance under its `wire`, with
//!   owner `ReactorCommands`, the descriptor's capability and its inferred
//!   contract, even when an earlier source owns the canonical descriptor.
//!
//! ## Limits
//!
//! - The signature is synthesized typed metadata, not verbatim TypeScript; the
//!   type text is the declared argument kind label (`path`, `string`, `json`,
//!   `bool`, `number` or `content`).
//! - Argument source positions are not encoded in the signature parameters,
//!   which follow `args` declaration order.

use std::collections::BTreeMap;

use Reactor::{
	Routing::Contract,
	Schema::{Descriptor, Mechanism, Param, Plane, ReturnKind, Signature},
};

use super::{
	Merge::Merge,
	Provenance::{Provenance as ProvenanceMap, Sources},
};

/// Register every compiled command descriptor into `Into` (first id wins) and
/// record its routing provenance.
pub fn Collect(
	Into:&mut BTreeMap<String, Descriptor>,

	Provenance:&mut ProvenanceMap,
) {

	for Command in crate::IPC::ReactorCommands::Descriptor::All::Fn() {
		let (Namespace, Name) = Split_Wire(Command.wire);

		let Contract = Contract_Of(Command.wire);

		Provenance.record(
			Command.wire,

			Sources::Descriptor,

			"ReactorCommands",

			None,

			Some(Command.capability),

			Some(Contract),
		);

		Merge(
			Into,

			Descriptor {
				id:Command.wire.to_string(),
				plane:Plane::Wind,
				mechanism:Mechanism::Descriptor,
				namespace:Namespace,
				name:Name,
				signature:Some(Signature_Of(Command)),
				contract:Contract,
				capability:Some(Command.capability),
				fallback:Some(Command.fallback),
				provider:Command.target.to_string(),
				source:"ReactorCommands::Descriptor".to_string(),
			},
		);
	}
}

/// Split a wire string into namespace and name at the first `:`, else last `.`.
pub fn Split_Wire(Wire:&str) -> (String, String) {

	if let Some(Colon) = Wire.find(':') {
		return (Wire[..Colon].to_string(), Wire[Colon + 1..].to_string());
	}

	if let Some(Dot) = Wire.rfind('.') {
		return (Wire[..Dot].to_string(), Wire[Dot + 1..].to_string());
	}

	(String::new(), Wire.to_string())
}

/// Descriptor contract inferred from the wire verb.
pub fn Contract_Of(Wire:&str) -> Contract {

	let Verb = Wire.rsplit(':').next().unwrap_or(Wire);

	let Read_Only = ["read", "stat", "exists", "realpath"]
		.iter()
		.any(|Prefix| Verb.starts_with(Prefix));

	if Read_Only { Contract::ReadOnlyRequest() } else { Contract::Request() }
}

/// The declared type label of one argument kind.
pub fn Arg_Type(
	Kind:crate::IPC::ReactorCommands::Descriptor::ArgKind::Enum,
) -> &'static str {

	use crate::IPC::ReactorCommands::Descriptor::ArgKind::Enum;

	match Kind {
		Enum::Path => "path",

		Enum::String => "string",

		Enum::Json => "json",

		Enum::Bool => "bool",

		Enum::Number => "number",

		Enum::Content => "content",
	}
}

/// Synthesize the typed signature of one compiled command descriptor.
pub fn Signature_Of(
	Command:&crate::IPC::ReactorCommands::Descriptor::CommandDescriptor::Struct,
) -> Signature {

	let Params:Vec<Param> = Command
		.args
		.iter()
		.map(|Argument| {
			Param {
				name:Argument.name.to_string(),
				ty:Arg_Type(Argument.kind).to_string(),
				optional:!Argument.required,
				rest:false,
			}
		})
		.collect();

	let Returns = Command.result_layout.to_string();

	let Rendered:Vec<String> = Params
		.iter()
		.map(|Param| {
			let Rest = if Param.rest { "..." } else { "" };

			let Optional = if Param.optional { "?" } else { "" };

			if Param.ty.is_empty() {
				format!("{Rest}{}{Optional}", Param.name)
			} else {
				format!("{Rest}{}{Optional}: {}", Param.name, Param.ty)
			}
		})
		.collect();

	let Raw = format!("{}({}): {}", Command.wire, Rendered.join(", "), Returns);

	Signature {
		params:Params,

		return_kind:ReturnKind::Classify(&Returns),

		returns:Returns,

		raw:Raw,
	}
}
