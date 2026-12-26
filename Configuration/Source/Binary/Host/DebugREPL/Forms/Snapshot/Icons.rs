//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Icons: `icons` live icon snapshot
//!
//! ## Contract
//!
//! - `Script() -> &'static str`: JS expression evaluated in the live WebView
//!   that returns real icon data: `font` (`document.fonts.check("16px
//!   codicon")`, `document.fonts.size`, codicon `FontFace` entries with
//!   `status`), `dom` (`.codicon` element count, distinct `codicon-*` classes
//!   with counts, computed `fontFamily` samples), and `assets` (codicon
//!   stylesheet `<link>` hrefs with rule counts, same-origin `codicon.css` /
//!   `codicon-modifiers.css` fetch status and byte length, and loaded
//!   `codicon*` resource-timing entries such as the `.ttf`). Pure: no handle,
//!   no I/O in Rust.
//! - `Fn() -> String`: runs `Script` through `Forms::Eval::Run` (bounded wait
//!   `DefaultTimeout` = 5000 ms) and answers `ok {"source":"webview","font":
//!   {...}|null,"dom":{...}|null,"assets":[...],"extension_icons":[{"
//!   identifier", "icon"},...]|null}`. `extension_icons` is the real Rust-side
//!   list of scanned extensions that declare an `icon` path (from
//!   `ApplicationState.Extension.ScannedExtensions`), or `null` when state is
//!   not readable.
//! - Refuses with the eval failure unchanged when the WebView cannot be
//!   reached: `err {"kind":"not_ready"}` (no handle yet), `err
//!   {"kind":"unavailable"}` (no WebView window on this route), `err
//!   {"kind":"timeout"}` (no result reached the REPL) or `err {"kind":
//!   "eval_error"}` (the page script threw).
//!
//! ## Limits
//!
//! - Every section is collected in the page inside its own `try`/`catch`; a
//!   missing `document.fonts` or a blocked fetch yields `null`/an `error` entry
//!   for that section, never invented values.
//! - DOM data reflects the main window's document at the moment of the call; an
//!   empty `.codicon` count before the workbench renders is real data.
//! - Extension icons are manifest paths, not file contents; the renderer
//!   resolves them.

/// Default bounded wait for the icon snapshot, in milliseconds.
pub const DefaultTimeout:u64 = 5000;

/// The WebView expression that collects codicon font, DOM and asset facts.
pub fn Script() -> &'static str {

	r#"(async () => {
  var out = { font: null, dom: null, assets: [] };
  try {
    if (typeof document !== "undefined") {
      var faces = [];
      try {
        if (document.fonts && typeof document.fonts.forEach === "function") {
          document.fonts.forEach(function (f) {
            try { if (/codicon/i.test(String(f.family || ""))) { faces.push({ family: f.family, weight: f.weight, style: f.style, status: f.status }); } } catch (e) {}
          });
        }
      } catch (e) {}
      out.font = {
        check: (document.fonts && typeof document.fonts.check === "function") ? document.fonts.check("16px codicon") : null,
        size: (document.fonts && typeof document.fonts.size === "number") ? document.fonts.size : null,
        faces: faces
      };
      var nodes = document.querySelectorAll(".codicon");
      var classes = {};
      var samples = [];
      for (var i = 0; i < nodes.length; i++) {
        var raw = nodes[i].getAttribute("class") || "";
        var parts = raw.split(/\s+/);
        for (var j = 0; j < parts.length; j++) { if (parts[j].indexOf("codicon-") === 0) { classes[parts[j]] = (classes[parts[j]] || 0) + 1; } }
        if (samples.length < 8) {
          var cs = null;
          try { cs = getComputedStyle(nodes[i]); } catch (e) {}
          samples.push({ tag: nodes[i].tagName, classes: raw, font_family: cs ? cs.fontFamily : null, text: String(nodes[i].textContent || "").slice(0, 24) });
        }
      }
      out.dom = { codicon_elements: nodes.length, distinct_classes: Object.keys(classes).length, classes: classes, samples: samples };
      var links = document.querySelectorAll('link[rel="stylesheet"]');
      var base = null;
      for (var k = 0; k < links.length; k++) {
        var href = links[k].href || "";
        if (/codicon/i.test(href)) {
          var rules = null;
          try { rules = links[k].sheet && links[k].sheet.cssRules ? links[k].sheet.cssRules.length : null; } catch (e) {}
          out.assets.push({ kind: "stylesheet", href: href, rules: rules });
          if (!base) { base = href.replace(/[^\/]*$/, ""); }
        }
      }
      if (base) {
        var names = ["codicon.css", "codicon-modifiers.css"];
        for (var n = 0; n < names.length; n++) {
          var name = names[n];
          try {
            var r = await fetch(base + name, { method: "GET", cache: "no-store" });
            var text = r.ok ? await r.text() : "";
            out.assets.push({ kind: "asset", name: name, url: base + name, status: r.status, ok: r.ok, bytes: text.length });
          } catch (e) {
            out.assets.push({ kind: "asset", name: name, url: base + name, error: String(e) });
          }
        }
      }
      try {
        var entries = performance.getEntriesByType("resource");
        for (var e = 0; e < entries.length; e++) {
          if (/codicon/i.test(entries[e].name)) {
            out.assets.push({ kind: "resource", url: entries[e].name, duration_ms: Math.round(entries[e].duration), transfer_size: entries[e].transferSize, decoded_bytes: entries[e].decodedBodySize });
          }
        }
      } catch (e) {}
    }
  } catch (e) { out.error = String(e); }
  return out;
})()"#
}

/// Lists scanned extensions that declare an icon path (real Rust-side data).
fn ExtensionIcons() -> Value {

	match super::StateOf() {
		Ok(State) => {
			let mut List:Vec<Value> = State
				.Extension
				.ScannedExtensions
				.GetAll()
				.into_iter()
				.filter_map(|(Identifier, Description)| {
					Description.Icon.filter(|Icon| !Icon.trim().is_empty()).map(
						|Icon| json!({ "icon": Icon, "identifier": Identifier }),
					)
				})
				.collect();

			List.sort_by(|A, B| {
				A.get("identifier")
					.and_then(Value::as_str)
					.cmp(&B.get("identifier").and_then(Value::as_str))
			});

			Value::Array(List)
		},

		Err(_) => Value::Null,
	}
}

/// Answers the `icons` form from the live WebView plus extension icon paths.
pub fn Fn() -> String {

	match super::super::Eval::Run(Script(), DefaultTimeout) {
		Ok((_, Payload, _)) => {
			if let Some(Object) = Payload.as_object() {
				let mut Out = Object.clone();

				Out.insert(
					String::from("source"),

					Value::String(String::from("webview")),
				);

				Out.insert(String::from("extension_icons"), ExtensionIcons());

				Reply::Ok(Value::Object(Out))
			} else {
				Reply::Err(Failure::New(
					"dispatch",

					format!("unexpected icons bridge result: {Payload}"),
				))
			}
		},

		Err(Problem) => Reply::Err(Problem),
	}
}

use serde_json::{Value, json};

use super::super::super::Reply::{self, Failure};
