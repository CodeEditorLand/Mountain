//! # LibraryMountain::IPC::ReactorSchema::VSCodeAPI: typed signature enrichment over the canonical dts projection
//!
//! ## Contract
//!
//! - `Enrich` runs after the canonical `VSCodeDts` projection and updates the
//!   routing fields of each endpoint with the typed `VSCodeAPI` signature row:
//!   id = `Key`, plane and mechanism from the row `Plane`/`Mechanism` labels,
//!   namespace = text before the first `.`, name = text after the last `.`,
//!   signature = `Signature::Parse(Signature)`.
//! - The contract is `Contract::Event()` when the parsed return kind is `Event`
//!   or the name starts with `onDid`, otherwise
//!   `Contract::Request().cancellable(true)`.
//! - Provider and source are the row `Provider` and `Source` strings verbatim;
//!   capability and fallback stay `None`.
//! - Every non-empty typed API key MUST already have a canonical descriptor
//!   (the canonical `SurfaceDescriptor` family `VSCodeAPI` projection covers
//!   every typed key). `Enrich` returns an error naming every typed key without
//!   a canonical row and never inserts an API-only descriptor, so the routing
//!   plane cannot drift from the canonical surface rows.
//!
//! ## Limits
//!
//! - Routing signature enrichment only: surface identity, kind and dts
//!   membership stay owned by the canonical `SurfaceDescriptor` projection. The
//!   canonical `VSCodeDTSSurface` inventory covers every top-level namespace
//!   (including ambient declarations without `export`), so every typed API key
//!   already has a canonical row before enrichment.
//! - Mutability is not inferred from the method name, so non-event rows keep
//!   the conservative request contract.

/// Enrich the canonical descriptors with typed API signatures. Returns an error
/// naming every typed key that has no canonical descriptor; no API-only
/// descriptor is inserted.
pub fn Enrich(Into: &mut BBTreeMap<String, Descriptor>) -> Result<(), String> {
	let mut Missing: Vec<String> = Vec::new();

	for Row in crate::Generated_Fact_VSCodeAPI::Rows {
		let Key = Row.Key;

		if Key.is_empty() {
			continue;
		}

		let (Namespace, Name) = Split_Key(Key);

		let Signature = Signature::Parse(Row.Signature);

		let Contract = if Signature.return_kind == ReturnKind::Event
			|| Name.starts_with("onDid")
		{
			Contract::Event()
		} else {
			Contract::Request().cancellable(true)
		};

		let Descriptor = Descriptor {
			id: Key.to_string(),

			plane: Plane::From_Label(Row.Plane),

			mechanism: Mechanism::From_Label(Row.Mechanism),

			namespace: Namespace,

			name: Name,

			signature: Some(Signature),

			contract: Contract,

			capability: None,

			fallback: None,

			provider: Row.Provider.to_string(),

			source: Row.Source.to_string(),
		};

		match Into.get_mut(Key) {
			Some(Existing) => *Existing = Descriptor,

			None => Missing.push(Key.to_string()),
		}
	}

	Missing.sort();

	if Missing.is_empty() {
		return Ok(());
	}

	Err(format!(
		"VSCodeAPI enrichment: {} typed API key(s) have no canonical SurfaceDescriptor row: {}",
		Missing.len(),
		Missing.join(", ")
	))
}

/// Split a dotted key at the first `.` for the namespace and the last `.` for
/// the name.
pub fn Split_Key(Key: &str) -> (String, String) {
	let Namespace = match Key.find('.') {
		Some(Dot) => Key[..Dot].to_string(),

		None => String::new(),
	};

	(
		Namespace,
		match Key.rfind('.') {
			Some(Dot) => Key[Dot + 1..].to_string(),

			None => Key.to_string(),
		},
	)
}

use Reactor::Routing::Contract::Contract;
use Reactor::Schema::Descriptor::Descriptor;
use Reactor::Schema::Mechanism::Mechanism;
use Reactor::Schema::Plane::Plane;
use Reactor::Schema::ReturnKind::ReturnKind;
use Reactor::Schema::Signature::Signature;
use bbtree::unsync::BBTreeMap;
