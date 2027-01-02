//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::StoreRoot::RefuseHttp: the refusal message for an http(s) store root

/// The refusal message for an http(s) store root.
pub fn Fn(Url: &str) -> String {
	format!(
		"sync store {Url} is not a local directory root: Mountain serves the Land sync store protocol only for <FiddeeRoot>/sync/store or a file: LAND_SYNC_STORE_URL; an HTTP store server is not implemented, so nothing was changed"
	)
}
