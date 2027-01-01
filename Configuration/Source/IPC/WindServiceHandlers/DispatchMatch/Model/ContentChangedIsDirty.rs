//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ContentChangedIsDirty: dirty state for a Sky content push
/// Dirty state to report to Cocoon for a Sky content push.
///
/// The stored document is the only record Mountain keeps of "differs from
/// disk", so the event carries that flag. A URI Mountain does not track is
/// not known to be dirty - claiming otherwise is a literal, not state.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(
	Document:Option<
		&crate::ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO,

	>,
) -> bool {

	Document.map(|D| D.IsDirty).unwrap_or(false)
}
