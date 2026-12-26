//! # LibraryMountain::IPC::ReactorDomainCommands::Descriptor::CancelPolicy: cancellation posture

/// How a command participates in cooperative cancellation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Enum {
	/// One-shot work that is never cancelled cooperatively.
	None,

	/// Work that may stop at a cancellation boundary.
	Cooperative,
}
