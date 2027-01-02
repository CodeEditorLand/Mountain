//! # LibraryMountain::IPC::ReactorSchema::DomainDescriptors: descriptors from domain command descriptors
//!
//! ## Contract
//!
//! - Every row of `CommandDescriptor::All::Domain::Fn()` is registered under id
//!   = `wire`, plane `Wind`, mechanism `Descriptor`, namespace/name split at
//!   the first `:` (falling back to the last `.`), a signature synthesized from
//!   the descriptor's declared `ArgSpec` rows (parameter name verbatim, type =
//!   declared `ArgKind` label, optional = not required, never rest) and its
//!   `result_layout` as the verbatim return text, contract, capability and
//!   fallback copied verbatim from the descriptor, empty provider and source
//!   `CommandDescriptor::Domain`.
//! - The signature's return kind is `ReturnKind::Classify(result_layout)` and
//!   `raw` is the synthesized text `wire(params): result_layout`.
//! - Rows are inserted through `Merge`, so the first descriptor registered for
//!   an id wins; this collector runs after `Descriptors` and before `Reverse`.
//! - The collector is compiled only with the `ReactorDomainCommands` feature;
//!   without it the source contributes zero descriptors.
//!
//! ## Limits
//!
//! - The signature is synthesized typed metadata, not verbatim TypeScript; the
//!   type text is the declared argument kind label (`path`, `string`, `json`,
//!   `bool`, `number` or `content`). Argument source positions (`Positional`,
//!   `Named`, `Field`) are not encoded in the signature parameters, which
//!   follow `args` declaration order; `ReactorCodecs::DescriptorCodec` remains
//!   the wire-argument authority because it locates each argument by source.
//! - Return layouts are human-readable prose (for example `"null"`, `"boolean"`
//!   or `"string[] of matching URIs"`), not machine schemas.
//!   `ReactorCodecs::MethodCodec` parses them tolerantly for advisory return
//!   validation; `ReactorCodecs::DescriptorCodec` keeps descriptor results as
//!   `Any`.
//! - `provider` is empty: the descriptor `target` names the existing handler or
//!   router the opt-in slice mirrors, not a canonical schema provider.
//! - No routing provenance is recorded. These rows describe native Wind
//!   handlers already reachable through the default dispatcher, not inbound
//!   generated surfaces, so `ReactorParity::Catalog` stays unchanged (the same
//!   rule as `Reverse` transport rows).
//! - Declared metadata is not behavioural proof.

use Reactor::Schema::Descriptor::Descriptor;
use Reactor::Schema::Mechanism::Mechanism;
use Reactor::Schema::Param::Param;
use Reactor::Schema::Plane::Plane;
use Reactor::Schema::ReturnKind::ReturnKind;
use Reactor::Schema::Signature::Signature;

use super::Merge::Merge;

/// Register every compiled domain command descriptor into `Into` (first id
/// wins). Records no routing provenance.
pub fn Collect(Into: &mut BBTreeMap<String, Descriptor>) {
	for Command in crate::IPC::CommandDescriptor::All::Domain::Fn() {
		let (Namespace, Name) = Split_Wire(Command.wire);

		Merge(
			Into,
			Descriptor {
				id: Command.wire.to_string(),
				plane: Plane::Wind,
				mechanism: Mechanism::Descriptor,
				namespace: Namespace,
				name: Name,
				signature: Some(Signature_Of(Command)),
				contract: Command.contract,
				capability: Some(Command.capability),
				fallback: Some(Command.fallback),
				provider: String::new(),
				source: "CommandDescriptor::Domain".to_string(),
			},
		);
	}
}

/// Split a domain wire string into namespace and name at the first `:`, else
/// the last `.`.
pub fn Split_Wire(Wire: &str) -> (String, String) {
	if let Some(Colon) = Wire.find(':') {
		return (Wire[..Colon].to_string(), Wire[Colon + 1..].to_string());
	}

	if let Some(Dot) = Wire.rfind('.') {
		return (Wire[..Dot].to_string(), Wire[Dot + 1..].to_string());
	}

	(String::new(), Wire.to_string())
}

/// The declared type label of one domain argument kind.
pub fn Arg_Type(
	Kind: crate::IPC::CommandDescriptor::ArgKind::ArgumentKind,
) -> &'static str {
	use crate::IPC::CommandDescriptor::ArgKind::ArgumentKind;

	match Kind {
		ArgumentKind::Path => "path",

		ArgumentKind::String => "string",

		ArgumentKind::JSON => "json",

		ArgumentKind::Bool => "bool",

		ArgumentKind::Number => "number",

		ArgumentKind::Content => "content",
	}
}

/// Synthesize the typed signature of one compiled domain command descriptor.
pub fn Signature_Of(
	Command:&crate::IPC::CommandDescriptor::CommandDescriptor::CommandDescriptor,
) -> Signature {
	let Params: Vec<Param> = Command
		.args
		.iter()
		.map(|Argument| {
			Param {
				name: Argument.name.to_string(),
				ty: Arg_Type(Argument.kind).to_string(),
				optional: !Argument.required,
				rest: false,
			}
		})
		.collect();

	let Returns = Command.result_layout.to_string();

	let Rendered: Vec<String> = Params
		.iter()
		.map(|Param| {
			let Optional = if Param.optional { "?" } else { "" };

			if Param.ty.is_empty() {
				format!("{}{Optional}", Param.name)
			} else {
				format!("{}{Optional}: {}", Param.name, Param.ty)
			}
		})
		.collect();

	let Raw = format!("{}({}): {}", Command.wire, Rendered.join(", "), Returns);

	Signature {
		params: Params,

		return_kind: ReturnKind::Classify(&Returns),

		returns: Returns,

		raw: Raw,
	}
}

use bbtree::unsync::BBTreeMap;