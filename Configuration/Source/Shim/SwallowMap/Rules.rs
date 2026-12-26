//! # LibraryMountain::Shim::SwallowMap::Rules: built-in rule table
//!
//! ## Contract
//!
//! - `Const`: built-in rule table, checked in order; first match wins. No match
//!   defaults to `Passthrough → None`.
//!
//! ## Limits
//!
//! - Private to `SwallowMap`; the table is not exposed to consumers.

/// Built-in rule table. Rules are checked in order; first match wins.
/// No match defaults to `Passthrough → None`.
pub(super) static Const:&[Rule::Struct] = &[
	// ── 🔵 Status Bar ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"statusbar:",

		Target:RedirectTarget::Enum::Wind,
	},

	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"$setStatusBarMessage",

		Target:RedirectTarget::Enum::Wind,
	},

	// ── 🔵 SCM ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"scm:",

		Target:RedirectTarget::Enum::Cocoon,
	},

	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"$scm:",

		Target:RedirectTarget::Enum::Cocoon,
	},

	// ── 🔵 Search ──
	// `search:*` is deliberately NOT swallowed: the NativeBus ack returns
	// empty results, so the method must reach `SearchRouter` ->
	// `FindInFiles`/`FindFiles` (which serve the renderer's search provider).
	// ── 🔵 Terminal ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"terminal:",

		Target:RedirectTarget::Enum::Mountain,
	},

	// ── 🔵 Output ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"output:",

		Target:RedirectTarget::Enum::Output,
	},

	// ── 🔵 File System ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"file:read",

		Target:RedirectTarget::Enum::Mountain,
	},

	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"file:write",

		Target:RedirectTarget::Enum::Mountain,
	},

	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"file:stat",

		Target:RedirectTarget::Enum::Mountain,
	},

	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"file:delete",

		Target:RedirectTarget::Enum::Mountain,
	},

	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"file:mkdir",

		Target:RedirectTarget::Enum::Mountain,
	},

	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"file:readdir",

		Target:RedirectTarget::Enum::Mountain,
	},

	// ── 🔵 Notifications ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"notification:",

		Target:RedirectTarget::Enum::Wind,
	},

	// ── 🔵 Dialogs ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"dialog:",

		Target:RedirectTarget::Enum::Mountain,
	},

	// ── 🔵 Quick Input ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"quickInput:",

		Target:RedirectTarget::Enum::Wind,
	},

	// ── 🔵 Keybindings ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"keybinding:",

		Target:RedirectTarget::Enum::Wind,
	},

	// ── 🔵 Themes ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"theme:",

		Target:RedirectTarget::Enum::Wind,
	},

	// ── 🔵 Configuration ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"configuration:",

		Target:RedirectTarget::Enum::Wind,
	},

	// ── 🔵 Telemetry — DISCARD ──
	// A matched `telemetry:*` command reaches `RedirectTarget::None` in the
	// Wind IPC dispatcher and answers `Discard::Ack("ShimSwallowed")`; with
	// `ReactorObservation` enabled that intentional discard is counted and
	// retained (command + rule reason only, bounded) through
	// `IPC::ReactorObservation::Record::Discard`.
	Rule::Struct {

		action:SwallowAction::Enum::Discard,

		pattern:"telemetry:",

		Target:RedirectTarget::Enum::None,
	},

	// ── 🔵 Extension Gallery ──
	Rule::Struct {

		action:SwallowAction::Enum::Swallow,

		pattern:"extensionsGallery:",

		Target:RedirectTarget::Enum::Wind,
	},
];

use super::{RedirectTarget, Rule, SwallowAction};
