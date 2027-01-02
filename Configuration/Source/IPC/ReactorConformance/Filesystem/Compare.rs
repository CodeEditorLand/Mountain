//! # LibraryMountain::IPC::ReactorConformance::Filesystem::Compare: one native-versus-fast differential check
//!
//! ## Contract
//!
//! - `Fn(wire, name, arguments, direct)` invokes the native handler `direct`
//!   with a copy of `arguments`, then invokes
//!   `CommandRuntime::Dispatch::Try::Fn::<Slice::File>(wire, arguments)`.
//! - The check is named `"{wire}/{name}"`, belongs to `surface = wire` and
//!   family `"FileSystem"`, and passes only when the fast path returned `Some`
//!   of exactly the native `Result<Value, String>`.
//! - Any difference records `Failed` with both observed outcomes.
//!
//! ## Limits
//!
//! - The native call runs first; callers must pass arguments whose native
//!   execution does not change what the fast path observes (true for all
//!   read-only cases and for error-only write cases).

/// Compares one native handler outcome with the fast-path outcome.
pub async fn Fn<F, Fut>(
	Wire: &str,

	Name: &str,

	Arguments: &[Value],

	Direct: F,
) -> Check
where
	F: FnOnce(Vec<Value>) -> Fut,
	Fut: std::future::Future<Output = Result<Value, String>>, {
	let Name = format!("{Wire}/{Name}");

	let Native = Direct(Arguments.to_vec()).await;

	let Fast = crate::IPC::CommandRuntime::Dispatch::Try::Fn::<
		crate::IPC::CommandRuntime::Slice::File,
	>(Wire, Arguments)
	.await;

	if Fast == Some(Native.clone()) {
		Check::Passed(Name, Wire, "FileSystem")
	} else {
		Check::Failed(
			Name,
			Wire,
			"FileSystem",
			format!("expected native {Native:?}, got fast-path {Fast:?}"),
		)
	}
}

use Reactor::Conformance::Check::Check;
use serde_json::Value;
