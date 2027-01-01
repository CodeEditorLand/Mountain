//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Account: struct

/// One account `{ authenticationProviderId, token }`.
#[derive(Clone, Debug, Default)]
pub struct Account {

	/// Authentication provider id the store lists.
	pub AuthenticationProviderId: String,

	/// The auth token.
	pub Token: String,
}
