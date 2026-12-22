//! # LibraryMountain::Shim::SwallowMap: pattern-matching decision engine
//!
//! ## Contract
//!
//! - `decide(&str) -> (SwallowAction, RedirectTarget)`: checks `Rules` in
//!   order; the first prefix match wins.
//! - `ShouldSwallow(&str) -> bool`: true for `Swallow` and `Discard`.
//! - `ShouldPassthrough(&str) -> bool`: true only for `Passthrough`.
//! - `GetRedirectTarget(&str) -> RedirectTarget`: returns the rule's target
//!   only for `Swallow` and `Mixed`; otherwise `None`.
//! - `MUST` default an unmatched method to `(Passthrough, None)`.
//! - Refuses to report a redirect for a passthrough or discard method
//!   (mechanism: `match` in `GetRedirectTarget`).
//!
//! ## Limits
//!
//! - Does not evaluate rules beyond prefix matching and does not expose the
//!   rule table; `Rules` is private.

/// What to do with an intercepted method.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SwallowAction {

	/// Let the shim handle the method and return its own response.
	Swallow,

	/// Let the method continue to VS Code.
	Passthrough,

	/// Handle part of the method and pass part through.
	Mixed,

	/// Drop the method without a response.
	Discard,
}

/// Where to route a swallowed method.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RedirectTarget {

	/// Route to the Wind frontend.
	Wind,

	/// Route to the Cocoon sidecar.
	Cocoon,

	/// Route to Mountain's native handlers.
	Mountain,

	/// Route to the output channel sink.
	Output,

	/// Route to the Sky workbench.
	Sky,

	/// No redirect target.
	None,
}

/// One prefix rule: the pattern to match, the action to take and the redirect
/// target.
struct Rule {

	/// Method-name prefix this rule matches.
	pattern:&'static str,

	/// Action to take when `pattern` matches.
	action:SwallowAction,

	/// Redirect target to report with `action`.
	Target:RedirectTarget,
}

/// Built-in rule table. Rules are checked in order; first match wins.
/// No match defaults to `Passthrough → None`.
static Rules:&[Rule] = &[
	// ── 🔵 Status Bar ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"statusbar:",

		Target:RedirectTarget::Wind,
	},

	Rule {

		action:SwallowAction::Swallow,

		pattern:"$setStatusBarMessage",

		Target:RedirectTarget::Wind,
	},

	// ── 🔵 SCM ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"scm:",

		Target:RedirectTarget::Cocoon,
	},

	Rule {

		action:SwallowAction::Swallow,

		pattern:"$scm:",

		Target:RedirectTarget::Cocoon,
	},

	// ── 🔵 Search ──
	// `search:*` is deliberately NOT swallowed: the NativeBus ack returns
	// empty results, so the method must reach `SearchRouter` ->
	// `FindInFiles`/`FindFiles` (which serve the renderer's search provider).
	// ── 🔵 Terminal ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"terminal:",

		Target:RedirectTarget::Mountain,
	},

	// ── 🔵 Output ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"output:",

		Target:RedirectTarget::Output,
	},

	// ── 🔵 File System ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"file:read",

		Target:RedirectTarget::Mountain,
	},

	Rule {

		action:SwallowAction::Swallow,

		pattern:"file:write",

		Target:RedirectTarget::Mountain,
	},

	Rule {

		action:SwallowAction::Swallow,

		pattern:"file:stat",

		Target:RedirectTarget::Mountain,
	},

	Rule {

		action:SwallowAction::Swallow,

		pattern:"file:delete",

		Target:RedirectTarget::Mountain,
	},

	Rule {

		action:SwallowAction::Swallow,

		pattern:"file:mkdir",

		Target:RedirectTarget::Mountain,
	},

	Rule {

		action:SwallowAction::Swallow,

		pattern:"file:readdir",

		Target:RedirectTarget::Mountain,
	},

	// ── 🔵 Notifications ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"notification:",

		Target:RedirectTarget::Wind,
	},

	// ── 🔵 Dialogs ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"dialog:",

		Target:RedirectTarget::Mountain,
	},

	// ── 🔵 Quick Input ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"quickInput:",

		Target:RedirectTarget::Wind,
	},

	// ── 🔵 Keybindings ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"keybinding:",

		Target:RedirectTarget::Wind,
	},

	// ── 🔵 Themes ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"theme:",

		Target:RedirectTarget::Wind,
	},

	// ── 🔵 Configuration ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"configuration:",

		Target:RedirectTarget::Wind,
	},

	// ── 🔵 Telemetry — DISCARD ──
	Rule {

		action:SwallowAction::Discard,

		pattern:"telemetry:",

		Target:RedirectTarget::None,
	},

	// ── 🔵 Extension Gallery ──
	Rule {

		action:SwallowAction::Swallow,

		pattern:"extensionsGallery:",

		Target:RedirectTarget::Wind,
	},
];

/// Decide what to do with a given method name.
pub fn decide(method:&str) -> (SwallowAction, RedirectTarget) {

	for rule in Rules {
		if method.starts_with(rule.pattern) {
			return (rule.action, rule.Target);
		}
	}

	(SwallowAction::Passthrough, RedirectTarget::None)
}

/// Quick check: should this method be swallowed (or discarded)?
pub fn ShouldSwallow(method:&str) -> bool {

	let (action, _) = decide(method);

	matches!(action, SwallowAction::Swallow | SwallowAction::Discard)
}

/// Quick check: should this method pass through to VS Code?
pub fn ShouldPassthrough(method:&str) -> bool {

	matches!(decide(method).0, SwallowAction::Passthrough)
}

/// Get the redirect target for a method.
pub fn GetRedirectTarget(method:&str) -> RedirectTarget {

	let (action, Target) = decide(method);

	if matches!(action, SwallowAction::Swallow | SwallowAction::Mixed) {
		Target
	} else {
		RedirectTarget::None
	}
}
