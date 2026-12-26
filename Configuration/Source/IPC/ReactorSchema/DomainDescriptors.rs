//! # LibraryMountain::IPC::ReactorSchema::DomainDescriptors: descriptors from domain command descriptors
//!
//! ## Contract
//!
//! - Every row of `ReactorDomainCommands::Descriptor::All::Fn()` is registered
//!   under id = `wire`, plane `Wind`, mechanism `Descriptor`, namespace/name
//!   split at the first `:` (falling back to the last `.`), no signature,
//!   contract/capability/fallback copied verbatim from the descriptor, empty
//!   provider and source `ReactorDomainCommands::Descriptor`.
//! - Rows are inserted through `Merge`, so the first descriptor registered for
//!   an id wins; this collector runs after `Descriptors` and before `Reverse`.
//! - The collector is compiled only with the `ReactorDomainCommands` feature;
//!   without it the source contributes zero descriptors.
//!
//! ## Limits
//!
//! - No signature is synthesized: domain descriptors declare typed arguments
//!   for `ReactorDomainCommands::Decode` and `ReactorCodecs::DescriptorCodec`,
//!   not a parsed schema signature, so `signature` stays `None` instead of
//!   fabricating one. `ReactorCodecs::Codecs` therefore derives no codec from
//!   these rows.
//! - `provider` is empty: the descriptor `target` names the existing handler or
//!   router the opt-in slice mirrors, not a canonical schema provider.
//! - No routing provenance is recorded. These rows describe native Wind
//!   handlers already reachable through the default dispatcher, not inbound
//!   generated surfaces, so `ReactorParity::Catalog` stays unchanged (the same
//!   rule as `Reverse` transport rows).
//! - Declared metadata is not behavioural proof.

use std::collections::BTreeMap;

use Reactor::Schema::{Descriptor, Mechanism, Plane};

use super::Merge::Merge;

/// Register every compiled domain command descriptor into `Into` (first id
/// wins). Records no routing provenance.
pub fn Collect(Into:&mut BTreeMap<String, Descriptor>) {
	for Command in crate::IPC::ReactorDomainCommands::Descriptor::All::Fn() {
		let (Namespace, Name) = Split_Wire(Command.wire);

		Merge(
			Into,
			Descriptor {
				id:Command.wire.to_string(),
				plane:Plane::Wind,
				mechanism:Mechanism::Descriptor,
				namespace:Namespace,
				name:Name,
				signature:None,
				contract:Command.contract,
				capability:Some(Command.capability),
				fallback:Some(Command.fallback),
				provider:String::new(),
				source:"ReactorDomainCommands::Descriptor".to_string(),
			},
		);
	}
}

/// Split a domain wire string into namespace and name at the first `:`, else
/// the last `.`.
pub fn Split_Wire(Wire:&str) -> (String, String) {
	if let Some(Colon) = Wire.find(':') {
		return (Wire[..Colon].to_string(), Wire[Colon + 1..].to_string());
	}

	if let Some(Dot) = Wire.rfind('.') {
		return (Wire[..Dot].to_string(), Wire[Dot + 1..].to_string());
	}

	(String::new(), Wire.to_string())
}
