//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Contract::Encode: structured value encoder

/// How a structured setting's value becomes a canonical JSON string.
#[derive(Clone, Copy)]
pub(in crate::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize)

enum ContractEncode {

	/// Carry the value whatever its shape.
	Pass,

	/// Carry only an array value.
	Array,

	/// Carry only an object value.
	Object,

	/// Carry an object of strings (numbers/booleans stringified).
	StringMap,

	/// Carry the `{ name: { source, autoUpdate? } }` marketplace map as the
	/// `{ name: source-or-json }` policy dict.
	ExtraMarketplaces,
}
