//! # LibraryMountain::IPC::ReactorCoverage::Rules::Native: native, known-wire and protocol gap rules
//!
//! ## Contract
//!
//! - `Fn()` MUST add one exact `Native` rule per compiled
//!   `CommandDescriptor::All::File::Fn()` descriptor wire, requiring
//!   `"native:reactor-commands"` and declaring the chain `Delegate` ->
//!   `Unavailable` for a missing native implementation.
//! - `Fn()` MUST add predicate rules derived from the generated RPC tables:
//!   - `Protocol::MountainDispatch::Fn` -> `Native` requiring
//!     `"native:generated-rpc"` with the chain `Unavailable`;
//!   - `Protocol::MountainMethod::Fn` and not dispatch -> `Unavailable` with
//!     the reason `"Generated RPC: MainThread method row has no dispatch row"`;
//!   - `Protocol::Gap::Fn` -> `Unavailable` with the reason `"Generated RPC:
//!     gap shape has no dispatch rows"`.
//! - `Fn()` MUST add a predicate rule from
//!   `Common::IPC::Channel::Route::Predicate`: a method starting with
//!   `<prefix>:` for a listed prefix is `Native` requiring `"native:predicate"`
//!   with the chain `Unavailable` (the native predicate arm already ran before
//!   the fallback).
//! - `Fn()` MUST add a predicate rule for `Flags::KNOWN`: a known Common
//!   channel registry wire is `Native` requiring `"native:dispatch"` with the
//!   chain `Unavailable` (the native dispatch arms already ran before the
//!   fallback, so the plan never claims a native arm for an unmatched wire).
//!
//! ## Limits
//!
//! - `"native:dispatch"` and `"native:predicate"` are intentionally absent from
//!   `Plan::Available::Fn()`: an unmatched wire cannot claim a native arm that
//!   already ran. `"native:reactor-commands"` and `"native:generated-rpc"` are
//!   listed only when their generated tables are compiled.
//! - These rules only classify; `Dispatch::Fallback` returns `None` for
//!   `Native` so the existing dispatcher logic continues.

use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::Flags::Flags;
use Reactor::Coverage::Rule::Rule;

use crate::IPC::ReactorCoverage::Protocol;

/// Build the native, known-wire and protocol gap rules.
pub fn Fn() -> Vec<Rule> {
	let mut rules = Vec::new();

	#[cfg(feature = "ReactorCommands")]
	{
		for descriptor in crate::IPC::CommandDescriptor::All::File::Fn() {
			rules.push(
				Rule::exact(
					descriptor.wire,
					Decision::Native,
					"ReactorCommands descriptor-backed wire",
				)
				.requires("native:reactor-commands")
				.or(Decision::Delegate)
				.or(Decision::Unavailable),
			);
		}
	}

	rules.push(
		Rule::predicate(
			|method, _flags| Protocol::MountainDispatch::Fn(method),
			Decision::Native,
			"Generated RPC: MainThread dispatch row",
		)
		.requires("native:generated-rpc")
		.or(Decision::Unavailable),
	);

	rules.push(Rule::predicate(
		|method, _flags| {
			Protocol::MountainMethod::Fn(method)
				&& !Protocol::MountainDispatch::Fn(method)
		},
		Decision::Unavailable,
		"Generated RPC: MainThread method row has no dispatch row",
	));

	rules.push(Rule::predicate(
		|method, _flags| Protocol::Gap::Fn(method).is_some(),
		Decision::Unavailable,
		"Generated RPC: gap shape has no dispatch rows",
	));

	rules.push(
		Rule::predicate(
			|method, _flags| {
				Common::IPC::Channel::Route::Predicate.iter().any(|prefix| {
					method.starts_with(prefix)
						&& method.as_bytes().get(prefix.len()) == Some(&b':')
				})
			},
			Decision::Native,
			"Common Route::Predicate: starts_with prefix predicate arm",
		)
		.requires("native:predicate")
		.or(Decision::Unavailable),
	);

	rules.push(
		Rule::predicate(
			|_method, flags| flags.contains(Flags::KNOWN),
			Decision::Native,
			"Common IPC Channel registry: known wire",
		)
		.requires("native:dispatch")
		.or(Decision::Unavailable),
	);

	rules
}