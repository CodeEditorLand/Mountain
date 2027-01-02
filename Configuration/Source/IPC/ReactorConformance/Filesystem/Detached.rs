//! # LibraryMountain::IPC::ReactorConformance::Filesystem::Detached: oracle helpers for detached file wires
//!
//! ## Contract
//!
//! - `Try(Wire, Arguments)` invokes
//!   `CommandRuntime::Dispatch::Try::Fn::<Slice::File>` with no runtime
//!   context, the detached fast path used when no `RunTime` is supplied.
//! - `Expect_Null`, `Expect_Error`, `Expect_Error_Prefix` and
//!   `Expect_Error_Contains` accumulate structured problems instead of
//!   panicking, and `Verdict` turns the accumulated problems into one
//!   `Passed`/`Failed` check named `"{Wire}/{Name}"` for family `"FileSystem"`.
//!
//! ## Limits
//!
//! - The new write descriptors (`file:delete`, `file:rename`, `file:move`,
//!   `file:mkdir`, `file:copy`, `file:cloneFile`) target native handlers that
//!   require an `ApplicationRunTime`, which cannot be constructed in this
//!   in-process suite. Their oracle is therefore the documented native contract
//!   encoded in each case (success value, resulting filesystem state, and
//!   exact/prefix error strings), not a live native invocation.

/// Invokes the detached fast path for `Wire`.
pub(super) async fn Try(
	Wire: &str,

	Arguments: &[Value],
) -> Option<Result<Value, String>> {
	crate::IPC::CommandRuntime::Dispatch::Try::Fn::<
		crate::IPC::CommandRuntime::Slice::File,
	>(Wire, Arguments)
	.await
}

/// Builds the check for `Wire`/`Name` from accumulated problems.
pub(super) fn Verdict(Wire: &str, Name: &str, Problems: Vec<String>) -> Check {
	let Check_Name = format!("{Wire}/{Name}");

	if Problems.is_empty() {
		Check::Passed(Check_Name, Wire, "FileSystem")
	} else {
		Check::Failed(Check_Name, Wire, "FileSystem", Problems.join("; "))
	}
}

/// Requires `Some(Ok(null))`.
pub(super) fn Expect_Null(
	Outcome: &Option<Result<Value, String>>,

	Label: &str,

	Problems: &mut Vec<String>,
) {
	if !matches!(Outcome, Some(Ok(Value::Null))) {
		Problems
			.push(format!("{Label}: expected Some(Ok(null)), got {Outcome:?}"));
	}
}

/// Requires `Some(Err(message))` exactly equal to `Expected`.
pub(super) fn Expect_Error(
	Outcome: &Option<Result<Value, String>>,

	Label: &str,

	Expected: &str,

	Problems: &mut Vec<String>,
) {
	match Outcome {
		Some(Err(Message)) if Message == Expected => {},

		_ => {
			Problems.push(format!(
				"{Label}: expected Some(Err({Expected:?})), got {Outcome:?}"
			));
		},
	}
}

/// Requires `Some(Err(message))` starting with `Prefix`.
pub(super) fn Expect_Error_Prefix(
	Outcome: &Option<Result<Value, String>>,

	Label: &str,

	Prefix: &str,

	Problems: &mut Vec<String>,
) {
	match Outcome {
		Some(Err(Message)) if Message.starts_with(Prefix) => {},

		_ => {
			Problems.push(format!(
				"{Label}: expected Some(Err starting with {Prefix:?})), got {Outcome:?}"
			));
		},
	}
}

/// Requires `Some(Err(message))` containing every fragment in `Fragments`.
pub(super) fn Expect_Error_Contains(
	Outcome: &Option<Result<Value, String>>,

	Label: &str,

	Fragments: &[&str],

	Problems: &mut Vec<String>,
) {
	match Outcome {
		Some(Err(Message))
			if Fragments.iter().all(|Fragment| Message.contains(*Fragment)) => {},

		_ => {
			Problems.push(format!(
				"{Label}: expected Some(Err containing {Fragments:?})), got {Outcome:?}"
			));
		},
	}
}

use Reactor::Conformance::Check::Check;
use serde_json::Value;
