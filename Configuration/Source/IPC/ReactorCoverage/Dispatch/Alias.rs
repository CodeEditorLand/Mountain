//! # LibraryMountain::IPC::ReactorCoverage::Dispatch::Alias: alias fallback behavior
//!
//! ## Contract
//!
//! - `Fn(command, target, arguments, flags)` MUST normalize `command` to
//!   `<target>:<method>` using the trailing method segment from
//!   `IPC::Notification::Split(command)`.
//! - When `Shape::ExtHost::Namespace(target)` is true, it MUST delegate the
//!   normalized wire through `Dispatch::Delegate::Fn` with the original
//!   arguments and flags.
//! - Otherwise it MUST record `(command, Decision::Alias(target),
//!   "AliasTargetNotReentered")` in `Gap::Ring::Fn()` and return a structured
//!   error naming the original method, the normalized wire and the target
//!   prefix; it MUST NOT return `null` or silently drop the request.
//!
//! ## Limits
//!
//! - The normalized wire is not re-dispatched through the full dispatcher, so
//!   native alias targets are reported rather than executed.
//! - Delegated normalized wires inherit the original flags (notification versus
//!   request).

/// Handle an `Alias(target)` classification.
pub async fn Fn(
	command: &str,

	target: &'static str,

	Arguments: &[Value],

	flags: Flags,
) -> Result<Value, String> {
	let (_namespace, method) = crate::IPC::Notification::Split(command);

	let normalized = format!("{}:{}", target, method);

	if Shape::ExtHost::Namespace(target) {
		return super::Delegate::Fn(&normalized, Arguments, flags).await;
	}

	let gaps = Gap::Ring::Fn();

	gaps.record(command, Decision::Alias(target), "AliasTargetNotReentered");

	Err(format!(
		"IPC coverage alias: method '{}' maps to '{}' through Common Route::Alias \
		 (target prefix '{}'), but the alias target is not re-entered inside the \
		 fallback and no native handler matched (route=Alias, gap_total={})",
		command,
		normalized,
		target,
		gaps.total()
	))
}

use serde_json::Value;
use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::Flags::Flags;

use crate::IPC::ReactorCoverage::{Gap, Shape};
