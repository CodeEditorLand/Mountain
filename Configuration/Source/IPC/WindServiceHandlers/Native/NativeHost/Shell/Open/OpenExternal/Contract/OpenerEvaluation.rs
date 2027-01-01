//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Contract::OpenerEvaluation: canOpenUri evaluation

/// One `$canOpenUri` evaluation result.
#[derive(Clone, Debug)]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal)

struct ContractOpenerEvaluation
{

	/// Opener id this evaluation belongs to.
	pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) OpenerID:
		String,

	/// Extension identifier that registered the opener.
	pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) ExtensionID:
		String,

	/// `ExternalURIOpenerPriority` (`None=0`, `Option=1`, `Default=2`,
	/// `Preferred=3`).
	pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) Priority:
		i64,

	/// Optional target URI the opener wants opened instead of itself.
	pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) TargetURI:
		Option<String>,

	/// Transport or shape error, when the call failed.
	pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) Error:
		Option<String>,
}
