//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Contract::OpenerCandidate: external URI opener candidate

/// One external-URI-opener candidate for a scheme.
#[derive(Clone, Debug)]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal)

struct ContractOpenerCandidate
{

	/// Opener id supplied by the extension.
	pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) OpenerID:
		String,

	/// Extension identifier that registered the opener.
	pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) ExtensionID:
		String,

	/// Registration timestamp (milliseconds since the Unix epoch), used to
	/// preserve registration order.
	pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) RegisteredAt:
		u64,
}
