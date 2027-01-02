//! # MountainComposition::Tauri::Asset_Proactor::Handle::IsClosed: whether the session command port refuses new requests

impl super::Struct {
	/// Whether the session command port refuses new requests.
	pub fn is_closed(&self) -> bool { self.Inner.Actor.is_closed() }
}
