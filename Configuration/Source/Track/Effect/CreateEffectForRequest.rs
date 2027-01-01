//! # LibraryMountain::Track::Effect::CreateEffectForRequest: domain effect router
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&AppHandle<R>, &str, Value) -> Result<MappedEffect,
//!   String>`: delegates to the 26 domain modules in priority order.
//! - `Shim` MUST be tried first as the only declining domain; the remaining
//!   order is `FileSystem`, `Configuration`, `TreeView`, `Commands`,
//!   `Terminal`, `Diagnostics`, `Documents`, `FileWatcher`, `Keybinding`,
//!   `LanguageFeatures`, `Languages`, `Search`, `Storage`, `StatusBar`,
//!   `UserInterface`, `WindowUI`, `Webview`, `Debug`, `Workspace`, `Secrets`,
//!   `Clipboard`, `NativeHost`, `Authentication`, `MainThread`.
//! - `MUST` treat `Try!` `None` as "matched method but did not return a
//!   handler" and `TryDeclining!` `None` as "not mine", continuing the chain.
//! - Refuses a claimed method with no handler with `Err` naming the method and
//!   domain, and an unknown method with `Err("Unknown method: ...")`
//!   (mechanism: `match` fallthrough).
//! - Domain modules are grouped by the `Domains` category routers, which point
//!   with `#[path]` at each thin router `<Root>/<Name>.rs`; `Lower::Track`
//!   reads `<Root>/<Name>/Matches.rs` and `<Root>/<Name>/CreateEffect.rs` and
//!   requires `Matches::Fn` and `CreateEffect::Fn` there, and the dispatcher
//!   macros call `$Module::Matches::Fn` and `$Module::CreateEffect::Fn::<R>` on
//!   the module name.
//!
//! ## Limits
//!
//! - Does not construct effects itself; the domain modules own each effect.
//! - `Fn` stays in this file so `Lower::Track` can read the `Try!` sequence;
//!   `Finish` is the only helper leaf beside it.

/// Shared utilities (param parsing, proxy helpers).
pub mod Utilities;

/// MainThread shape fallback effect constructors; owns its `MainThread/` child
/// modules.
pub mod MainThread;

/// Category routers for the effect domains; each child points at its thin
/// `<Root>/<Name>.rs` router.
pub mod Domains;

mod Finish;

/// Maps a string-based method name (command or RPC) to its corresponding
/// effect constructor, returning a boxed closure ([`MappedEffect`]) that can
/// be executed by the ApplicationRunTime.
///
/// Delegates to domain modules in priority order. The first module that
/// returns `Some(result)` wins.
///
/// Two conventions, one per macro:
///
/// - `Try!(Domain)` - the domain claimed the method, so it must answer. `None`
///   is the matched-without-handler error.
/// - `TryDeclining!(Domain)` - the domain may hand the method on. `None` means
///   "not mine" and the chain continues.
///
/// They are not interchangeable: an unimplemented claimed operation and an
/// intentionally declining interceptor must not share a state. The shim is the
/// only declining domain, and it declares `DECLINING` so the convention is
/// visible where it is used.
///
/// # Errors
///
/// Returns `Err` when a claimed method's domain returns `None` (with the
/// method and domain named) or when no domain claims the method.
pub fn Fn<R:Runtime>(
	_ApplicationHandle:&AppHandle<R>,

	MethodName:&str,

	Parameters:Value,
) -> Result<MappedEffect, String> {

	#[cfg(feature = "Telemetry")]
	let EffectStart = crate::Diagnostics::NowNano::Fn();

	#[cfg(not(feature = "Telemetry"))]
	let EffectStart = 0u64;

	macro_rules! Try {
		($Module:ident) => {
			if $Module::Matches::Fn(MethodName) {
				// `Parameters` is moved, not cloned: every path after a
				// successful predicate returns, so the owned value has no
				// subsequent consumer. On the fall-through path the move
				// never happened, which is why the later `Try!` arms still
				// compile.
				match $Module::CreateEffect::Fn::<R>(MethodName, Parameters) {
					Some(Result) => {
						return Finish::Fn(MethodName, EffectStart, Result);
					},

					None => {},
				}

				return Finish::Fn(
					MethodName,

					EffectStart,

					Err(format!(
						"{}: {} matched method but did not return a handler",

						MethodName,

						stringify!($Module)
					)),
				);
			}
		};
	}

	// A declining domain's `None` means "not mine", so the chain continues.
	// Only a module that declares `DECLINING` may be reached this way, and
	// `Lower::Track` refuses a tree where the declaration and the macro
	// disagree. The parameters are cloned on this path because the owned value
	// has to survive into the next domain; the clone happens only when a
	// declining domain has already claimed the method, and the only such domain
	// is the shim, whose gate is off by default.
	macro_rules! TryDeclining {
		($Module:ident) => {
			if $Module::Matches::Fn(MethodName) {
				match $Module::CreateEffect::Fn::<R>(
					MethodName,

					Parameters.clone(),
				) {
					Some(Result) => {
						return Finish::Fn(MethodName, EffectStart, Result);
					},

					None => {},
				}
			}
		};
	}

	// Refuse a method no domain claims before walking the chain. The claim
	// table is derived from the domains' own `Matches` predicates, so this
	// pre-check cannot reject a method a domain would accept.
	if !crate::EffectClaims::Claimed(MethodName) {
		dev_log!(
			"ipc",

			"warn: [EffectCreation] Unknown method: {}",

			MethodName
		);

		return Finish::Fn(
			MethodName,

			EffectStart,

			Err(format!("Unknown method: {}", MethodName)),
		);
	}

	// Refuse a generated MainThread ownership row whose MountainForward is
	// false before any domain dispatches. The lookup is keyed by the wire
	// method; a name an earlier domain claims keeps that domain's owner.
	if crate::EffectClaims::Domain(MethodName) == Some("MainThread") {
		if let Some(Row) = crate::MainThreadOwnership::Row(MethodName) {
			if !crate::MainThreadOwnership::Mountain_Forward(Row) {
				return Finish::Fn(
					MethodName,

					EffectStart,

					Err(format!(
						"Method '{}' is owned by the stock renderer (generated MainThread ownership: RawRelay={}, MountainForward=false); Mountain forwarding is refused",

						MethodName,

						crate::MainThreadOwnership::Raw_Relay(Row)
					)),
				);
			}
		}
	}

	TryDeclining!(Shim);

	Try!(FileSystem);

	Try!(Configuration);

	Try!(TreeView);

	Try!(Commands);

	Try!(Terminal);

	Try!(Diagnostics);

	Try!(Documents);

	Try!(FileWatcher);

	Try!(Keybinding);

	Try!(LanguageFeatures);

	Try!(Languages);

	Try!(Search);

	Try!(Storage);

	Try!(StatusBar);

	Try!(UserInterface);

	Try!(WindowUI);

	Try!(Webview);

	Try!(Debug);

	Try!(Workspace);

	Try!(Secrets);

	Try!(Clipboard);

	Try!(NativeHost);

	Try!(Grove);

	Try!(Authentication);

	Try!(MainThread);

	dev_log!("ipc", "warn: [EffectCreation] Unknown method: {}", MethodName);

	Finish::Fn(
		MethodName,

		EffectStart,

		Err(format!("Unknown method: {}", MethodName)),
	)
}

pub use Domains::{

	Editor::*,

	Files::*,

	Host::*,

	Interface::*,

	Runtime::*,

	Workspace::*,
};

use serde_json::Value;

use tauri::{AppHandle, Runtime};

use crate::Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect;
