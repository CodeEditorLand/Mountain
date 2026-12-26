//! # LibraryMountain::IPC::ReactorSchema::Test::Support: shared fact readers and expected counts
//!
//! ## Contract
//!
//! - `Api_Rows`, `Api_Keys`, `Dts_Pairs`, `Dts_Ids`, `Dts_Only_Ids`,
//!   `Effect_Methods` and `Rpc_Surfaces`/`Descriptor_Wires` read the live
//!   embedded facts and generated tables.
//! - `Earlier_Than_Effect`, `Earlier_Than_Rpc` and `Earlier_Than_Descriptors`
//!   return the id sets registered by earlier sources in precedence order.
//! - `Expected_Total`, `Expected_Events` and `Expected_Capability_Count`
//!   compute the independent expectations the summary must match.
//!
//! ## Limits
//!
//! - These helpers re-read the facts; they never call the collector functions
//!   they check against.

use std::collections::BTreeSet;

use Reactor::Schema::{ReturnKind, Signature};

use super::super::{Facts, Merge::Unknown_Contract};

/// The live `vscode-api.json` rows.
pub fn Api_Rows() -> Vec<serde_json::Value> { Facts::Rows(Facts::VSCODE_API) }

/// The non-empty `Key` values of `vscode-api.json`.
pub fn Api_Keys() -> BTreeSet<String> {

	Api_Rows()
		.iter()
		.map(|Row| Facts::Text(Row, "Key"))
		.filter(|Key| !Key.is_empty())
		.collect()
}

/// The member segment after the last `.` of a dotted key.
pub fn Api_Name(Key:&str) -> &str { Key.rsplit('.').next().unwrap_or(Key) }

/// API keys whose descriptor contract must be `Event`.
pub fn Api_Event_Ids() -> BTreeSet<String> {

	Api_Rows()
		.iter()
		.filter_map(|Row| {
			let Key = Facts::Text(Row, "Key");

			if Key.is_empty() {
				return None;
			}

			let Parsed = Signature::Parse(&Facts::Text(Row, "Signature"));

			if Parsed.return_kind == ReturnKind::Event
				|| Api_Name(&Key).starts_with("onDid")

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
pub fn Dts_Ids() -> BTreeSet<String> {

	Dts_Pairs()
		.iter()
		.map(|(Namespace, Name)| format!("{Namespace}.{Name}"))
		.collect()
}

/// `vscode-dts.json` ids not already declared by `vscode-api.json`.
pub fn Dts_Only_Ids() -> BTreeSet<String> {

	let Api = Api_Keys();

	Dts_Ids().into_iter().filter(|Id| !Api.contains(Id)).collect()
}

/// Unique method ids of the generated effect claim table.
pub fn Effect_Methods() -> BTreeSet<String> {

	crate::EffectClaims::Rows
		.iter()
		.map(|&(_, Method, _)| Method.to_string())
		.collect()
}

/// Ids registered before the effect claim source: API rows and dts pairs.
pub fn Earlier_Than_Effect() -> BTreeSet<String> {

	let mut Ids = Api_Keys();

	Ids.extend(Dts_Ids());

	Ids
}

/// Ids registered before the Water RPC source.
pub fn Earlier_Than_Rpc() -> BTreeSet<String> {

	let mut Ids = Earlier_Than_Effect();

	Ids.extend(Effect_Methods());

	Ids
}

/// Every `Surface` of the generated Water RPC tables.
#[cfg(feature = "Water_Generated")]
pub fn Rpc_Surfaces() -> BTreeSet<String> {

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

/// Ids registered before the descriptor source.
pub fn Earlier_Than_Descriptors() -> BTreeSet<String> {

	let mut Ids = Earlier_Than_Rpc();

	#[cfg(feature = "Water_Generated")]
	Ids.extend(Rpc_Surfaces());

	Ids
}

/// Expected canonical descriptor count: the union of every source id.
pub fn Expected_Total() -> usize {

	let mut Ids = Earlier_Than_Rpc();

	#[cfg(feature = "Water_Generated")]
	Ids.extend(Rpc_Surfaces());

	#[cfg(feature = "ReactorCommands")]
	Ids.extend(Descriptor_Wires());

	Ids.len()
}

/// Expected count of descriptors whose contract kind is `Event`.
pub fn Expected_Events() -> usize {

	let mut Events = Api_Event_Ids().len();

	for Id in Dts_Only_Ids() {
		if Api_Name(&Id).starts_with("onDid") {
			Events += 1;
		}
	}

	Events
}

/// Expected count of descriptors carrying a capability (new descriptor wires).
pub fn Expected_Capability_Count() -> usize {

	#[cfg(feature = "ReactorCommands")]
	{
		let Earlier = Earlier_Than_Descriptors();

		Descriptor_Wires()
			.iter()
			.filter(|Wire| !Earlier.contains(*Wire))
			.count()
	}

	#[cfg(not(feature = "ReactorCommands"))]
	{
		0
	}
}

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
