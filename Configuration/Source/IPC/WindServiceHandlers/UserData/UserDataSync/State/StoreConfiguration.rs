//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::StoreConfiguration: struct

/// One product `configurationSync.store` object.
#[derive(Clone, Debug, Default)]
pub struct StoreConfiguration {

	/// The active store URL.
	pub Url: String,

	/// The stable store URL.
	pub StableUrl: String,

	/// The insiders store URL.
	pub InsidersUrl: String,

	/// Whether the workbench may switch store type.
	pub CanSwitch: bool,

	/// Accepted authentication provider ids.
	pub Providers: Vec<String>,
}
