//! # Mountain::Shim::SwallowMap
//!
//! ## What this is
//!
//! Pattern-matching decision engine for the Shim: `SwallowAction`
//! (`Swallow`/`Passthrough`/`Mixed`/`Discard`), `RedirectTarget`
//! (`Wind`/`Cocoon`/`Mountain`/`Output`/`Sky`/`None`) and an ordered `Rules`
//! table (status bar, SCM, search, terminal, output, file ops, notifications,
//! dialogs, quick input, keybindings, themes, configuration, telemetry
//! discard, gallery) with `decide`, `ShouldSwallow`, `ShouldPassthrough` and
//! `GetRedirectTarget`.
//!
//! ## What it refuses
//!
//! - No rule match: `(Passthrough, None)`; `RedirectTarget` is `None` for
//!   passthrough/discard actions.

/// What to do with an intercepted method.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SwallowAction {
	Swallow,

	Passthrough,

	Mixed,

	Discard,
}

/// Where to route a swallowed method.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RedirectTarget {
	Wind,

	Cocoon,

	Mountain,

	Output,

	Sky,

	None,
}

struct Rule {
	pattern:&'static str,

	action:SwallowAction,

	target:RedirectTarget,
}

/// Built-in rule table. Rules are checked in order; first match wins.
/// No match defaults to `Passthrough → None`.
static Rules:&[Rule] = &[
	// ── 🔵 Status Bar ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"statusbar:",

		target:RedirectTarget::Wind,
	},
	Rule {
		action:SwallowAction::Swallow,

		pattern:"$setStatusBarMessage",

		target:RedirectTarget::Wind,
	},
	// ── 🔵 SCM ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"scm:",

		target:RedirectTarget::Cocoon,
	},
	Rule {
		action:SwallowAction::Swallow,

		pattern:"$scm:",

		target:RedirectTarget::Cocoon,
	},
	// ── 🔵 Search ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"search:",

		target:RedirectTarget::Mountain,
	},
	// ── 🔵 Terminal ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"terminal:",

		target:RedirectTarget::Mountain,
	},
	// ── 🔵 Output ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"output:",

		target:RedirectTarget::Output,
	},
	// ── 🔵 File System ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"file:read",

		target:RedirectTarget::Mountain,
	},
	Rule {
		action:SwallowAction::Swallow,

		pattern:"file:write",

		target:RedirectTarget::Mountain,
	},
	Rule {
		action:SwallowAction::Swallow,

		pattern:"file:stat",

		target:RedirectTarget::Mountain,
	},
	Rule {
		action:SwallowAction::Swallow,

		pattern:"file:delete",

		target:RedirectTarget::Mountain,
	},
	Rule {
		action:SwallowAction::Swallow,

		pattern:"file:mkdir",

		target:RedirectTarget::Mountain,
	},
	Rule {
		action:SwallowAction::Swallow,

		pattern:"file:readdir",

		target:RedirectTarget::Mountain,
	},
	// ── 🔵 Notifications ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"notification:",

		target:RedirectTarget::Wind,
	},
	// ── 🔵 Dialogs ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"dialog:",

		target:RedirectTarget::Mountain,
	},
	// ── 🔵 Quick Input ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"quickInput:",

		target:RedirectTarget::Wind,
	},
	// ── 🔵 Keybindings ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"keybinding:",

		target:RedirectTarget::Wind,
	},
	// ── 🔵 Themes ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"theme:",

		target:RedirectTarget::Wind,
	},
	// ── 🔵 Configuration ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"configuration:",

		target:RedirectTarget::Wind,
	},
	// ── 🔵 Telemetry — DISCARD ──
	Rule {
		action:SwallowAction::Discard,

		pattern:"telemetry:",

		target:RedirectTarget::None,
	},
	// ── 🔵 Extension Gallery ──
	Rule {
		action:SwallowAction::Swallow,

		pattern:"extensionsGallery:",

		target:RedirectTarget::Wind,
	},
];

/// Decide what to do with a given method name.
pub fn decide(method:&str) -> (SwallowAction, RedirectTarget) {
	for rule in Rules {
		if method.starts_with(rule.pattern) {
			return (rule.action, rule.target);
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
	let (action, target) = decide(method);

	if matches!(action, SwallowAction::Swallow | SwallowAction::Mixed) {
		target
	} else {
		RedirectTarget::None
	}
}
