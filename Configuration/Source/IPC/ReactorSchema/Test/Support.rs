//! # LibraryMountain::IPC::ReactorSchema::Test::Support: shared fact readers and expected counts
//!
//! ## Contract
//!
//! - `API_Rows`, `API_Keys`, `Dts_Pairs`, `Dts_IDs`, `Dts_Only_IDs`,
//!   `Effect_Methods`, `RPC_Surfaces`/`Descriptor_Wires`, `Domain_Wires` and
//!   `Reverse_IDs` read the live embedded facts and generated tables.
//! - `Earlier_Than_Effect`, `Earlier_Than_RPC`, `Earlier_Than_Descriptors`,
//!   `Earlier_Than_Domain` and `Earlier_Than_Reverse` return the id sets
//!   registered by earlier sources in precedence order.
//! - `New_Domain_Wires` and `New_Descriptor_Wires` are the live domain and file
//!   command descriptor wires not already claimed by an earlier source.
//! - `Expected_Total`, `Expected_Events` and `Expected_Capability_Count`
//!   compute the independent expectations the summary must match, including the
//!   `ReactorDomainCommands` source when its feature is enabled.
//!
//! ## Limits
//!
//! - These helpers re-read the facts; they never call the collector functions
//!   they check against.

use std::collections::BTreeSet;

use Reactor::Schema::{ReturnKind, Signature};

use super::super::{Facts, Merge::Unknown_Contract};

/// The live `vscode-api.json` rows.
pub fn API_Rows() -> Vec<serde_json::Value> { Facts::Rows(Facts::VSCODE_API) }

/// The non-empty `Key` values of `vscode-api.json`.
pub fn API_Keys() -> BTreeSet<String> {
	API_Rows()
		.iter()
		.map(|Row| Facts::Text(Row, "Key"))
		.filter(|Key| !Key.is_empty())
		.collect()
}

/// The member segment after the last `.` of a dotted key.
pub fn API_Name(Key:&str) -> &str { Key.rsplit('.').next().unwrap_or(Key) }

/// API keys whose descriptor contract must be `Event`.
pub fn API_Event_IDs() -> BTreeSet<String> {
	API_Rows()
		.iter()
		.filter_map(|Row| {
			let Key = Facts::Text(Row, "Key");

			if Key.is_empty() {
				return None;
			}

			let Parsed = Signature::Parse(&Facts::Text(Row, "Signature"));

			if Parsed.return_kind == ReturnKind::Event
				|| API_Name(&Key).starts_with("onDid")
			{
				Some(Key)
			} else {
				None
			}
		})
		.collect()
}

/// The `[namespace, name]` pairs of the `vscode-dts.json` `surface` array.
pub fn Dts_Pairs() -> Vec<(String, String)> {
	let Ok(Document) =
		serde_json::from_str::<serde_json::Value>(Facts::VSCODE_DTS)
	else {
		return Vec::new();
	};

	let Some(Surface) =
		Document.get("surface").and_then(serde_json::Value::as_array)
	else {
		return Vec::new();
	};

	Surface
		.iter()
		.filter_map(|Pair| {
			let Pair = Pair.as_array()?;

			let Namespace = Pair.first()?.as_str()?;

			let Name = Pair.get(1)?.as_str()?;

			Some((Namespace.to_string(), Name.to_string()))
		})
		.collect()
}

/// Unique ids of the `vscode-dts.json` surface pairs.
pub fn Dts_IDs() -> BTreeSet<String> {
	Dts_Pairs()
		.iter()
		.map(|(Namespace, Name)| format!("{Namespace}.{Name}"))
		.collect()
}

/// `vscode-dts.json` ids not already declared by `vscode-api.json`.
pub fn Dts_Only_IDs() -> BTreeSet<String> {
	let API = API_Keys();

	Dts_IDs().into_iter().filter(|ID| !API.contains(ID)).collect()
}

/// Unique method ids of the generated effect claim table.
pub fn Effect_Methods() -> BTreeSet<String> {
	crate::EffectClaims::Rows
		.iter()
		.map(|&(_, Method, _)| Method.to_string())
		.collect()
}

/// IDs registered before the effect claim source: API rows and dts pairs.
pub fn Earlier_Than_Effect() -> BTreeSet<String> {
	let mut IDs = API_Keys();

	IDs.extend(Dts_IDs());

	IDs
}

/// IDs registered before the Water RPC source.
pub fn Earlier_Than_RPC() -> BTreeSet<String> {
	let mut IDs = Earlier_Than_Effect();

	IDs.extend(Effect_Methods());

	IDs
}

/// Every `Surface` of the generated Water RPC tables.
#[cfg(feature = "Water_Generated")]
pub fn RPC_Surfaces() -> BTreeSet<String> {
	use crate::Generated::RPC;

	let mut Surfaces:BTreeSet<String> = BTreeSet::new();

	for Method in RPC::METHODS {
		Surfaces.insert(Method.Surface.to_string());
	}

	for Dispatch in RPC::DISPATCH {
		Surfaces.insert(Dispatch.Surface.to_string());
	}

	for Handler in RPC::HANDLERS {
		Surfaces.insert(Handler.Surface.to_string());
	}

	for Gap in RPC::GAPS {
		Surfaces.insert(Gap.Surface.to_string());
	}

	Surfaces
}

