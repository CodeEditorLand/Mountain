//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Documents: live renderer document facts
//!
//! ## Contract
//!
//! - `Script() -> &'static str`: JS expression evaluated in the live WebView
//!   that reads real open documents and the active editor from the workbench:
//!   `Models.getModels()` (`__CEL_SERVICES__.Models`) -> `models` (`{uri,
//!   language, line_count, version, dirty?}`), `EditorGroups.groups[].editors`
//!   -> `editors` (resource URIs), `EditorGroups.activeGroup.activeEditor`
//!   (fallback `CodeEditorService.getActiveCodeEditor()` / first
//!   `listCodeEditors()`) -> `active`, plus `groups`, `available`, `via`
//!   (`models` | `editor-groups` | `code-editor-service`) and `reason` when
//!   nothing is exposed. Pure: no handle, no I/O in Rust.
//! - `Read() -> Live`: runs `Script` through `Forms::Eval::Run` with a bounded
//!   wait (`DefaultTimeout` = 2000 ms) and maps the payload or the eval failure
//!   (`<kind>: <message>`) into `Live`.
//! - `Live::URIs() -> Vec<String>`: sorted unique open-document URIs (Monaco
//!   models first, then editor-group resources); `Live::Model(<uri>)` looks up
//!   one model summary.
//!
//! ## Limits
//!
//! - The result is a point-in-time snapshot of the main window's document
//!   services; a workbench that has not booted yet reports `available:false`
//!   with a reason (callers fall back to Rust state and surface that reason).
//! - `dirty` is only present when the model exposes `isDirty()`; `editors`
//!   carries resources only (untitled inputs without a URI are skipped).
//! - `Models.getModels()` also lists models kept alive for diff/peek editors;
//!   that is the renderer's own live list, not a tab count.
//!
//! Because: `ApplicationState.Feature.Documents` is only filled by `model:open`
//! and `sky:model:contentChanged`, and `Workspace.ActiveDocumentURI` only by
//! `sky:editor:activeChanged` / `model:open`. The live workbench opens editors
//! in the renderer without calling `model:open`, so those Rust fields stay
//! empty while editors are open; the renderer is the source of truth.

/// Default bounded wait for the renderer document snapshot, in milliseconds,
/// from the authored `DebugREPL.Snapshot.Documents` operation class.
pub const DefaultTimeout: u64 =
	Hosted::Backoff::Policy::Operation_Timeout_Milliseconds(
		"DebugREPL.Snapshot.Documents",
	);

/// The WebView expression that reads open documents and the active editor.
pub fn Script() -> &'static str {
	Script!("Binary/Host/DebugREPL/Forms/Snapshot/Documents")
}

/// Live renderer document facts, or why they could not be read.
pub struct Live {
	/// True when the renderer exposed at least one document source.
	pub Available: bool,

	/// Which renderer service answered: `models`, `editor-groups` or
	/// `code-editor-service`.
	pub Via: Option<String>,

	/// Monaco model summaries: `{uri, language, line_count, version, dirty?}`.
	pub Models: Vec<Value>,

	/// Editor-group resource URIs.
	pub Editors: Vec<String>,

	/// Active editor resource URI, when known.
	pub Active: Option<String>,

	/// Number of editor groups reported by `EditorGroups`, when available.
	pub Groups: Option<u64>,

	/// Why live documents are unavailable (`available:false` or an eval
	/// failure rendered as `<kind>: <message>`).
	pub Reason: Option<String>,
}

impl Live {
	/// Sorted, de-duplicated open-document URIs: Monaco models first, then
	/// editor-group resources.
	pub fn URIs(&self) -> Vec<String> {
		let mut URIs: Vec<String> = self
			.Models
			.iter()
			.filter_map(|Each| {
				Each.get("uri").and_then(Value::as_str).map(str::to_string)
			})
			.collect();

		if URIs.is_empty() {
			URIs = self.Editors.clone();
		}

		URIs.sort();

		URIs.dedup();

		URIs
	}

	/// Returns the model summary for `URI`, if the renderer reported one.
	pub fn Model(&self, URI: &str) -> Option<&Value> {
		self.Models
			.iter()
			.find(|Each| Each.get("uri").and_then(Value::as_str) == Some(URI))
	}
}

/// Reads the live renderer's open documents and active editor via eval.
pub fn Read() -> Live {
	match super::super::Eval::Run(Script(), DefaultTimeout) {
		Ok((_, Payload, _)) => {
			Live {
				Available: Payload
					.get("available")
					.and_then(Value::as_bool)
					.unwrap_or(false),

				Via: Payload
					.get("via")
					.and_then(Value::as_str)
					.map(str::to_string),

				Models: Payload
					.get("models")
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default(),

				Editors: Payload
					.get("editors")
					.and_then(Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.filter_map(|Each| {
								Each.as_str().map(str::to_string)
							})
							.collect()
					})
					.unwrap_or_default(),

				Active: Payload
					.get("active")
					.and_then(Value::as_str)
					.filter(|Each| !Each.is_empty())
					.map(str::to_string),

				Groups: Payload.get("groups").and_then(Value::as_u64),

				Reason: Payload
					.get("reason")
					.and_then(Value::as_str)
					.map(str::to_string),
			}
		},

		Err(Problem) => {
			Live {
				Available: false,

				Via: None,

				Models: Vec::new(),

				Editors: Vec::new(),

				Active: None,

				Groups: None,

				Reason: Some(format!("{}: {}", Problem.kind, Problem.message)),
			}
		},
	}
}

use serde_json::Value;
