//! # LibraryMountain::IPC::ReactorCoverage::Rules::Delegate: ext-host delegation rules
//!
//! ## Contract
//!
//! - `Fn()` MUST derive namespace `Delegate` rules from
//!   `Common::IPC::Channel::Route::Swallow` rows with kind `Native` and owner
//!   `Cocoon` (for example `scm:` and `$scm:`) and from
//!   `Common::IPC::Channel::Route::Tier` rows whose capability is in
//!   `Shape::ExtHost::Tier_Capabilities()` (for example `language`,
//!   `languages`, `debug`, `tasks`, `auth`, `git`, `extensionHostStarter` and
//!   `extensionhostdebugservice`).
//! - Duplicate namespaces MUST appear once, in first-seen order.
//! - `Fn()` MUST then add a predicate rule for `Shape::Claim::IsExtHostOwned`
//!   (EffectClaims domains in `Shape::Claim::Ext_Host_Domains()`) and a
//!   predicate rule for `Protocol::ExtHostMethod::Fn` (generated RPC
//!   ExtHost-side method rows).
//! - Namespace and claim rules MUST use `Confidence::Probable` because they are
//!   derived ownership evidence rather than per-method dispatch arms.
//!
//! ## Limits
//!
//! - A delegated request that the ext-host rejects returns a structured error
//!   and is recorded as a gap; delegation never silently drops a request.
//! - Native Tier capabilities (`FileSystem`, `Search`, `Storage`, `Terminal`,
//!   `Model`, `TreeView`, `NativeHost`, `OutputChannel`, `Encryption`) are not
//!   delegated by this table.

use Reactor::Coverage::Confidence::Confidence;
use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::Rule::Rule;

use crate::IPC::ReactorCoverage::{Protocol, Shape};

/// Build the ext-host delegation rules.
pub fn Fn() -> Vec<Rule> {
	let mut rules = Vec::new();

	let mut namespaces: Vec<&'static str> = Vec::new();

	let push_namespace =
		|namespace: &'static str, namespaces: &mut Vec<&'static str>| {
			if !namespaces.contains(&namespace) {
				namespaces.push(namespace);
			}
		};

	for &(channel, kind, owner) in Common::IPC::Channel::Route::Swallow {
		if kind != "Native" || owner != "Cocoon" {
			continue;
		}

		let trimmed = channel.trim_end_matches('*').trim_end_matches(':');

		if trimmed.is_empty() {
			continue;
		}

		let namespace = match trimmed.split(':').next() {
			Some(namespace) => namespace,

			None => trimmed,
		};

		push_namespace(namespace, &mut namespaces);
	}

	for &(prefix, capability) in Common::IPC::Channel::Route::Tier {
		if Shape::ExtHost::Tier_Capabilities().contains(&capability) {
			push_namespace(prefix, &mut namespaces);
		}
	}

	for namespace in namespaces {
		rules.push(
			Rule::namespace(
				namespace,

				Decision::Delegate,

				"Common Route tables: ext-host-owned namespace (Swallow owner Cocoon or Tier capability in Shape::ExtHost::Tier_Capabilities())",
			)
			.with_confidence(Confidence::Probable),
		);
	}

	rules.push(
		Rule::predicate(
			|method, _flags| Shape::Claim::IsExtHostOwned(method),
			Decision::Delegate,
			"EffectClaims: method claimed by an ext-host-owned domain",
		)
		.with_confidence(Confidence::Probable),
	);

	rules.push(
		Rule::predicate(
			|method, _flags| Protocol::ExtHostMethod::Fn(method),
			Decision::Delegate,
			"Generated RPC: ExtHost-side method row",
		)
		.with_confidence(Confidence::Probable),
	);

	rules
}