// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/Snapshot/Icons.ts: live renderer the codicon font, DOM and asset facts.
 *
 * @module Binary/Host/DebugREPL/Forms/Snapshot/Icons
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into `OUT_DIR/Binary/Host/DebugREPL/Forms/Snapshot/Icons.js`;
 *   `Icons.rs` includes that output through `Script!` and evaluates it with `Forms::Eval::Run`.
 * - Returns the renderer facts described by the Rust contract of the form; every section
 *   is collected inside its own try/catch so a missing service yields real empty/null data.
 *
 * ## Limits
 *
 * - Point-in-time snapshot of the main window's services; no Rust-side handle or I/O.
 */
(async () => {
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
})()
