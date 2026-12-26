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
//! - `Live::Uris() -> Vec<String>`: sorted unique open-document URIs (Monaco
//!   models first, then editor-group resources); `Live::Model(<uri>)` looks up
//!   one model summary.
//!
//! ## Why: `ApplicationState.Feature.Documents` is only filled by `model:open`
//! and `sky:model:contentChanged`, and `Workspace.ActiveDocumentURI` only by
//! `sky:editor:activeChanged` / `model:open`. The live workbench opens editors
//! in the renderer without calling `model:open`, so those Rust fields stay
//! empty while editors are open; the renderer is the source of truth.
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

/// Default bounded wait for the renderer document snapshot, in milliseconds.
pub const DefaultTimeout:u64 = 2000;

/// The WebView expression that reads open documents and the active editor.
pub fn Script() -> &'static str {

	r#"(async () => {
  var out = { available: false, via: null, models: [], editors: [], active: null, groups: null, reason: null };
  try {
    var S = globalThis.__CEL_SERVICES__ || {};
    var Models = S.Models;
    if (Models && typeof Models.getModels === "function") {
      try {
        var list = Models.getModels();
        for (var i = 0; i < list.length; i++) {
          var m = list[i];
          var uri = null;
          try { uri = m && m.uri && m.uri.toString ? m.uri.toString() : null; } catch (e) {}
          if (!uri) continue;
          var entry = { uri: uri };
          try { entry.language = typeof m.getLanguageId === "function" ? m.getLanguageId() : null; } catch (e) {}
          try { entry.line_count = typeof m.getLineCount === "function" ? m.getLineCount() : null; } catch (e) {}
          try { entry.version = typeof m.getVersionId === "function" ? m.getVersionId() : null; } catch (e) {}
          try { if (typeof m.isDirty === "function") { entry.dirty = !!m.isDirty(); } } catch (e) {}
          out.models.push(entry);
        }
        if (out.models.length) { out.available = true; out.via = "models"; }
      } catch (e) { out.reason = "Models.getModels failed: " + e; }
    }
    try {
      var G = S.EditorGroups;
      if (G) {
        var groups = G.groups || (Array.isArray(G) ? G : []);
        out.groups = groups.length;
        for (var g = 0; g < groups.length; g++) {
          var group = groups[g];
          var eds = group && group.editors ? group.editors : [];
          for (var e = 0; e < eds.length; e++) {
            var ed = eds[e];
            var r = null;
            try { r = ed && ed.resource ? ed.resource.toString() : (ed && typeof ed.getResource === "function" ? String(ed.getResource()) : null); } catch (err) {}
            if (r) { out.editors.push(r); }
          }
        }
        try {
          var active = G.activeGroup && G.activeGroup.activeEditor;
          out.active = active && active.resource ? active.resource.toString() : null;
        } catch (e2) {}
      }
    } catch (e) {}
    if (!out.active) {
      try {
        var C = S.CodeEditorService;
        var editor = C && typeof C.getActiveCodeEditor === "function" ? C.getActiveCodeEditor() : null;
        var model = editor && typeof editor.getModel === "function" ? editor.getModel() : null;
        if (model && model.uri) { out.active = model.uri.toString(); }
      } catch (e) {}
    }
    if (!out.active) {
      try {
        var C2 = S.CodeEditorService;
        var eds2 = C2 && typeof C2.listCodeEditors === "function" ? C2.listCodeEditors() : [];
        if (eds2 && eds2.length) {
          var model2 = eds2[0].getModel && eds2[0].getModel();
          if (model2 && model2.uri) { out.active = model2.uri.toString(); }
        }
      } catch (e) {}
    }
    if (!out.available && out.editors.length) { out.available = true; out.via = "editor-groups"; }
    if (!out.available && out.active) { out.available = true; out.via = "code-editor-service"; }
    if (!out.available && !out.reason) { out.reason = "no renderer document service exposed (Models.getModels / EditorGroups / CodeEditorService are absent or empty)"; }
  } catch (e) { out.reason = String(e); }
  return out;
})()"#
}

/// Live renderer document facts, or why they could not be read.
pub struct Live {

	/// True when the renderer exposed at least one document source.
	pub Available:bool,

	/// Which renderer service answered: `models`, `editor-groups` or
	/// `code-editor-service`.
	pub Via:Option<String>,

	/// Monaco model summaries: `{uri, language, line_count, version, dirty?}`.
	pub Models:Vec<Value>,

	/// Editor-group resource URIs.
	pub Editors:Vec<String>,

	/// Active editor resource URI, when known.
	pub Active:Option<String>,

	/// Number of editor groups reported by `EditorGroups`, when available.
	pub Groups:Option<u64>,

	/// Why live documents are unavailable (`available:false` or an eval
	/// failure rendered as `<kind>: <message>`).
	pub Reason:Option<String>,
}

impl Live {

	/// Sorted, de-duplicated open-document URIs: Monaco models first, then
	/// editor-group resources.
	pub fn Uris(&self) -> Vec<String> {
		let mut Uris:Vec<String> = self
			.Models
			.iter()
			.filter_map(|Each| {
				Each.get("uri").and_then(Value::as_str).map(str::to_string)
			})
			.collect();

		if Uris.is_empty() {
			Uris = self.Editors.clone();
		}

		Uris.sort();

		Uris.dedup();

		Uris
	}

	/// Returns the model summary for `Uri`, if the renderer reported one.
	pub fn Model(&self, Uri:&str) -> Option<&Value> {
		self.Models
			.iter()
			.find(|Each| Each.get("uri").and_then(Value::as_str) == Some(Uri))
	}
}

/// Reads the live renderer's open documents and active editor via eval.
pub fn Read() -> Live {

	match super::super::Eval::Run(Script(), DefaultTimeout) {
		Ok((_, Payload, _)) => {
			Live {
				Available:Payload
					.get("available")
					.and_then(Value::as_bool)
					.unwrap_or(false),

				Via:Payload
					.get("via")
					.and_then(Value::as_str)
					.map(str::to_string),

				Models:Payload
					.get("models")
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default(),

				Editors:Payload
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

				Active:Payload
					.get("active")
					.and_then(Value::as_str)
					.filter(|Each| !Each.is_empty())
					.map(str::to_string),

				Groups:Payload.get("groups").and_then(Value::as_u64),

				Reason:Payload
					.get("reason")
					.and_then(Value::as_str)
					.map(str::to_string),
			}
		},

		Err(Problem) => {
			Live {
				Available:false,

				Via:None,

				Models:Vec::new(),

				Editors:Vec::new(),

				Active:None,

				Groups:None,

				Reason:Some(format!("{}: {}", Problem.kind, Problem.message)),
			}
		},
	}
}

use serde_json::Value;
