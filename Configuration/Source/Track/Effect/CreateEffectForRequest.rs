//! # LibraryMountain::Track::Effect::CreateEffectForRequest: domain effect router
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&AppHandle<R>, &str, Value) -> Result<MappedEffect,
//!   String>`: delegates to the 29 domain modules in priority order.
//! - `Shim` MUST be tried first as the only declining domain; the remaining
//!   order is `FileSystem`, `Configuration`, `TreeView`, `Commands`,
//!   `Terminal`, `Diagnostics`, `Documents`, `FileWatcher`, `Keybinding`,
//!   `LanguageFeatures`, `Languages`, `Search`, `Storage`, `StatusBar`,
//!   `UserInterface`, `WindowUI`, `Webview`, `Debug`, `SCM`, `Workspace`,
//!   `Secrets`, `Clipboard`, `NativeHost`, `Git`, `Task`, `Authentication`,
//!   `MainThread`.
//! - `MUST` treat `Try!` `None` as "matched method but did not return a
//!   handler" and `TryDeclining!` `None` as "not mine", continuing the chain.
//! - Refuses a claimed method with no handler with `Err` naming the method and
//!   domain, and an unknown method with `Err("Unknown method: ...")`
//!   (mechanism: `match` fallthrough).
//!
//! ## Limits
//!
//! - Does not construct effects itself; the domain modules own each effect.

/// Shared utilities (param parsing, proxy helpers).
pub mod Utilities;

/// Shim interception layer - gets first crack at every gRPC method.
pub mod Shim;

/// Authentication effect constructors.
pub mod Authentication;

/// MainThread shape fallback effect constructors.
pub mod MainThread;

/// Clipboard effect constructors.
pub mod Clipboard;

/// Commands effect constructors.
pub mod Commands;

/// Configuration effect constructors.
pub mod Configuration;

/// Debug effect constructors.
pub mod Debug;

/// Diagnostics effect constructors.
pub mod Diagnostics;

/// Documents effect constructors.
pub mod Documents;

/// File system effect constructors.
pub mod FileSystem;

/// File watcher effect constructors.
pub mod FileWatcher;

/// Git effect constructors.
pub mod Git;

/// Keybinding effect constructors.
pub mod Keybinding;

/// Language features effect constructors.
pub mod LanguageFeatures;

/// Languages effect constructors.
pub mod Languages;

/// Native host effect constructors.
pub mod NativeHost;

/// Source control management effect constructors.
pub mod SCM;

/// Search effect constructors.
pub mod Search;

/// Secrets effect constructors.
pub mod Secrets;

/// Grove service registry effect constructors.
pub mod Grove;

/// Status bar effect constructors.
pub mod StatusBar;

/// Storage effect constructors.
pub mod Storage;

/// Task effect constructors.
pub mod Task;

/// Terminal effect constructors.
pub mod Terminal;

/// Tree view effect constructors.
pub mod TreeView;

/// User interface effect constructors.
pub mod UserInterface;

/// Webview effect constructors.
pub mod Webview;

/// Window UI effect constructors.
pub mod WindowUI;

/// Workspace effect constructors.
pub mod Workspace;

use serde_json::Value;

use tauri::{AppHandle, Runtime};

use crate::Track::Effect::MappedEffectType::MappedEffect;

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
	let EffectStart = crate::Diagnostics::NowNano();

	#[cfg(not(feature = "Telemetry"))]
	let EffectStart = 0u64;

	macro_rules! Try {
		($Module:ident) => {
			if $Module::Matches(MethodName) {
				// `Parameters` is moved, not cloned: every path after a
				// successful predicate returns, so the owned value has no
				// subsequent consumer. On the fall-through path the move
				// never happened, which is why the later `Try!` arms still
				// compile.
				match $Module::CreateEffect::<R>(MethodName, Parameters) {
					Some(Result) => {
						return Finish(MethodName, EffectStart, Result);
					},

					None => {},
				}

				return Finish(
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
			if $Module::Matches(MethodName) {
				match $Module::CreateEffect::<R>(MethodName, Parameters.clone())

				{
					Some(Result) => {
						return Finish(MethodName, EffectStart, Result);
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

		return Finish(
			MethodName,

			EffectStart,

			Err(format!("Unknown method: {}", MethodName)),
		);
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

	// Generated routing: `EffectClaims::Domain` names the domain whose
	// reflected claim accepts the method; SCM's `$scm:`/`vscode.diff` claims
	// overlap no other domain, so the generated lookup is exact.
	if crate::EffectClaims::Domain(MethodName) == Some("SCM") {
		Try!(SCM);
	}

	Try!(Workspace);

	Try!(Secrets);

	Try!(Clipboard);

	Try!(NativeHost);

	Try!(Grove);

	Try!(Git);

	Try!(Task);

	Try!(Authentication);

	Try!(MainThread);

	dev_log!("ipc", "warn: [EffectCreation] Unknown method: {}", MethodName);

	Finish(
		MethodName,

		EffectStart,

		Err(format!("Unknown method: {}", MethodName)),
	)
}

/// Record the `mountain:track:effect` span for one outcome and pass the
/// outcome through; the span compiles out when `Telemetry` is off.
#[inline]
fn Finish(
	MethodName:&str,

	Start:u64,

	Outcome:Result<MappedEffect, String>,
) -> Result<MappedEffect, String> {

	let _ = (MethodName, Start);

	crate::otel_span!(
		"mountain:track:effect",

		Start,

		&[
			("track.method", MethodName),

			("track.outcome", if Outcome.is_ok() { "ok" } else { "err" }),
		]
	);

	Outcome
}