/// Every compiled command descriptor wire.
#[cfg(feature = "ReactorCommands")]
pub fn Descriptor_Wires() -> BTreeSet<String> {
	crate::IPC::ReactorCommands::Descriptor::All::Fn()
		.iter()
		.map(|Command| Command.wire.to_string())
		.collect()
}

/// Every compiled domain command descriptor wire, or the empty set when
/// `ReactorDomainCommands` is disabled.
pub fn Domain_Wires() -> BTreeSet<String> {
	#[cfg(feature = "ReactorDomainCommands")]
	{
		crate::IPC::ReactorDomainCommands::Descriptor::All::Fn()
			.iter()
			.map(|Command| Command.wire.to_string())
			.collect()
	}

	#[cfg(not(feature = "ReactorDomainCommands"))]
	{
		BTreeSet::new()
	}
}

/// IDs registered before the descriptor source.
pub fn Earlier_Than_Descriptors() -> BTreeSet<String> {
	let mut IDs = Earlier_Than_RPC();

	#[cfg(feature = "Water_Generated")]
	IDs.extend(RPC_Surfaces());

	IDs
}

/// IDs registered before the domain descriptor source: every earlier source,
/// including compiled file command descriptors.
pub fn Earlier_Than_Domain() -> BTreeSet<String> {
	let mut IDs = Earlier_Than_Descriptors();

	#[cfg(feature = "ReactorCommands")]
	IDs.extend(Descriptor_Wires());

	IDs
}

/// Domain command descriptor wires not claimed by an earlier source.
pub fn New_Domain_Wires() -> BTreeSet<String> {
	let Earlier = Earlier_Than_Domain();

	Domain_Wires().into_iter().filter(|Wire| !Earlier.contains(Wire)).collect()
}

/// File and domain command descriptor wires not claimed by an earlier source.
pub fn New_Descriptor_Wires() -> BTreeSet<String> {
	let mut IDs = New_Domain_Wires();

	#[cfg(feature = "ReactorCommands")]
	{
		let Earlier = Earlier_Than_Descriptors();

		IDs.extend(
			Descriptor_Wires()
				.into_iter()
				.filter(|Wire| !Earlier.contains(Wire)),
		);
	}

	IDs
}

/// Every manifest row id of a generated reverse transport route.
pub fn Reverse_IDs() -> BTreeSet<String> {
	crate::Generated_Transport::Entries()
		.into_iter()
		.filter(|Entry| Entry.ID.starts_with("Reverse/"))
		.map(|Entry| Entry.ID)
		.collect()
}

/// IDs registered before the reverse transport source: every earlier source,
/// including compiled file and domain command descriptors.
pub fn Earlier_Than_Reverse() -> BTreeSet<String> {
	let mut IDs = Earlier_Than_Domain();

	IDs.extend(Domain_Wires());

	IDs
}

/// Expected canonical descriptor count: the union of every source id.
pub fn Expected_Total() -> usize {
	let mut IDs = Earlier_Than_RPC();

	#[cfg(feature = "Water_Generated")]
	IDs.extend(RPC_Surfaces());

	#[cfg(feature = "ReactorCommands")]
	IDs.extend(Descriptor_Wires());

	IDs.extend(Domain_Wires());

	IDs.extend(Reverse_IDs());

	IDs.len()
}

/// Expected `Event` contract count of the API and dts facts alone.
pub fn Expected_API_Events() -> usize {
	let mut Events = API_Event_IDs().len();

	for ID in Dts_Only_IDs() {
		if API_Name(&ID).starts_with("onDid") {
			Events += 1;
		}
	}

	Events
}

/// Expected count of descriptors whose contract kind is `Event`, including
/// domain command descriptors carrying an `Event` contract. Reverse routes use
/// `Contract::Notification()` for `/Notification` rows, so they do not
/// contribute here.
pub fn Expected_Events() -> usize {
	let mut Events = Expected_API_Events();

	#[cfg(feature = "ReactorDomainCommands")]
	{
		let Earlier = Earlier_Than_Domain();

		for Command in crate::IPC::ReactorDomainCommands::Descriptor::All::Fn()
		{
			if Command.contract.kind == Reactor::Routing::Kind::Event
				&& !Earlier.contains(Command.wire)
			{
				Events += 1;
			}
		}
	}

	Events
}

/// Expected count of descriptors carrying a capability (new file and domain
/// descriptor wires).
pub fn Expected_Capability_Count() -> usize { New_Descriptor_Wires().len() }

/// The conservative unknown contract, restated independently of the builder.
pub fn Expected_Unknown_Contract() -> Reactor::Routing::Contract {
	Reactor::Routing::Contract {
		kind:Reactor::Routing::Kind::Unknown,

		ordered:true,

		cancellable:false,

		mutating:true,

		idempotent:false,
	}
}

/// Assert the builder's conservative contract equals the independent
/// expectation.
pub fn Assert_Unknown_Contract(Contract:Reactor::Routing::Contract) {
	assert_eq!(Contract, Expected_Unknown_Contract());

	assert_eq!(Contract, Unknown_Contract());
}
