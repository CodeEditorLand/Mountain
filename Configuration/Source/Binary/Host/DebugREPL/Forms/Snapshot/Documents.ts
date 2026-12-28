// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/Snapshot/Documents.ts: live renderer the open documents and active editor from the renderer.
 *
 * @module Binary/Host/DebugREPL/Forms/Snapshot/Documents
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into `OUT_DIR/Binary/Host/DebugREPL/Forms/Snapshot/Documents.js`;
 *   `Documents.rs` includes that output through `Script!` and evaluates it with `Forms::Eval::Run`.
 * - Returns the renderer facts described by the Rust contract of the form; every section
 *   is collected inside its own try/catch so a missing service yields real empty/null data.
 *
 * ## Limits
 *
 * - Point-in-time snapshot of the main window's services; no Rust-side handle or I/O.
 */
(async () => {
	var out = {
		active: null,
		available: false,
		editors: [],
		groups: null,
		models: [],
		reason: null,
		via: null,
	};

	try {
		var S = globalThis.__CEL_SERVICES__ || {};

		var Models = S.Models;

		if (Models && typeof Models.getModels === "function") {
			try {
				var list = Models.getModels();

				for (var i = 0; i < list.length; i++) {
					var m = list[i];

					var uri = null;

					try {
						uri =
							m && m.uri && m.uri.toString
								? m.uri.toString()

								: null;
					} catch (e) {}

					if (!uri) continue;

					var entry = { uri: uri };

					try {
						entry.language =
							typeof m.getLanguageId === "function"
								? m.getLanguageId()

								: null;
					} catch (e) {}

					try {
						entry.line_count =
							typeof m.getLineCount === "function"
								? m.getLineCount()

								: null;
					} catch (e) {}

					try {
						entry.version =
							typeof m.getVersionId === "function"
								? m.getVersionId()

								: null;
					} catch (e) {}

					try {
						if (typeof m.isDirty === "function") {
							entry.dirty = !!m.isDirty();
						}
					} catch (e) {}

					out.models.push(entry);
				}

				if (out.models.length) {
					out.available = true;

					out.via = "models";
				}
			} catch (e) {
				out.reason = "Models.getModels failed: " + e;
			}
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

						try {
							r =
								ed && ed.resource
									? ed.resource.toString()

									: ed && typeof ed.getResource === "function"
										? String(ed.getResource())

										: null;
						} catch (err) {}

						if (r) {
							out.editors.push(r);
						}
					}
				}

				try {
					var active = G.activeGroup && G.activeGroup.activeEditor;

					out.active =
						active && active.resource
							? active.resource.toString()

							: null;
				} catch (e2) {}
			}
		} catch (e) {}

		if (!out.active) {
			try {
				var C = S.CodeEditorService;

				var editor =
					C && typeof C.getActiveCodeEditor === "function"
						? C.getActiveCodeEditor()

						: null;

				var model =
					editor && typeof editor.getModel === "function"
						? editor.getModel()

						: null;

				if (model && model.uri) {
					out.active = model.uri.toString();
				}
			} catch (e) {}
		}

		if (!out.active) {
			try {
				var C2 = S.CodeEditorService;

				var eds2 =
					C2 && typeof C2.listCodeEditors === "function"
						? C2.listCodeEditors()

						: [];

				if (eds2 && eds2.length) {
					var model2 = eds2[0].getModel && eds2[0].getModel();

					if (model2 && model2.uri) {
						out.active = model2.uri.toString();
					}
				}
			} catch (e) {}
		}

		if (!out.available && out.editors.length) {
			out.available = true;

			out.via = "editor-groups";
		}

		if (!out.available && out.active) {
			out.available = true;

			out.via = "code-editor-service";
		}

		if (!out.available && !out.reason) {
			out.reason =
				"no renderer document service exposed (Models.getModels / EditorGroups / CodeEditorService are absent or empty)";
		}
	} catch (e) {
		out.reason = String(e);
	}

	return out;
})();
