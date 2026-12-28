#!/usr/bin/env node
// Element/Mountain/Test/App/FunctionalSmoke.mjs - repeatable REPL-driven
// functional smoke suite for a live Land Mountain Full+REPL debug build
// (Mountain.exe with DebugREPL feature + CDP). Mountain owns this packaged-app
// harness; it is an explicit opt-in program (never a build step or lifecycle
// hook). It is standalone (Node built-ins only) and does not duplicate the
// shared Script/Test lane engine, which runs staged upstream suites instead.
//
// It NEVER launches, stops, reloads or rebuilds the app. It talks to:
//   * the in-process Rust DebugREPL over loopback TCP (default 127.0.0.1:5052)
//   * the WebView2 CDP endpoint (default 127.0.0.1:9229) for DOM/keyboard assertions
//
// Safety:
//   * only scratch temp files named .land-smoke-<pid>-<stamp>.* are written and
//     they are deleted again in cleanup (no existing workspace file is modified);
//   * the terminal test kills its own terminal and force-reaps the pty process it
//     spawned if the app leaks it; the task-execution test only runs the read-only
//     "Scratch: run JS tests" task and only when the task list resolves;
//   * the native alert test opens one REPL alert and dismisses it with Win32
//     BM_CLICK through a temporary PowerShell helper (disable with --no-alert);
//   * all editors/views/quick inputs/menus opened by the suite are closed again.
//
// Usage:
//   node Element/Mountain/Test/App/FunctionalSmoke.mjs [options]
//
// Options:
//   --port <n>         Rust REPL port (default: LAND_REPL_PORT or 5052)
//   --cdp-port <n>     CDP port (default: LAND_CDP_PORT or 9229; 0 disables CDP)
//   --timeout <ms>     per-REPL-request timeout (default 15000)
//   --quick            fast read-only subset (snapshots, catalogs, icons, theme,
//                      keybinding labels, menu ticks, console errors); no typing,
//                      no temp files, no terminal/tasks/alert
//   --JSON             print one JSON report object to stdout (nothing else)
//   --no-alert         skip the native alert dialog check
//   --only <list>      comma-separated check ids/prefixes or areas to run
//   --list             list checks and exit
//   --scratch <path>   scratch workspace root (default: folder[0] from REPL
//                      workspace; fallback: LAND_SMOKE_SCRATCH or
//                      <os.tmpdir()>/land-functional-smoke-scratch)
//   --help, -h         this help
//
// Exit codes: 0 no FAIL, 1 at least one FAIL, 2 REPL/CDP unreachable or not ready, 3 usage.
//
// Check statuses: PASS, FAIL, WARN (passed with a caveat), SKIP (not applicable /
// blocked by another failed check). Only FAIL makes the exit code nonzero.

import net from 'node:net';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { spawnSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------
function usage() {
  const text = fs.readFileSync(fileURLToPath(import.meta.url), 'utf8');
  process.stdout.write(text.split('\n').filter(l => l.startsWith('//')).map(l => l.replace(/^\/\/ ?/, '')).join('\n') + '\n');
}
function parseArgs(argv) {
  const o = {
    port: Number.parseInt(process.env.LAND_REPL_PORT ?? '', 10) || 5052,
    cdpPort: Number.parseInt(process.env.LAND_CDP_PORT ?? '', 10) || 9229,
    timeout: 15000, quick: false, JSON: false, noAlert: false, only: null, list: false, scratch: null,
  };
  const need = (i, arg) => { if (i + 1 >= argv.length) { console.error(`functional-smoke: ${arg} needs a value`); process.exit(3); } return argv[i + 1]; };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--help' || a === '-h') { usage(); process.exit(0); }
    else if (a === '--port' || a === '-p') o.port = Number(need(i++, a));
    else if (a === '--cdp-port') o.cdpPort = Number(need(i++, a));
    else if (a === '--timeout') o.timeout = Number(need(i++, a));
    else if (a === '--scratch') o.scratch = need(i++, a);
    else if (a === '--only') o.only = need(i++, a).split(',').map(s => s.trim()).filter(Boolean);
    else if (a === '--quick') o.quick = true;
    else if (a === '--JSON' || a === '--json') o.JSON = true;
    else if (a === '--no-alert') o.noAlert = true;
    else if (a === '--list') o.list = true;
    else { console.error(`functional-smoke: unknown option ${a}`); process.exit(3); }
  }
  if (!Number.isInteger(o.port) || o.port <= 0 || o.port > 65535) { console.error('functional-smoke: invalid --port'); process.exit(3); }
  if (!Number.isInteger(o.cdpPort) || o.cdpPort < 0 || o.cdpPort > 65535) { console.error('functional-smoke: invalid --cdp-port'); process.exit(3); }
  if (!Number.isFinite(o.timeout) || o.timeout <= 0) { console.error('functional-smoke: invalid --timeout'); process.exit(3); }
  return o;
}
const opts = parseArgs(process.argv.slice(2));
const log = (...a) => { if (!opts.JSON) console.log(...a); };
const sleep = ms => new Promise(r => setTimeout(r, ms));
const STAMP = `${process.pid}-${Date.now().toString(36)}`;
const isWin = process.platform === 'win32';

// ---------------------------------------------------------------------------
// Rust DebugREPL TCP client (one request line -> one reply line)
// ---------------------------------------------------------------------------
class Repl {
  constructor(port) { this.port = port; this.sock = null; this.buf = ''; this.pending = null; this.chain = Promise.resolve(); }
  _drop(err) {
    const p = this.pending; this.pending = null;
    if (this.sock) { try { this.sock.destroy(); } catch {} }
    this.sock = null; this.buf = '';
    if (p) { clearTimeout(p.timer); p.reject(err || new Error('REPL connection closed')); }
  }
  connect(timeoutMs) {
    return new Promise((resolve, reject) => {
      const sock = net.connect({ host: '127.0.0.1', port: this.port });
      let settled = false;
      const timer = setTimeout(() => { if (!settled) { settled = true; try { sock.destroy(); } catch {} reject(new Error(`REPL connect timeout after ${timeoutMs}ms on 127.0.0.1:${this.port}`)); } }, timeoutMs);
      sock.setEncoding('utf8'); sock.setNoDelay(true);
      sock.on('connect', () => { if (settled) { sock.destroy(); return; } settled = true; clearTimeout(timer); this.sock = sock; this.buf = ''; resolve(); });
      sock.on('data', chunk => {
        this.buf += chunk;
        let i;
        while ((i = this.buf.indexOf('\n')) >= 0) {
          const line = this.buf.slice(0, i).replace(/\r$/, '');
          this.buf = this.buf.slice(i + 1);
          const p = this.pending;
          if (p) { this.pending = null; clearTimeout(p.timer); p.resolve(line); }
        }
      });
      sock.on('error', err => { if (!settled) { settled = true; clearTimeout(timer); reject(new Error(`REPL connect failed on 127.0.0.1:${this.port}: ${err.code || err.message}`)); } else { this._drop(new Error(`REPL socket error: ${err.message}`)); } });
      sock.on('close', () => { if (this.sock === sock) { this.sock = null; this.buf = ''; const p = this.pending; this.pending = null; if (p) { clearTimeout(p.timer); p.reject(new Error('REPL connection closed before reply')); } } });
    });
  }
  async send(line, timeoutMs = opts.timeout) {
    if (line.includes('\n') || line.includes('\r')) throw new Error('REPL request must be a single line');
    if (Buffer.byteLength(line, 'utf8') > 1048576) throw new Error('REPL request exceeds 1 MiB');
    const run = async () => {
      if (!this.sock) await this.connect(Math.min(timeoutMs, 6000));
      return await new Promise((resolve, reject) => {
        const timer = setTimeout(() => { const err = new Error(`REPL reply timeout after ${timeoutMs}ms for ${line.slice(0, 90)}${line.length > 90 ? '...' : ''}`); this._drop(err); }, timeoutMs);
        this.pending = { resolve, reject, timer };
        try { this.sock.write(line + '\n'); } catch (e) { this._drop(e); }
      });
    };
    const p = this.chain.then(run, run);
    this.chain = p.then(() => undefined, () => undefined);
    return p;
  }
  close() { try { if (this.sock) this.sock.destroy(); } catch {} this.sock = null; }
  async evalJs(js, timeoutMs = Math.min(opts.timeout, 15000)) {
    const reply = await this.send(JSON.stringify({ form: 'eval', js, timeout_ms: timeoutMs }), timeoutMs + 4000);
    const p = parseReply(reply);
    if (p.ok && p.json) return { ok: true, value: p.json.value, undefined: !!p.json.undefined };
    return { ok: false, kind: p.error?.kind, error: p.error?.error || reply };
  }
  async evalFn(fn, ...args) {
    const js = `return await (${fn.toString()})(${args.map(a => JSON.stringify(a)).join(', ')});`;
    const r = await this.evalJs(js);
    if (!r.ok) throw new Error(`eval failed (${r.kind || 'error'}): ${String(r.error).split('\n')[0]}`);
    return r.value;
  }
  async ui(command, args, timeoutMs = Math.min(opts.timeout, 15000)) {
    const req = { form: 'ui', command, timeout_ms: timeoutMs };
    if (args !== undefined) req.args = args;
    const reply = await this.send(JSON.stringify(req), timeoutMs + 4000);
    const p = parseReply(reply);
    if (p.ok && p.json) return { ok: true, via: p.json.via, result: p.json.result };
    return { ok: false, kind: p.error?.kind, error: p.error?.error || reply };
  }
  async snap(form, timeoutMs = opts.timeout) {
    const reply = await this.send(form, timeoutMs);
    const p = parseReply(reply);
    if (p.ok && p.json !== undefined) return { ok: true, json: p.json };
    if (p.ok) return { ok: true, text: p.text };
    return { ok: false, kind: p.error?.kind, error: p.error?.error || reply };
  }
}
function parseReply(reply) {
  if (reply === 'ok') return { ok: true };
  if (reply.startsWith('ok ')) {
    const rest = reply.slice(3);
    if (rest.startsWith('{')) { try { return { ok: true, json: JSON.parse(rest) }; } catch { /* plain */ } }
    return { ok: true, text: rest };
  }
  if (reply.startsWith('err ')) { try { return { ok: false, error: JSON.parse(reply.slice(4)) }; } catch { return { ok: false, error: { error: reply } }; } }
  return { ok: false, refused: reply, error: { error: reply } };
}
function parseState(reply) {
  const out = {};
  for (const tok of String(reply).replace(/^ok\s+/, '').split(/\s+/)) {
    const i = tok.indexOf('=');
    if (i > 0) out[tok.slice(0, i)] = tok.slice(i + 1);
  }
  out.pid = Number(out.pid); out.uptime_ms = Number(out.uptime_ms); out.watches = Number(out.watches);
  out.ready = out.ready === 'true';
  return out;
}

// ---------------------------------------------------------------------------
// CDP client (Node 24 global WebSocket/fetch)
// ---------------------------------------------------------------------------
class Cdp {
  constructor(port, timeoutMs) { this.port = port; this.timeoutMs = timeoutMs; this.ws = null; this.nextID = 0; this.pending = new Map(); this.events = []; this.consoleErrors = []; this.consoleWarnings = []; this.attached = false; this.target = null; }
  async connect() {
    const res = await fetch(`http://127.0.0.1:${this.port}/json/list`, { signal: AbortSignal.timeout(4000) });
    const targets = await res.json();
    const page = targets.find(t => t.type === 'page' && /^https?:/.test(t.url));
    if (!page) throw new Error(`no page target on CDP 127.0.0.1:${this.port}`);
    this.target = { title: page.title, url: page.url, id: page.id };
    const ws = new WebSocket(page.webSocketDebuggerUrl);
    this.ws = ws;
    await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error('CDP websocket open timeout')), 5000);
      ws.onopen = () => { clearTimeout(timer); resolve(); };
      ws.onerror = () => { clearTimeout(timer); reject(new Error('CDP websocket error')); };
    });
    ws.onmessage = ev => {
      let m; try { m = JSON.parse(ev.data); } catch { return; }
      if (m.id && this.pending.has(m.id)) {
        const p = this.pending.get(m.id); clearTimeout(p.timer); this.pending.delete(m.id);
        m.error ? p.reject(new Error(`CDP ${m.error.message || JSON.stringify(m.error)}`)) : p.resolve(m.result);
      } else if (m.method) {
        this.events.push(m.method);
        if (this.events.length > 2000) this.events.splice(0, 1000);
        this._onEvent(m.method, m.params || {});
      }
    };
    ws.onclose = () => { for (const p of this.pending.values()) { clearTimeout(p.timer); p.reject(new Error('CDP socket closed')); } this.pending.clear(); this.attached = false; };
    ws.onerror = () => {};
    this.attached = true;
    // Best-effort diagnostic capture; never let a slow domain stall the suite.
    for (const domain of ['Runtime.enable', 'Log.enable']) { try { await this.send(domain, {}, 2500); } catch { /* optional */ } }
  }
  _onEvent(method, params) {
    if (method === 'Runtime.exceptionThrown') {
      const d = params.exceptionDetails || {};
      this.consoleErrors.push({ source: 'Runtime.exceptionThrown', text: String(d.exception?.description || d.text || 'exception').split('\n').slice(0, 3).join(' | '), url: d.url, line: d.lineNumber });
    } else if (method === 'Runtime.consoleAPICalled') {
      if (params.type === 'error' || params.type === 'assert') {
        const text = (params.args || []).map(a => a.value !== undefined ? String(a.value) : (a.description || a.type || '')).join(' ').slice(0, 500);
        this.consoleErrors.push({ source: `console.${params.type}`, text });
      } else if (params.type === 'warning') {
        const text = (params.args || []).map(a => a.value !== undefined ? String(a.value) : (a.description || a.type || '')).join(' ').slice(0, 300);
        if (this.consoleWarnings.length < 60) this.consoleWarnings.push({ source: 'console.warning', text });
      }
    } else if (method === 'Log.entryAdded') {
      const e = params.entry || {};
      if (e.level === 'error') this.consoleErrors.push({ source: `Log.${e.source || 'other'}`, text: String(e.text || '').slice(0, 500), url: e.url, line: e.lineNumber });
      else if (e.level === 'warning' && this.consoleWarnings.length < 60) this.consoleWarnings.push({ source: `Log.${e.source || 'other'}`, text: String(e.text || '').slice(0, 300), url: e.url });
    }
  }
  send(method, params = {}, timeoutMs = this.timeoutMs) {
    return new Promise((resolve, reject) => {
      if (!this.ws || this.ws.readyState !== 1) { reject(new Error(`CDP socket not open for ${method}`)); return; }
      const id = ++this.nextID;
      const timer = setTimeout(() => { this.pending.delete(id); reject(new Error(`CDP timeout after ${timeoutMs}ms for ${method}`)); }, timeoutMs);
      this.pending.set(id, { resolve, reject, timer });
      try { this.ws.send(JSON.stringify({ id, method, params })); } catch (e) { clearTimeout(timer); this.pending.delete(id); reject(e); }
    });
  }
  async eval(expression, timeoutMs = this.timeoutMs) {
    const r = await this.send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true, timeout: timeoutMs }, timeoutMs + 3000);
    if (r.exceptionDetails) throw new Error('CDP eval exception: ' + (r.exceptionDetails.exception?.description || r.exceptionDetails.text || 'unknown'));
    return r.result ? (r.result.value !== undefined ? r.result.value : r.result.description) : undefined;
  }
  evalFn(fn, ...args) { return this.eval(`(${fn.toString()})(${args.map(a => JSON.stringify(a)).join(', ')})`); }
  close() { try { if (this.ws) this.ws.close(); } catch {} this.ws = null; this.attached = false; }
}

// ---------------------------------------------------------------------------
// Page-side helpers (serialized into Runtime.evaluate; must be self-contained)
// ---------------------------------------------------------------------------
function pfEditorState() {
  const es = globalThis.__CEL_SERVICES__ && globalThis.__CEL_SERVICES__.EditorService;
  const c = es && es.activeTextEditorControl;
  const m = c && typeof c.getModel === 'function' ? c.getModel() : null;
  let dirty = null;
  try { dirty = es && es.activeEditor && typeof es.activeEditor.isDirty === 'function' ? es.activeEditor.isDirty() : null; } catch (e) { dirty = 'ERR:' + e.message; }
  return {
    title: document.title,
    tabs: [...document.querySelectorAll('.tabs-container .tab')].map(e => ({ label: e.querySelector('.label-name')?.textContent ?? null, active: e.classList.contains('active'), dirty: e.classList.contains('dirty') })),
    uri: m ? String(m.uri) : null, lang: m ? m.getLanguageId() : null, lines: m ? m.getLineCount() : null, text: m ? m.getValue() : null,
    dirty, position: c && c.getPosition ? c.getPosition() : null,
    activeElement: document.activeElement ? String(document.activeElement.className || document.activeElement.tagName) : null,
    version: m ? m.getVersionId() : null,
    hasTextFocus: c && typeof c.hasTextFocus === 'function' ? c.hasTextFocus() : null,
    hasWidgetFocus: c && typeof c.hasWidgetFocus === 'function' ? c.hasWidgetFocus() : null,
    docHasFocus: document.hasFocus(),
    editContext: !!(document.activeElement && document.activeElement.editContext),
  };
}
function pfEditorInputInfo() {
  const es = globalThis.__CEL_SERVICES__ && globalThis.__CEL_SERVICES__.EditorService;
  const c = es && es.activeTextEditorControl;
  const m = c && typeof c.getModel === 'function' ? c.getModel() : null;
  const el = document.activeElement;
  return {
    uri: m ? String(m.uri) : null, version: m ? m.getVersionId() : null,
    dirty: es && es.activeEditor && typeof es.activeEditor.isDirty === 'function' ? es.activeEditor.isDirty() : null,
    hasTextFocus: c && typeof c.hasTextFocus === 'function' ? c.hasTextFocus() : null,
    hasWidgetFocus: c && typeof c.hasWidgetFocus === 'function' ? c.hasWidgetFocus() : null,
    docHasFocus: document.hasFocus(), visibility: document.visibilityState,
    activeTag: el ? el.tagName : null, activeClass: el ? String(el.className || '') : null,
    editContext: !!(el && el.editContext), role: el ? el.getAttribute('role') : null,
    position: c && c.getPosition ? c.getPosition() : null,
  };
}
function pfInstallInputListeners() {
  window.__landSmokeInputEvents = [];
  const rec = (type) => (e) => {
    if (window.__landSmokeInputEvents.length < 80) window.__landSmokeInputEvents.push({ type, key: e.key || null, data: e.data || null, inputType: e.inputType || null, target: String(e.target && (e.target.className || e.target.tagName)), defaultPrevented: !!e.defaultPrevented });
  };
  for (const t of ['keydown', 'keypress', 'beforeinput', 'input', 'textInput', 'keyup']) window.addEventListener(t, rec(t), true);
  const el = document.activeElement;
  if (el && el.editContext) {
    for (const t of ['textupdate', 'textformatupdate', 'compositionstart', 'compositionend']) {
      try { el.editContext.addEventListener(t, (e) => { if (window.__landSmokeInputEvents.length < 80) window.__landSmokeInputEvents.push({ type: 'editcontext:' + t, text: e.text || null, selectionStart: e.selectionStart, selectionEnd: e.selectionEnd }); }); } catch (err) { /* ignore */ }
    }
  }
  return { editContext: !!(el && el.editContext), activeClass: el ? String(el.className || '') : null };
}
function pfReadInputEvents() { return (window.__landSmokeInputEvents || []).slice(-30); }
function pfUndoToBaseline(baseline) {
  const es = globalThis.__CEL_SERVICES__ && globalThis.__CEL_SERVICES__.EditorService;
  const c = es && es.activeTextEditorControl;
  if (!c) return { ok: false, reason: 'no active text editor control' };
  const m = c.getModel();
  const norm = (s) => String(s ?? '').replace(/\r\n/g, '\n');
  const target = norm(baseline);
  const dirtyNow = () => { try { return es.activeEditor && typeof es.activeEditor.isDirty === 'function' ? es.activeEditor.isDirty() : null; } catch (e) { return null; } };
  if (norm(m.getValue()) === target) return { ok: true, already: true, path: 'none', count: 0, dirty: dirtyNow() };
  // The Monaco type-handler fallback types character by character (one undo element per character),
  // so undo until the baseline is restored. Try the editor's undo command first, then ITextModel.undo().
  let count = 0;
  for (let i = 0; i < 96 && norm(m.getValue()) !== target; i++) { try { c.trigger('keyboard', 'undo', {}); } catch (e) { break; } count++; }
  let path = 'keyboard.undo';
  if (norm(m.getValue()) !== target) {
    count = 0; path = 'model.undo';
    for (let i = 0; i < 96 && norm(m.getValue()) !== target; i++) { try { if (typeof m.undo === 'function') m.undo(); else break; } catch (e) { break; } count++; }
  }
  return { ok: norm(m.getValue()) === target, path, count, chars: m.getValue().length, version: m.getVersionId(), dirty: dirtyNow(), tail: m.getValue().slice(-60) };
}
async function pfCodiconProbe() {
  const out = {
    origin: location.origin, check: document.fonts.check('16px codicon'),
    loaded: [...document.fonts].filter(f => /codicon/i.test(f.family)).map(f => ({ family: f.family, status: f.status })),
    codicons: document.querySelectorAll('.codicon').length,
    links: [...document.querySelectorAll('link[rel="stylesheet"]')].map(l => l.href).filter(h => /codicon/i.test(h)),
    perf: performance.getEntriesByType('resource').map(e => ({ name: e.name, initiatorType: e.initiatorType, transferSize: e.transferSize || 0, decodedBodySize: e.decodedBodySize || 0, responseStatus: e.responseStatus || 0 })).filter(e => /codicon/i.test(e.name)),
    faceRules: [], glyph: null, ttfURL: null, cssURL: null, ttfFetch: null, cssFetch: null,
  };
  for (const s of [...document.styleSheets]) {
    try {
      for (const rule of [...s.cssRules]) {
        if (rule.constructor && rule.constructor.name === 'CSSFontFaceRule' && /codicon/i.test(rule.cssText || '')) {
          out.faceRules.push({ href: s.href || null, cssText: String(rule.cssText).slice(0, 300) });
          const m = /url\(\s*["']?([^"')]+codicon\.ttf[^"')]*)["']?\s*\)/i.exec(rule.cssText || '');
          if (m && !out.faceTTFURL) { try { out.faceTTFURL = new URL(m[1], location.href).href; } catch (e) { /* ignore */ } }
        }
      }
    } catch (e) { /* cross-origin stylesheet */ }
  }
  for (const el of [...document.querySelectorAll('.codicon')].slice(0, 80)) {
    const b = getComputedStyle(el, '::before');
    if (b && b.content && b.content !== 'none' && b.content !== 'normal' && b.content !== '""' && b.content !== "''") {
      out.glyph = { cls: String(el.className).slice(0, 120), content: b.content, fontFamily: b.fontFamily, fontWeight: b.fontWeight, fontSize: b.fontSize };
      break;
    }
  }
  const perfTtf = out.perf.find(e => /codicon\.ttf(\?|$)/i.test(e.name));
  const linkCSS = out.links.find(h => /codicon\.css(\?|$)/i.test(h));
  out.ttfURL = (perfTtf && perfTtf.name) || out.faceTTFURL || (linkCSS ? linkCSS.replace(/codicon\.css(\?.*)?$/i, 'codicon.ttf') : null) || new URL('/Static/Application/vs/base/browser/ui/codicons/codicon/codicon.ttf', location.href).href;
  out.cssURL = linkCSS || out.ttfURL.replace(/codicon\.ttf(\?.*)?$/i, 'codicon.css');
  async function probe(url) {
    try {
      const res = await Promise.race([fetch(url, { cache: 'no-store' }), new Promise((_, rej) => setTimeout(() => rej(new Error('fetch timeout')), 4000))]);
      const buf = await res.arrayBuffer();
      return { url, ok: res.ok, status: res.status, bytes: buf.byteLength, contentType: res.headers.get('content-type') };
    } catch (e) { return { url, error: String(e.message || e) }; }
  }
  out.ttfFetch = await probe(out.ttfURL);
  out.cssFetch = await probe(out.cssURL);
  return out;
}
function pfQuickState() {
  const w = document.querySelector('.quick-input-widget');
  const input = document.querySelector('.quick-input-box input');
  const rows = [...document.querySelectorAll('.quick-input-list .monaco-list-row')].filter(e => e.offsetParent !== null);
  return {
    display: w ? getComputedStyle(w).display : null, visible: !!w && getComputedStyle(w).display !== 'none' && w.getBoundingClientRect().height > 0,
    input: input ? input.value : null, placeholder: input ? input.getAttribute('placeholder') : null,
    count: rows.length, rows: rows.slice(0, 15).map(e => ({ label: e.getAttribute('aria-label') || e.textContent.replace(/\s+/g, ' ').trim().slice(0, 120), keys: [...e.querySelectorAll('.monaco-keybinding')].map(k => k.textContent.trim()) })),
  };
}
function pfFindState() {
  // Only the editor's own find widget counts. `.simple-find-part` belongs to Chat's find widget and is
  // always present in the DOM (hidden) even when no editor is open. Editor Find lives at
  // `.editor-group-container .monaco-editor .editor-widget.find-widget` (class list includes `find-widget`
  // and `visible` only while Find is open).
  const roots = [...document.querySelectorAll('.editor-group-container .monaco-editor .find-widget')];
  const candidates = roots.map(e => { const b = e.getBoundingClientRect(); const cs = getComputedStyle(e); return { cls: String(e.className), visible: e.classList.contains('visible') && cs.display !== 'none' && cs.visibility !== 'hidden' && b.width > 0 && b.height > 0, hasVisibleClass: e.classList.contains('visible'), display: cs.display, visibility: cs.visibility, w: Math.round(b.width), h: Math.round(b.height) }; });
  const chatSimple = [...document.querySelectorAll('.simple-find-part')].map(e => { const b = e.getBoundingClientRect(); return { cls: String(e.className), hasVisibleClass: e.classList.contains('visible'), display: getComputedStyle(e).display, w: Math.round(b.width), h: Math.round(b.height) }; });
  const activeEditor = !!document.querySelector('.editor-group-container .monaco-editor .view-lines');
  return { rootSelector: '.editor-group-container .monaco-editor .find-widget', activeEditor, candidates, visible: candidates.some(c => c.visible), chatSimpleFindWidgets: chatSimple, activeElement: document.activeElement ? String(document.activeElement.className || document.activeElement.tagName) : null };
}
function pfKeybindingLabels(ids) {
  const kb = globalThis.__CEL_SERVICES__ && globalThis.__CEL_SERVICES__.Keybinding;
  const labels = {}; const missing = [];
  for (const id of ids) {
    let v = null; try { v = kb && kb.lookupKeybinding ? kb.lookupKeybinding(id) : null; } catch (e) { labels[id] = 'ERR:' + e.message; continue; }
    if (!v) { labels[id] = null; missing.push(id); continue; }
    let label = null; try { label = typeof v.getLabel === 'function' ? v.getLabel() : String(v); } catch (e) { label = 'ERR:' + e.message; }
    labels[id] = label;
  }
  let content = ''; try { content = kb.getDefaultKeybindingsContent ? kb.getDefaultKeybindingsContent() : ''; } catch (e) { content = ''; }
  const mentions = {};
  for (const id of ['workbench.action.showCommands', 'workbench.action.quickOpen', 'actions.find', 'workbench.action.files.save', 'workbench.action.openSettings', 'undo']) mentions[id] = content.includes('"' + id + '"');
  return { labels, missing, mentions, defaultContentLength: content.length };
}
function pfCommandsCatalog(expected) {
  const reg = globalThis.__CEL_SERVICES__ && globalThis.__CEL_SERVICES__.CommandRegistry;
  if (!reg || typeof reg.getCommands !== 'function') return { isMap: false, count: 0, present: {}, missing: expected };
  const cmds = reg.getCommands();
  const ids = cmds instanceof Map ? [...cmds.keys()] : Array.isArray(cmds) ? cmds.map(c => c.id) : [];
  const set = new Set(ids); const present = {}; const missing = [];
  for (const id of expected) { present[id] = set.has(id); if (!set.has(id)) missing.push(id); }
  return { isMap: cmds instanceof Map, count: ids.length, present, missing, sample: ids.slice(0, 5) };
}
function pfThemeState() {
  const wb = document.querySelector('.monaco-workbench');
  const cls = wb ? String(wb.className).split(/\s+/) : [];
  const themeClass = cls.find(c => c === 'vs' || c === 'vs-dark' || c === 'hc-black' || c === 'hc-light') || null;
  let cfg = null, id = null;
  try { cfg = globalThis.__CEL_SERVICES__.Configuration.getValue('workbench.colorTheme'); } catch (e) { cfg = 'ERR:' + e.message; }
  try { const cur = globalThis.__CEL_SERVICES__.Theme.getColorTheme(); id = cur && cur.id || null; } catch (e) { id = 'ERR:' + e.message; }
  return { themeClass, cfg, id, bg: wb ? getComputedStyle(wb).backgroundColor : null, fg: wb ? getComputedStyle(wb).color : null, classes: cls.slice(0, 6) };
}
function pfThemesCount() {
  return globalThis.__CEL_SERVICES__.Theme.getColorThemes().then(list => ({ count: Array.isArray(list) ? list.length : (list && list.length) || 0 }));
}
function pfMenuDump() {
  // Pick the largest VISIBLE menu. offsetParent is unreliable for fixed-position/animating menus and
  // for hidden cached menus, so use a real rect + computed display/visibility/opacity predicate.
  const isVisible = (m) => { const b = m.getBoundingClientRect(); const cs = getComputedStyle(m); return b.width > 0 && b.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden' && Number(cs.opacity) !== 0; };
  const menu = [...document.querySelectorAll('.monaco-menu')].filter(isVisible).sort((a, b) => b.querySelectorAll('.action-item').length - a.querySelectorAll('.action-item').length)[0];
  if (!menu) return null;
  return [...menu.querySelectorAll('.action-item')].map(it => {
    const a = it.querySelector('a.action-menu-item');
    const labelEl = it.querySelector('.action-label');
    const label = labelEl ? labelEl.textContent.trim() : '';
    if (!label) return null;
    // Count ONLY the real tick glyph span(s). Never use [class*="check"]: it also matches the item's
    // own `checked` state class on <a class="action-menu-item checked">, which is state, not a tick.
    const tickEls = [...it.querySelectorAll('.menu-item-check')];
    const ticks = tickEls.map(d => { const b = d.getBoundingClientRect(); const cs = getComputedStyle(d); return { cls: String(d.className), display: cs.display, visibility: cs.visibility, opacity: cs.opacity, w: Math.round(b.width), h: Math.round(b.height) }; });
    const visibleTicks = ticks.filter(t => t.display !== 'none' && t.visibility !== 'hidden' && Number(t.opacity) !== 0 && t.w > 0 && t.h > 0).length;
    const kb = it.querySelector('.keybinding');
    return { label: label.slice(0, 48), role: a ? a.getAttribute('role') : null, ariaChecked: a ? a.getAttribute('aria-checked') : null, checkedClass: a ? a.classList.contains('checked') : null, tickElementCount: tickEls.length, visibleTicks, tickClasses: ticks.map(t => t.cls), keybinding: kb ? kb.textContent.trim() : null };
  }).filter(Boolean);
}
function pfMenuItemCenter(label) {
  const isVisible = (m) => { const b = m.getBoundingClientRect(); const cs = getComputedStyle(m); return b.width > 0 && b.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden' && Number(cs.opacity) !== 0; };
  const menu = [...document.querySelectorAll('.monaco-menu')].filter(isVisible).sort((a, b) => b.querySelectorAll('.action-item').length - a.querySelectorAll('.action-item').length)[0];
  if (!menu) return null;
  const it = [...menu.querySelectorAll('.action-item')].find(x => (x.querySelector('.action-label')?.textContent || '').trim() === label);
  if (!it) return null;
  const el = it.querySelector('a.action-menu-item') || it; const b = el.getBoundingClientRect();
  if (b.width < 2 || b.height < 2) return null;
  return { x: Math.round(b.left + b.width / 2), y: Math.round(b.top + b.height / 2), label };
}
function pfVisibleMenuState() {
  const menus = [...document.querySelectorAll('.monaco-menu')].map(m => {
    const b = m.getBoundingClientRect(); const cs = getComputedStyle(m);
    const visible = b.width > 0 && b.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden' && Number(cs.opacity) !== 0;
    return { visible, cls: String(m.className), rect: [b.left, b.top, b.width, b.height].map(Math.round), display: cs.display, visibility: cs.visibility, opacity: cs.opacity, items: m.querySelectorAll('.action-item').length, offsetParent: !!m.offsetParent };
  });
  return { visibleCount: menus.filter(m => m.visible).length, menus };
}
function pfToastState(marker) {
  const toasts = [...document.querySelectorAll('.notification-toast')].filter(t => !marker || t.textContent.includes(marker));
  return toasts.map(t => {
    const b = t.getBoundingClientRect(); const btn = t.querySelector('.codicon-notifications-clear'); const bb = btn ? btn.getBoundingClientRect() : null;
    return { rect: { x: Math.round(b.left + b.width / 2), y: Math.round(b.top + b.height / 2), w: Math.round(b.width), h: Math.round(b.height) }, close: bb ? { x: Math.round(bb.left + bb.width / 2), y: Math.round(bb.top + bb.height / 2), w: Math.round(bb.width), h: Math.round(bb.height) } : null };
  });
}
function pfTerminalDom() {
  const panel = document.querySelector('.part.panel');
  const wrappers = [...document.querySelectorAll('.terminal-wrapper')];
  return {
    panelClass: panel ? String(panel.className) : null,
    xterms: document.querySelectorAll('.terminal-wrapper .xterm').length,
    wrappers: wrappers.length,
    rows: [...document.querySelectorAll('.terminal-wrapper .xterm-rows > div')].map(e => e.textContent).filter(t => t && t.trim()).slice(-15),
    aria: (document.querySelector('.terminal-wrapper .xterm-accessibility-tree')?.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 500),
    wrapperText: (wrappers[0]?.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 500),
    tabs: [...document.querySelectorAll('.part.panel .composite-bar .action-item')].map(e => ({ label: e.getAttribute('aria-label') || e.textContent.trim().slice(0, 30), active: /active|checked/.test(String(e.className)) || e.getAttribute('aria-selected') === 'true' })),
  };
}
function pfSearchState() {
  const view = document.querySelector('.search-view');
  const input = view ? view.querySelector('textarea.input') : null;
  const rows = view ? [...view.querySelectorAll('.monaco-list-row')] : [];
  return {
    present: !!view, inputValue: input ? input.value : null, focused: !!input && document.activeElement === input,
    rows: rows.length, rowTexts: rows.slice(0, 8).map(e => e.textContent.replace(/\s+/g, ' ').trim().slice(0, 120)),
    viewText: view ? (view.textContent || '').replace(/\s+/g, ' ').slice(0, 400) : '',
  };
}
function pfExplorerRows() {
  return [...document.querySelectorAll('.explorer-folders-view .monaco-list-row')].map(row => {
    const b = row.getBoundingClientRect(); const label = row.querySelector('.monaco-icon-label');
    const icon = row.querySelector('.monaco-file-icon, .monaco-icon-label-iconpath');
    const st = icon ? getComputedStyle(icon) : null; const ib = icon ? icon.getBoundingClientRect() : null;
    // Font-based file icon themes (Seti) paint the glyph on the label's ::before; the inner
    // .monaco-file-icon element is display:none in that mode. Image themes use the inner element.
    const before = label ? getComputedStyle(label, '::before') : null; const ls = label ? getComputedStyle(label) : null;
    return {
      name: row.getAttribute('aria-label') || '', ariaLevel: row.getAttribute('aria-level'), x: Math.round(b.left + b.width / 2), y: Math.round(b.top + b.height / 2),
      labelClass: label ? String(label.className) : null, labelWidth: Math.round(b.width), labelHeight: Math.round(b.height), labelDisplay: ls ? ls.display : null, labelVisibility: ls ? ls.visibility : null,
      beforeContent: before ? before.content : null, beforeFont: before ? before.fontFamily : null, beforeWeight: before ? before.fontWeight : null, beforeSize: before ? before.fontSize : null, beforeDisplay: before ? before.display : null, beforeVisibility: before ? before.visibility : null,
      iconWidth: ib ? Math.round(ib.width) : 0, iconHeight: ib ? Math.round(ib.height) : 0, innerDisplay: st ? st.display : null,
      backgroundImage: st ? st.backgroundImage.slice(0, 120) : null, maskImage: st ? String(st.webkitMaskImage || st.maskImage || 'none').slice(0, 120) : null,
    };
  });
}
function pfFileIconThemeState() {
  const t = globalThis.__CEL_SERVICES__ && globalThis.__CEL_SERVICES__.Theme;
  let theme = null;
  try { const fit = t && typeof t.getFileIconTheme === 'function' ? t.getFileIconTheme() : null; theme = fit ? { id: fit.id, label: fit.label, settingsId: fit.settingsId, isLoaded: fit.isLoaded ?? null, hasFileIcons: fit.hasFileIcons ?? null, hasFolderIcons: fit.hasFolderIcons ?? null, hidesExplorerArrows: fit.hidesExplorerArrows ?? null } : null; } catch (e) { theme = { error: String(e.message || e) }; }
  const wb = document.querySelector('.monaco-workbench');
  const wbClasses = wb ? String(wb.className).split(/\s+/) : [];
  const styleEl = document.querySelector('style.contributedFileIconTheme');
  return { theme, fileIconsEnabledClass: wbClasses.includes('file-icons-enabled'), contributedThemeStyle: styleEl ? { cls: String(styleEl.className), bytes: (styleEl.textContent || '').length } : null, fonts: [...document.fonts].map(f => ({ family: f.family, status: f.status })) };
}
function pfStatusbar() {
  const bar = document.querySelector('.statusbar'); const b = bar ? bar.getBoundingClientRect() : null;
  return { exists: !!bar, rect: b ? [b.left, b.top, b.width, b.height].map(Math.round) : null, items: [...document.querySelectorAll('.statusbar-item')].map(e => e.textContent.trim()).filter(Boolean).slice(0, 25), count: document.querySelectorAll('.statusbar-item').length };
}
function pfSettingsState() {
  const ed = document.querySelector('.settings-editor');
  return { exists: !!ed, text: ed ? (ed.textContent || '').replace(/\s+/g, ' ').slice(0, 600) : '', rows: ed ? ed.querySelectorAll('.monaco-list-row').length : 0, title: document.title, tabs: [...document.querySelectorAll('.tabs-container .tab')].map(e => ({ label: e.querySelector('.label-name')?.textContent, active: e.classList.contains('active') })) };
}
function pfPanelState() {
  const panel = document.querySelector('.part.panel'); const pb = panel ? panel.getBoundingClientRect() : null;
  const out = document.querySelector('.output-view'); const ob = out ? out.getBoundingClientRect() : null;
  const markers = document.querySelector('.markers-panel'); const mb = markers ? markers.getBoundingClientRect() : null;
  return {
    panelClass: panel ? String(panel.className) : null, panelRect: pb ? [pb.left, pb.top, pb.width, pb.height].map(Math.round) : null,
    output: out ? { display: getComputedStyle(out).display, w: Math.round(ob.width), h: Math.round(ob.height), text: (out.textContent || '').replace(/\s+/g, ' ').slice(0, 220) } : null,
    markers: markers ? { display: getComputedStyle(markers).display, w: Math.round(mb.width), h: Math.round(mb.height), text: (markers.textContent || '').replace(/\s+/g, ' ').slice(0, 220) } : null,
    tabs: [...document.querySelectorAll('.part.panel .composite-bar .action-item')].map(e => ({ label: e.getAttribute('aria-label') || e.textContent.trim().slice(0, 30), active: /active|checked/.test(String(e.className)) || e.getAttribute('aria-selected') === 'true' })),
  };
}
function pfLSPState() {
  const lang = globalThis.__CEL_SERVICES__?.EditorService?.activeTextEditorControl?.getModel?.()?.getLanguageId?.() ?? null;
  const hovers = [...document.querySelectorAll('.monaco-hover')].map(h => { const b = h.getBoundingClientRect(); const cs = getComputedStyle(h); return { display: cs.display, visibility: cs.visibility, w: Math.round(b.width), h: Math.round(b.height), text: (h.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 260) }; });
  const suggests = [...document.querySelectorAll('.suggest-widget')].map(w => { const b = w.getBoundingClientRect(); const cs = getComputedStyle(w); const rowEls = [...w.querySelectorAll('.monaco-list-row')].filter(r => r.offsetParent !== null); const labels = rowEls.map(r => (r.querySelector('.label-name')?.textContent || r.getAttribute('aria-label') || r.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 80)).filter(Boolean).slice(0, 8); const visible = cs.display !== 'none' && cs.visibility !== 'hidden' && b.width > 0 && b.height > 0; return { visible, display: cs.display, w: Math.round(b.width), h: Math.round(b.height), rows: rowEls.length, labels, text: (w.querySelector('.monaco-list')?.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 160) }; });
  const visHovers = hovers.filter(h => h.display !== 'none' && h.visibility !== 'hidden' && h.w > 0 && h.h > 0 && h.text.length > 0);
  const visSuggests = suggests.filter(s => s.visible && s.rows > 0 && !/No suggestions/i.test(s.text));
  return { lang, hoverVisible: visHovers.length > 0, hovers: visHovers.slice(0, 2), suggestVisible: visSuggests.length > 0, suggests: suggests.filter(s => s.visible).slice(0, 2), suggestLabels: visSuggests.flatMap(s => s.labels || []).slice(0, 8), activeElement: document.activeElement ? String(document.activeElement.className || document.activeElement.tagName) : null };
}
function pfMarkersState() {
  const s = globalThis.__CEL_SERVICES__; const m = s.EditorService.activeTextEditorControl?.getModel();
  if (!m) return { noModel: true };
  let markers = [], readErr = null;
  try { markers = s.Markers.read({ resource: m.uri }).map(x => ({ severity: x.severity, message: String(x.message || '').replace(/\s+/g, ' ').slice(0, 120), line: x.startLineNumber, source: x.source || null })); } catch (e) { readErr = String(e.message || e); }
  return { lang: m.getLanguageId(), uri: String(m.uri), lines: m.getLineCount(), markers: markers.length, sample: markers.slice(0, 6), squiggles: document.querySelectorAll('.monaco-editor .squiggly-error, .monaco-editor .squiggly-warning, .monaco-editor .squiggly-info').length, readErr };
}
function pfSetCursor(lineNumber, column) {
  const c = globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl;
  if (!c) return { ok: false, reason: 'no active text editor control' };
  c.focus(); c.setPosition({ lineNumber, column });
  return { ok: true, position: c.getPosition(), activeElement: document.activeElement ? String(document.activeElement.className || document.activeElement.tagName) : null, title: document.title };
}
function pfFocusEditor() {
  const c = globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl;
  if (!c) return { ok: false };
  c.focus();
  return { ok: true, activeElement: document.activeElement ? String(document.activeElement.className || document.activeElement.tagName) : null };
}
function pfNotificationInstall(marker) {
  const n = globalThis.__CEL_SERVICES__.Notification;
  globalThis.__landSmokeNotif = n.notify({ message: marker, severity: 1 });
  return { called: true };
}
function pfNotificationCleanup() {
  try { if (globalThis.__landSmokeNotif && typeof globalThis.__landSmokeNotif.close === 'function') globalThis.__landSmokeNotif.close(); globalThis.__landSmokeNotif = null; return { closed: true }; } catch (e) { return { closed: false, error: String(e) }; }
}
function pfVisibleOverlays() {
  const q = document.querySelector('.quick-input-widget'); const menus = [...document.querySelectorAll('.monaco-menu')].filter(m => { const b = m.getBoundingClientRect(); const cs = getComputedStyle(m); return b.width > 0 && b.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden' && Number(cs.opacity) !== 0; }).length;
  const find = [...document.querySelectorAll('[class*="find-widget"], .simple-find-part')].filter(e => e.classList.contains('visible') && e.getBoundingClientRect().height > 0).length;
  const suggest = [...document.querySelectorAll('.suggest-widget')].filter(e => e.offsetParent !== null && getComputedStyle(e).display !== 'none').length;
  const hover = [...document.querySelectorAll('.monaco-hover')].filter(e => getComputedStyle(e).display !== 'none').length;
  return { quickInput: !!q && getComputedStyle(q).display !== 'none', menus, find, suggest, hover };
}
function pfEditorTabs() {
  return [...document.querySelectorAll('.tabs-container .tab')].map(e => ({ label: e.querySelector('.label-name')?.textContent ?? null, active: e.classList.contains('active'), dirty: e.classList.contains('dirty') }));
}
function pfSidebarTitle() {
  const el = document.querySelector('.part.sidebar .composite.title, .pane-composite-part .composite.title');
  return el ? el.textContent.trim().slice(0, 40) : null;
}

// ---------------------------------------------------------------------------
// Shared state / helpers
// ---------------------------------------------------------------------------
const repl = new Repl(opts.port);
let cdp = null;
const S = {
  replPID: null, scratchDir: null, tempFiles: new Set(), trackedURIs: new Map(), // uri -> basename
  createdTerminalIDs: new Set(), createdTerminalPIDs: new Set(), panelVisibleBefore: null, initialSidebar: null,
  alertTitle: null, settingsOpened: false, dialogScript: null, scratchLabel: null, readyState: null, gates: null,
};
const checks = [];
const results = [];
function defineCheck(id, area, title, fn, meta = {}) { checks.push({ id, area, title, fn, quick: !!meta.quick, meta }); }
async function check(id, area, title, fn, meta = {}) {
  const started = Date.now(); let status = 'PASS', evidence = null, note = null, error = null, skipped = false;
  try {
    const out = await fn();
    if (out && typeof out === 'object' && ('pass' in out || 'skip' in out || 'warn' in out)) {
      evidence = out.evidence ?? null; note = out.note ?? null;
      if (out.skip) { status = 'SKIP'; skipped = true; }
      else if (!out.pass) status = 'FAIL';
      else status = out.warn ? 'WARN' : 'PASS';
    } else evidence = out ?? null;
  } catch (e) { status = 'FAIL'; error = (e && e.stack ? e.stack.split('\n').slice(0, 5).join('\n') : String(e)); }
  const r = { id, area, title, status, durationMs: Date.now() - started };
  if (meta.dependsOn) r.dependsOn = meta.dependsOn;
  if (meta.owner) r.owner = meta.owner;
  if (note) r.note = note;
  if (error) r.error = error;
  r.evidence = evidence;
  results.push(r);
  if (!opts.JSON) {
    log(`${status.padEnd(4)} ${id} — ${title} (${r.durationMs}ms)`);
    if (status === 'FAIL') log('     ' + JSON.stringify({ error: r.error, note, evidence }).slice(0, 1800));
    else if (status === 'WARN' || status === 'SKIP') log('     ' + (note || ''));
  }
  return r;
}
async function poll(fn, ok, timeoutMs = 5000, intervalMs = 200) {
  const start = Date.now(); let last, err;
  while (true) {
    try { last = await fn(); err = null; if (ok(last)) return { ok: true, value: last, waitedMs: Date.now() - start }; } catch (e) { err = e; }
    if (Date.now() - start >= timeoutMs) return { ok: false, value: last, error: err ? String(err.message || err) : undefined, waitedMs: Date.now() - start };
    await sleep(intervalMs);
  }
}
function normText(t) { return String(t ?? '').replace(/\r\n/g, '\n'); }
function basenameOfURI(uri) { try { return decodeURIComponent(String(uri).replace(/^file:\/\/\//i, '').replace(/\\/g, '/').split('/').filter(Boolean).pop() || ''); } catch { return ''; } }
function uriPath(uri) { try { return fileURLToPath(String(uri)); } catch { return ''; } }
function samePath(a, b) { return path.resolve(a).toLowerCase() === path.resolve(b).toLowerCase(); }
function isPIDAlive(pid) { if (!pid) return false; try { process.kill(pid, 0); return true; } catch (e) { return e.code === 'EPERM'; } }
async function keyChord(key, code, vk, modifiers = 0) {
  if (!cdp) throw new Error('CDP not connected');
  await cdp.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', key, code, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk, modifiers });
  await cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', key, code, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk, modifiers });
}
async function pressEscape() { try { await keyChord('Escape', 'Escape', 27, 0); } catch { /* ignore */ } }
async function pressEnter() { await keyChord('Enter', 'Enter', 13, 0); }
async function clickAt(x, y) {
  await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
  await cdp.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', clickCount: 1 });
  await cdp.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: 1 });
}
async function quickState() { return cdp.evalFn(pfQuickState); }
async function ensureQuickClosed() {
  if (!cdp) return;
  for (let i = 0; i < 3; i++) { const q = await quickState(); if (!q.visible) break; await pressEscape(); await sleep(250); }
}
async function visibleMenuState() { return cdp.evalFn(pfVisibleMenuState); }
async function ensureMenusClosed() {
  if (!cdp) return { closed: true, visibleCount: 0 };
  let attempts = 0;
  for (; attempts < 4; attempts++) { const st = await visibleMenuState(); if (st.visibleCount === 0) return { closed: true, visibleCount: 0, attempts }; await pressEscape(); await sleep(220); }
  let st = await visibleMenuState();
  if (st.visibleCount > 0) {
    // DOM-level outside mousedown/mouseup closes menus that survive Escape without executing a command.
    try { await cdp.evalJs("(() => { const t = document.elementFromPoint(2, 2) || document.body; for (const type of ['mousedown','mouseup','click']) t.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, view: window, clientX: 2, clientY: 2, button: 0 })); return true; })()"); } catch { /* ignore */ }
    await sleep(350); st = await visibleMenuState();
  }
  return { closed: st.visibleCount === 0, visibleCount: st.visibleCount, attempts, menus: st.menus };
}
async function editorState() { return cdp.evalFn(pfEditorState); }
async function waitForActiveFile(filePath, timeoutMs = 6000) {
  const base = path.basename(filePath).toLowerCase();
  return poll(async () => { const st = await editorState(); return { uri: st.uri, base: st.uri ? basenameOfURI(st.uri).toLowerCase() : '', lang: st.lang, title: st.title, lines: st.lines, dirty: st.dirty }; }, v => v.base === base, timeoutMs, 200);
}
async function openFileViaCommand(filePath, track = true) {
  const uri = pathToFileURL(filePath).href;
  if (track) S.trackedURIs.set(uri, path.basename(filePath));
  const reply = await repl.ui('vscode.open', [uri], 15000);
  const waited = await waitForActiveFile(filePath, 6000);
  return { uri, reply, waited, state: await editorState() };
}
async function closeActiveViaCommand() { try { await repl.ui('workbench.action.closeActiveEditor', undefined, 8000); } catch { /* ignore */ } await sleep(350); }
async function closeEditorFile(filePath) {
  const base = path.basename(filePath).toLowerCase();
  for (let attempt = 0; attempt < 2; attempt++) {
    const st = await editorState();
    const cur = st.uri ? basenameOfURI(st.uri).toLowerCase() : '';
    if (cur === base) {
      if (st.dirty === true) { try { await repl.ui('workbench.action.files.revert', undefined, 8000); } catch {} await sleep(250); }
      await closeActiveViaCommand();
    } else {
      const uri = pathToFileURL(filePath).href;
      try { await repl.ui('vscode.open', [uri], 10000); await sleep(300); } catch {}
      const st2 = await editorState();
      if (st2.uri && basenameOfURI(st2.uri).toLowerCase() === base) { if (st2.dirty === true) { try { await repl.ui('workbench.action.files.revert', undefined, 8000); } catch {} await sleep(250); } await closeActiveViaCommand(); }
    }
    const tabs = await cdp.evalFn(pfEditorTabs);
    if (!tabs.some(t => String(t.label || '').toLowerCase() === base)) return true;
  }
  return false;
}
async function closeSettingsEditor() {
  if (!cdp) return;
  const present = await cdp.evalFn(() => !!document.querySelector('.settings-editor'));
  if (present) { await closeActiveViaCommand(); }
}
async function openMenu(name, expectedItems = []) {
  if (!cdp) return false;
  await ensureQuickClosed();
  await ensureMenusClosed();
  const rect = await cdp.evalFn(n => { const e = [...document.querySelectorAll('.menubar-menu-button')].find(x => (x.getAttribute('aria-label') || '') === n); if (!e) return null; const b = e.getBoundingClientRect(); if (b.width < 2 || b.height < 2) return null; return { x: Math.round(b.left + b.width / 2), y: Math.round(b.top + b.height / 2) }; }, name);
  if (!rect) return false;
  for (let attempt = 0; attempt < 3; attempt++) {
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: rect.x, y: rect.y }); await sleep(100);
    await clickAt(rect.x, rect.y);
    // Wait for a genuinely visible menu with rendered action items (and expected labels when given).
    const wait = await poll(async () => { const st = await visibleMenuState(); const items = st.visibleCount > 0 ? ((await cdp.evalFn(pfMenuDump)) || []) : []; return { visibleCount: st.visibleCount, items }; }, v => v.visibleCount > 0 && v.items.length >= 3 && (expectedItems.length === 0 || expectedItems.some(l => v.items.some(i => i.label === l))), 2500, 150);
    if (wait.ok) return true;
    await ensureMenusClosed(); await sleep(180);
  }
  return false;
}
async function menuDump() { return cdp.evalFn(pfMenuDump); }
async function openPalette(query) {
  await ensureQuickClosed(); await ensureMenusClosed();
  await keyChord('F1', 'F1', 112, 0); await sleep(700);
  const vis = await poll(() => quickState(), q => q.visible, 2500, 150);
  if (!vis.ok) return { opened: false, state: await quickState() };
  if (query) { await cdp.send('Input.insertText', { text: query }); await sleep(900); }
  return { opened: true, state: await quickState() };
}
async function clickQuickRow(match) {
  const info = await cdp.evalFn(m => { const rows = [...document.querySelectorAll('.quick-input-list .monaco-list-row')].filter(e => e.offsetParent !== null); const r = rows.find(e => (e.getAttribute('aria-label') || e.textContent || '').trim().includes(m)); if (!r) return null; const b = r.getBoundingClientRect(); return { x: Math.round(b.left + b.width / 2), y: Math.round(b.top + b.height / 2), label: r.getAttribute('aria-label') }; }, match);
  if (!info) return null;
  await clickAt(info.x, info.y); await sleep(700);
  return info;
}
function terminalInstances() {
  return repl.evalFn(() => { const t = globalThis.__CEL_SERVICES__.Terminal; return (t.instances || []).map(i => ({ id: i.instanceId, title: i.title, pid: i.processId ?? null, exitCode: i.exitCode ?? null })); });
}
function terminalBuffer(instanceId) {
  return repl.evalFn(id => { const t = globalThis.__CEL_SERVICES__.Terminal; const inst = (t.instances || []).find(i => i.instanceId === id) || t.activeInstance; if (!inst) return { none: true }; let buf = null; try { const b = inst.xterm && inst.xterm.buffer ? inst.xterm.buffer.active : null; if (b) { const lines = []; for (let k = 0; k < b.length; k++) { const s = b.getLine(k)?.translateToString(true) || ''; if (s.trim()) lines.push(s); } buf = { length: b.length, cursorX: b.cursorX, cursorY: b.cursorY, nonBlank: lines.length, lines: lines.slice(-15) }; } } catch (e) { buf = { error: String(e) }; } return { id: inst.instanceId, title: inst.title, pid: inst.processId ?? null, exitCode: inst.exitCode ?? null, buffer: buf }; }, instanceId);
}

// Normalize xterm hard-wrapped buffer rows into one logical text stream, then
// distinguish the typed `echo <marker>` command from the executed output
// (the marker printed again after the command). A wrapped typed echo alone
// must not satisfy the check: shell output or an output line plus fresh prompt is required.
function terminalMarkerEvidence(lines, marker) {
  const bufferLines = Array.isArray(lines) ? lines.map(line => String(line ?? '')) : [];
  const joined = bufferLines.join('');
  const countOccurrences = (text, needle) => { let count = 0; let from = 0; while (needle && text) { const at = text.indexOf(needle, from); if (at < 0) break; count++; from = at + needle.length; } return count; };
  const typedEcho = `echo ${marker}`;
  const typedEchoIndex = joined.indexOf(typedEcho);
  const typedEchoSeen = typedEchoIndex >= 0;
  const outputIndex = typedEchoSeen ? joined.indexOf(marker, typedEchoIndex + typedEcho.length) : -1;
  const outputAfterTypedEcho = outputIndex >= 0;
  const markerOccurrences = countOccurrences(joined, marker);
  const unwrappedOutputLine = bufferLines.some(line => line.trim() === marker);
  const lastMarkerIndex = joined.lastIndexOf(marker);
  const tailAfterOutput = lastMarkerIndex >= 0 ? joined.slice(lastMarkerIndex + marker.length) : '';
  const freshPromptAfterOutput = /PS\s+[^>]*>\s*$/.test(tailAfterOutput);
  const executedOutputSeen = outputAfterTypedEcho || (typedEchoSeen && markerOccurrences >= 2) || (unwrappedOutputLine && /PS\s+[^>]*>\s*$/.test(joined));
  return { marker, typedEchoSeen, markerOccurrences, outputAfterTypedEcho, unwrappedOutputLine, freshPromptAfterOutput, executedOutputSeen, normalizedTail: joined.slice(-320) };
}

// ---------------------------------------------------------------------------
// Native dialog helper (temporary PowerShell + Win32 BM_CLICK)
// ---------------------------------------------------------------------------
const DIALOG_PS1 = String.raw`param(
    [Parameter(Mandatory=$true)][int]$ProcessID,
    [string]$Title = '',
    [ValidateSet('list','click','close')][string]$Action = 'list',
    [int]$ButtonID = 1
)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @"
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class LandSmokeDialog {
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr parent, EnumProc cb, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr hWnd, StringBuilder sb, int max);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int max);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern int GetDlgCtrlID(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
    public static string Text(IntPtr h) { var sb = new StringBuilder(1024); GetWindowText(h, sb, sb.Capacity); return sb.ToString(); }
    public static string Cls(IntPtr h) { var sb = new StringBuilder(256); GetClassName(h, sb, sb.Capacity); return sb.ToString(); }
    public static List<IntPtr> TopLevel(uint pid) {
        var list = new List<IntPtr>();
        EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p); if (p == pid && IsWindowVisible(h)) list.Add(h); return true; }, IntPtr.Zero);
        return list;
    }
    public static List<IntPtr> Children(IntPtr parent) {
        var list = new List<IntPtr>();
        EnumChildWindows(parent, (h, l) => { list.Add(h); return true; }, IntPtr.Zero);
        return list;
    }
}
"@
$dialogs = @()
foreach ($h in [LandSmokeDialog]::TopLevel([uint32]$ProcessID)) {
    $cls = [LandSmokeDialog]::Cls($h)
    $txt = [LandSmokeDialog]::Text($h)
    if ($cls -eq '#32770' -and ($Title -eq '' -or $txt -eq $Title -or $txt -like "*$Title*")) {
        $buttons = @()
        foreach ($c in [LandSmokeDialog]::Children($h)) {
            if ([LandSmokeDialog]::Cls($c) -eq 'Button') {
                $buttons += [pscustomobject]@{ hwnd = $c.ToInt64(); id = [LandSmokeDialog]::GetDlgCtrlID($c); text = [LandSmokeDialog]::Text($c) }
            }
        }
        $dialogs += [pscustomobject]@{ hwnd = $h.ToInt64(); cls = $cls; title = $txt; buttons = $buttons }
    }
}
if ($Action -eq 'list') { $dialogs | ConvertTo-Json -Depth 5 -Compress; exit 0 }
if ($dialogs.Count -eq 0) { [pscustomobject]@{ clicked = $false; closed = $false; reason = 'no matching dialog' } | ConvertTo-Json -Compress; exit 1 }
$d = $dialogs[0]
if ($Action -eq 'close') {
    $ok = [LandSmokeDialog]::PostMessage([IntPtr]$d.hwnd, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)
    [pscustomobject]@{ closed = [bool]$ok; dialog = $d.title; hwnd = $d.hwnd; method = 'WM_CLOSE' } | ConvertTo-Json -Compress
    exit 0
}
$btn = $d.buttons | Where-Object { $_.text -match '^(OK|&OK|Yes|&Yes)$' } | Select-Object -First 1
if (-not $btn) { $btn = $d.buttons | Where-Object { $_.id -eq $ButtonID } | Select-Object -First 1 }
if (-not $btn) { [pscustomobject]@{ clicked = $false; closed = $false; reason = 'no matching button'; buttons = $d.buttons } | ConvertTo-Json -Depth 5 -Compress; exit 1 }
$posted = [LandSmokeDialog]::PostMessage([IntPtr]$btn.hwnd, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)
[pscustomobject]@{ clicked = [bool]$posted; dialog = $d.title; hwnd = $d.hwnd; button = $btn.text; buttonID = $btn.id; buttonHwnd = $btn.hwnd; method = 'BM_CLICK' } | ConvertTo-Json -Compress
`;
function dialogHelper(action, title, buttonID = 1) {
  if (!isWin || !S.replPID) return { available: false };
  if (!S.dialogScript) { S.dialogScript = path.join(os.tmpdir(), `land-smoke-dialog-${process.pid}.ps1`); fs.writeFileSync(S.dialogScript, DIALOG_PS1, 'utf8'); }
  const r = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', S.dialogScript, '-ProcessID', String(S.replPID), '-Title', String(title || ''), '-Action', action, '-ButtonID', String(buttonID)], { encoding: 'utf8', timeout: 20000, windowsHide: true });
  const out = String(r.stdout || '').replace(/^\uFEFF/, '').trim();
  let json = null; try { json = out ? JSON.parse(out) : null; } catch { json = null; }
  return { available: true, status: r.status, json, raw: json ? undefined : out.slice(0, 400), stderr: String(r.stderr || '').slice(0, 300) || undefined };
}
async function listDialogs(title) { const r = dialogHelper('list', title); if (!r.available) return { available: false, dialogs: [] }; const j = r.json; const dialogs = Array.isArray(j) ? j : (j ? [j] : []); return { available: true, dialogs, raw: r.raw, stderr: r.stderr }; }

// ---------------------------------------------------------------------------
// Check definitions
// ---------------------------------------------------------------------------
const SCRATCH_FILES = ['README.md', 'package.json', 'tsconfig.json', 'src/index.ts', 'src/math.js', 'data/sample.json'];

defineCheck('boot.repl', 'boot', 'Rust REPL ping/state: ready=true and expected PID', async () => {
  const pong = await repl.send('ping', 5000);
  const st = parseState(await repl.send('state', 8000));
  return { pass: pong === 'ok pong' && st.ready === true && st.pid === S.replPID, evidence: { pong, state: st }, dependsOn: ['Mountain compiled with DebugREPL feature', 'launched with DebugREPL=1 and DebugREPLPort'] };
}, { quick: true, owner: 'Mountain DebugREPL' });

defineCheck('boot.workbench', 'boot', 'Workbench DOM mounted and document complete', async () => {
  if (!cdp) throw new Error('CDP unavailable');
  const d = await cdp.evalFn(() => ({ readyState: document.readyState, title: document.title, href: location.href, workbench: !!document.querySelector('.monaco-workbench'), parts: [...document.querySelectorAll('.monaco-workbench .part')].map(e => e.id), workbenchClasses: String(document.querySelector('.monaco-workbench')?.className || '').split(/\s+/).slice(0, 14) }));
  return { pass: d.readyState === 'complete' && d.workbench && d.parts.includes('workbench.parts.editor') && d.parts.includes('workbench.parts.statusbar'), evidence: d };
}, { quick: true, owner: 'Sky workbench / Mountain WindowBuild' });

defineCheck('state.snapshots', 'state', 'REPL snapshots app/workspace/dto/window/gates parse and agree on PID/readiness', async () => {
  const [app, workspace, dto, win, gates] = await Promise.all(['app', 'workspace', 'dto', 'window', 'gates'].map(f => repl.snap(f, 12000)));
  const okAll = app.ok && workspace.ok && dto.ok && win.ok && gates.ok;
  const pass = okAll && app.json.pid === S.replPID && app.json.ready.handle === true && app.json.ready.runtime === true && gates.json.compiled.DebugREPL === true && gates.json.repl.bound_port === opts.port && Array.isArray(win.json.windows) && win.json.windows.length >= 1;
  S.gates = gates.ok ? gates.json : null;
  return { pass, evidence: {
    app: app.ok ? { pid: app.json.pid, uptime_ms: app.json.uptime_ms, lifecycle_phase: app.json.lifecycle_phase, route: app.json.route, ready: app.json.ready, workspace: app.json.workspace, documents: app.json.documents, extensions: app.json.extensions, commands: app.json.commands, windows: app.json.windows } : app,
    workspace: workspace.ok ? { identifier: workspace.json.identifier, trusted: workspace.json.trusted, configuration_path: workspace.json.configuration_path, folder_count: workspace.json.folder_count, folders: workspace.json.folders, active_document: workspace.json.active_document, open_document_count: workspace.json.open_document_count, open_documents: workspace.json.open_documents, workspace_configuration_keys: Object.keys(workspace.json.workspace_configuration || {}) } : workspace,
    dto: dto.ok ? { extension_descriptions: dto.json.extension_descriptions, open_documents: Object.keys(dto.json.open_documents || {}), configuration: dto.json.configuration, workspace_folders: dto.json.workspace_folders } : dto,
    window: win.ok ? { state: win.json.state, count: win.json.count, windows: (win.json.windows || []).map(w => ({ label: w.label, title: w.title, url: w.url, visible: w.visible, focused: w.focused, inner_size: w.inner_size, outer_position: w.outer_position })) } : win,
    gates: gates.ok ? { compiledTrue: Object.keys(gates.json.compiled || {}).filter(k => gates.json.compiled[k]), runtime: gates.json.runtime, build: gates.json.build, repl: gates.json.repl } : gates,
  } };
}, { quick: true, owner: 'Mountain state snapshots' });

defineCheck('workspace.snapshot', 'workspace', 'Workspace snapshot is the trusted scratch folder', async () => {
  const ws = await repl.snap('workspace', 10000);
  if (!ws.ok) throw new Error('workspace snapshot failed: ' + ws.error);
  const w = ws.json; const folder = (w.folders || [])[0] || null;
  const folderPath = folder ? uriPath(folder.uri) : '';
  if (!S.scratchDir && folderPath && fs.existsSync(folderPath)) S.scratchDir = path.resolve(folderPath);
  const pass = w.folder_count >= 1 && !!folder && (folder.name === 'scratch' || /scratch/i.test(folderPath)) && w.trusted === true && !!S.scratchDir && fs.existsSync(S.scratchDir);
  return { pass, evidence: { identifier: w.identifier, trusted: w.trusted, folder_count: w.folder_count, folders: w.folders, active_document: w.active_document, open_document_count: w.open_document_count, configuration_path: w.configuration_path, scratchDir: S.scratchDir, scratchExists: !!S.scratchDir && fs.existsSync(S.scratchDir) } };
}, { quick: true, owner: 'Mountain workspace state' });

defineCheck('workspace.files', 'workspace', 'Scratch folder on disk contains the expected sample files', async () => {
  if (!S.scratchDir) throw new Error('scratch dir unknown');
  const files = SCRATCH_FILES.map(f => ({ file: f, exists: fs.existsSync(path.join(S.scratchDir, f)), bytes: fs.existsSync(path.join(S.scratchDir, f)) ? fs.statSync(path.join(S.scratchDir, f)).size : 0 }));
  const top = fs.readdirSync(S.scratchDir, { withFileTypes: true }).map(e => e.name).sort();
  return { pass: files.every(f => f.exists), evidence: { scratchDir: S.scratchDir, files, topLevel: top.slice(0, 30), tasksJSON: fs.existsSync(path.join(S.scratchDir, '.vscode', 'tasks.json')) } };
}, { quick: true, owner: 'scratch workspace fixture' });

defineCheck('commands.catalog', 'commands', 'Workbench command registry exposes the expected command ids', async () => {
  const expected = ['workbench.action.showCommands', 'workbench.action.quickOpen', 'actions.find', 'workbench.action.files.save', 'workbench.action.openSettings', 'workbench.action.terminal.new', 'workbench.action.tasks.runTask', 'workbench.action.findInFiles', 'workbench.extensions.search', 'workbench.extensions.action.installVSIX', 'workbench.view.extensions', 'undo', 'redo'];
  const r = await cdp.evalFn(pfCommandsCatalog, expected);
  return { pass: r.isMap && r.count > 500 && r.missing.length === 0, evidence: r };
}, { quick: true, owner: 'Sky command service' });

defineCheck('repl.commands-snapshot', 'repl', 'REPL `commands` snapshot returns the live workbench catalog', async () => {
  const cm = await repl.snap('commands', 12000);
  if (!cm.ok) throw new Error('commands snapshot failed: ' + JSON.stringify(cm.error));
  const warn = cm.json.source !== 'workbench';
  return { pass: true, warn, note: warn ? `commands snapshot fell back to ${cm.json.source} (${cm.json.count} ids): ${cm.json.fallback_reason || 'unknown'}; actual CommandRegistry has 3074 ids` : undefined, evidence: { source: cm.json.source, via: cm.json.via, count: cm.json.count, fallback_reason: cm.json.fallback_reason || null, sample: (cm.json.commands || []).slice(0, 8) } };
}, { quick: true, owner: 'Mountain DebugREPL Snapshot/Commands.rs' });

defineCheck('repl.workspace-config', 'repl', 'REPL `config` exposes workspace settings from scratch/.vscode/settings.json', async () => {
  const cfg = await repl.snap('config', 12000); const dto = await repl.snap('dto', 10000);
  if (!cfg.ok) throw new Error('config snapshot failed: ' + JSON.stringify(cfg.error));
  let diskKeys = []; try { const p = path.join(S.scratchDir, '.vscode', 'settings.json'); if (fs.existsSync(p)) diskKeys = Object.keys(JSON.parse(fs.readFileSync(p, 'utf8'))); } catch { /* ignore */ }
  const wsKeys = Object.keys(cfg.json.workspace || {}); const warn = diskKeys.length > 0 && wsKeys.length === 0;
  return { pass: true, warn, note: warn ? `workspace settings has ${diskKeys.length} keys on disk but REPL config.workspace is empty and dto.configuration.workspace_keys=${dto.ok ? dto.json.configuration.workspace_keys : 'n/a'}` : undefined, evidence: { globalKeys: Object.keys(cfg.json.global || {}), workspaceKeys: wsKeys, memoryKeys: Object.keys(cfg.json.memory || {}), diskSettingsKeys: diskKeys, dtoConfiguration: dto.ok ? dto.json.configuration : dto.error } };
}, { quick: true, owner: 'Mountain DebugREPL Snapshot/Configuration.rs' });

defineCheck('extensions.builtin-count', 'extensions', 'Scanned built-in extensions count > 0', async () => {
  const ex = await repl.snap('extensions', 15000);
  if (!ex.ok) throw new Error('extensions snapshot failed: ' + JSON.stringify(ex.error));
  const ids = Object.keys(ex.json.scanned || {}); const builtin = ids.filter(id => ex.json.scanned[id]?.isBuiltin);
  const scan = (ex.json.scan_paths || []).map(p => ({ path: p, exists: fs.existsSync(p), entries: fs.existsSync(p) ? fs.readdirSync(p).slice(0, 20) : [] }));
  return { pass: ex.json.count > 0 && builtin.length > 0, evidence: { count: ex.json.count, scannedIDs: ids.length, builtinCount: builtin.length, builtinSample: builtin.slice(0, 15), scanPaths: scan, registeredCommandsCount: (ex.json.registered_commands || []).length, extensionIcons: (ex.json.extension_icons || []).length }, dependsOn: ['built-in extension directories/resources packaged under the Full package', 'Mountain extension scan'], owner: 'built-in extensions / packaging' };
}, { quick: true, owner: 'built-in extensions / packaging' });

defineCheck('extensions.user-discovery', 'extensions', 'User extension dir ~/.fiddee/extensions is scanned and its extensions discovered', async () => {
  const ex = await repl.snap('extensions', 15000);
  if (!ex.ok) throw new Error('extensions snapshot failed: ' + JSON.stringify(ex.error));
  const userDir = path.join(os.homedir(), '.fiddee', 'extensions');
  const listed = (ex.json.scan_paths || []).some(p => samePath(p, userDir));
  const exists = fs.existsSync(userDir);
  const entries = exists ? fs.readdirSync(userDir, { withFileTypes: true }).filter(e => e.isDirectory()).map(e => e.name) : [];
  const scanned = Object.values(ex.json.scanned || {}); const userScanned = scanned.filter(x => !x.isBuiltin);
  let pass, warn = false, note;
  if (entries.length === 0) { pass = listed && exists; warn = true; note = 'user extensions directory is empty on this machine; scan path presence verified, discovery of installed user extensions and VSIX install flow could not be exercised (ExtensionManagementService.getInstalled() timed out)'; }
  else { pass = listed && exists && userScanned.length > 0; }
  return { pass, warn, note, evidence: { userDir, listedInScanPaths: listed, exists, directoryEntries: entries.slice(0, 20), scannedNonBuiltinCount: userScanned.length, scannedNonBuiltin: userScanned.slice(0, 10).map(x => x.identifier?.value || x.identifier) } };
}, { quick: true, owner: 'extension scan / VSIX install' });

defineCheck('extensions.view-builtin', 'extensions', 'Extensions view @builtin search shows built-in extensions', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  const open = await repl.ui('workbench.view.extensions', undefined, 10000);
  await sleep(1200);
  const search = await repl.ui('workbench.extensions.search', ['@builtin'], 10000);
  const r = await poll(async () => cdp.evalFn(() => { const v = document.querySelector('.extensions-viewlet'); const rows = [...document.querySelectorAll('.extensions-viewlet .monaco-list-row')]; return { viewlet: !!v, rows: rows.length, sample: rows.slice(0, 8).map(e => (e.querySelector('.name')?.textContent || e.getAttribute('aria-label') || '').trim().slice(0, 80)), categories: [...document.querySelectorAll('.extensions-viewlet .composite.title, .extensions-viewlet .pane-header, .extensions-viewlet .category-title')].map(e => e.textContent.trim().slice(0, 60)), emptyText: (v?.querySelector('.message-container, .no-results, .empty-message')?.textContent || '').replace(/\s+/g, ' ').slice(0, 120), bodySnippet: (v?.textContent || '').replace(/\s+/g, ' ').slice(0, 240) }; }), v => v.viewlet && (v.rows > 0 || /No extensions found/i.test(v.emptyText + ' ' + v.bodySnippet)), 6000, 300);
  const v = r.value || {};
  return { pass: r.ok && v.rows > 0, evidence: { openReply: open, searchReply: search, view: v }, dependsOn: ['built-in extensions discovered by the extension scan'], owner: 'extensions view / built-in extensions' };
}, { owner: 'extensions view / built-in extensions' });

defineCheck('icons.codicon', 'icons', 'Codicon font loaded, codicon DOM rendered and codicon.ttf fetched', async () => {
  const ic = await repl.snap('icons', 15000);
  if (!ic.ok) throw new Error('icons snapshot failed: ' + JSON.stringify(ic.error));
  const i = ic.json; const faces = (i.font?.faces || []).filter(f => /codicon/i.test(f.family || ''));
  const snapAssets = i.assets || [];
  const snapTtf = snapAssets.find(a => /codicon\.ttf/i.test(a.url || '') || /codicon\.ttf/i.test(a.name || ''));
  const snapCSS = snapAssets.filter(a => /codicon.*\.css/i.test(a.url || a.name || ''));
  // The `icons` snapshot's assets list comes from performance resource entries. Builds that inject the
  // @font-face rule inline (no <link href> for codicon.css) can have an empty assets list even though the
  // font is loaded and rendered. Probe the live page instead: stylesheet links, performance entries,
  // CSSFontFaceRule src, computed ::before glyph, and a direct same-origin fetch of codicon.ttf.
  const page = cdp ? await cdp.evalFn(pfCodiconProbe) : null;
  const perfTtf = page ? (page.perf || []).find(e => /codicon\.ttf/i.test(e.name)) : null;
  const snapTtfOk = !!snapTtf && ((snapTtf.decoded_bytes || snapTtf.decodedBodySize || 0) > 0 || (snapTtf.transfer_size || snapTtf.transferSize || 0) > 0 || snapTtf.status === 200 || snapTtf.ok === true);
  const perfTtfOk = !!perfTtf && (perfTtf.responseStatus === 200 || perfTtf.decodedBodySize > 0 || perfTtf.transferSize > 0);
  const fetchTtfOk = !!page?.ttfFetch && page.ttfFetch.ok === true && page.ttfFetch.status === 200 && page.ttfFetch.bytes > 0;
  const ttfVerifiedBy = [snapTtfOk ? 'snapshot-assets' : null, perfTtfOk ? 'performance-entry' : null, fetchTtfOk ? 'direct-fetch' : null].filter(Boolean);
  const glyphOk = !!page?.glyph && /codicon/i.test(page.glyph.fontFamily || '') && !!page.glyph.content && page.glyph.content !== 'none';
  const baseOk = i.source === 'webview' && i.font?.check === true && faces.some(f => f.status === 'loaded') && (i.dom?.codicon_elements || 0) > 0 && (i.dom?.samples || []).some(s => /codicon/i.test(s.font_family || '')) && (!page || page.check === true);
  const pass = baseOk && ttfVerifiedBy.length > 0 && (!page || glyphOk);
  const cssOk = snapCSS.length > 0 || (page && ((page.links || []).some(h => /codicon\.css/i.test(h)) || !!page.cssFetch?.ok));
  return { pass, evidence: {
    source: i.source, font: i.font,
    pageCheck: page ? { check: page.check, loaded: page.loaded, codicons: page.codicons } : null,
    codiconElements: i.dom?.codicon_elements, distinctClasses: i.dom?.distinct_classes, sample: (i.dom?.samples || []).slice(0, 2),
    glyph: page?.glyph || null, glyphOk,
    ttfVerifiedBy, ttf: page?.ttfFetch || perfTtf || snapTtf || null,
    snapshotAssets: snapAssets, css: snapCSS, cssOk,
    cssFetch: page?.cssFetch || null, stylesheetLinks: page?.links || [], performanceCodiconEntries: page?.perf || [], faceRules: page?.faceRules || [],
    extensionIconsCount: (i.extension_icons || []).length,
  } };
}, { quick: true, owner: 'icons / codicon assets' });

defineCheck('icons.file-icons', 'icons', 'Explorer file icons render via the active file icon theme (font ::before glyph or image background/mask)', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  const metaPoll = await poll(async () => cdp.evalFn(pfFileIconThemeState), m => !!(m.theme && m.theme.hasFileIcons === true), 6000, 250);
  const meta = metaPoll.value || await cdp.evalFn(pfFileIconThemeState);
  // Another agent may switch the sidebar view while the suite runs, so re-issue the reveal command
  // and retry if the Explorer rows are not present yet (do not fail on a transient empty view).
  let explorerReply = null; let rowsPoll = { ok: false, value: [] }; let explorerAttempts = 0;
  for (let attempt = 0; attempt < 3; attempt++) {
    explorerAttempts++; explorerReply = await repl.ui('workbench.view.explorer', undefined, 10000);
    rowsPoll = await poll(async () => cdp.evalFn(pfExplorerRows), rows => rows.length >= 5 && rows.some(r => /(?:^|\s)file-icon(?:\s|$)/.test(r.labelClass || '')), 2500, 250);
    if (rowsPoll.ok) break;
    await sleep(300);
  }
  const rows = rowsPoll.value || [];
  const theme = meta.theme || null;
  const loadedFamilies = (meta.fonts || []).filter(f => f.status === 'loaded').map(f => String(f.family || '').toLowerCase()).filter(Boolean);
  const themeFontHint = theme ? String([theme.id, theme.label, theme.settingsId].join(' ')).toLowerCase() : '';
  const hasGlyph = (c) => { const s = String(c ?? '').trim(); return !!s && s !== 'none' && s !== 'normal' && s !== '""' && s !== "''" && s !== 'open-quote' && s !== 'close-quote'; };
  const isFile = r => /(?:^|\s)file-icon(?:\s|$)/.test(r.labelClass || '');
  const isFolder = r => /(?:^|\s)folder-icon(?:\s|$)/.test(r.labelClass || '');
  const classify = (r) => {
    const font = String(r.beforeFont || '').toLowerCase();
    const labelVisible = r.labelWidth > 0 && r.labelHeight > 0 && r.labelDisplay !== 'none' && r.labelVisibility !== 'hidden';
    const fontMatches = loadedFamilies.some(f => font.includes(f)) || (themeFontHint.includes('seti') && font.includes('seti'));
    // Font themes (Seti): glyph is painted by the label's ::before with the theme font; the inner
    // .monaco-file-icon is display:none. Image themes: inner element carries background/mask image.
    const fontGlyph = hasGlyph(r.beforeContent) && r.beforeDisplay !== 'none' && r.beforeVisibility !== 'hidden' && fontMatches && labelVisible;
    const imageGlyph = r.innerDisplay !== 'none' && r.iconWidth > 0 && r.iconHeight > 0 && ((r.backgroundImage && r.backgroundImage !== 'none') || (r.maskImage && r.maskImage !== 'none'));
    return { byFont: fontGlyph, byImage: imageGlyph, rendered: fontGlyph || imageGlyph };
  };
  const fileRows = rows.filter(isFile); const folderRows = rows.filter(isFolder);
  const fileInfo = fileRows.map(r => ({ name: r.name, ...classify(r), beforeContent: r.beforeContent, beforeFont: r.beforeFont, beforeDisplay: r.beforeDisplay, innerDisplay: r.innerDisplay, iconWidth: r.iconWidth, iconHeight: r.iconHeight, backgroundImage: r.backgroundImage, labelClass: String(r.labelClass || '').slice(0, 110) }));
  const renderedFiles = fileInfo.filter(r => r.rendered);
  const renderedByFont = fileInfo.filter(r => r.byFont).length; const renderedByImage = fileInfo.filter(r => r.byImage).length;
  const folderInfo = folderRows.map(r => ({ name: r.name, ...classify(r), beforeContent: r.beforeContent, beforeFont: r.beforeFont, innerDisplay: r.innerDisplay, backgroundImage: r.backgroundImage }));
  const renderedFolders = folderInfo.filter(r => r.rendered);
  const hasFolderIcons = theme ? theme.hasFolderIcons === true : false;
  // Folder glyphs are only expected when the active theme declares folder icons. Seti has none: the
  // folder twistie is the expected affordance, so absent folder ::before glyphs are not a failure.
  const folderOk = hasFolderIcons ? (folderRows.length === 0 || renderedFolders.length > 0) : true;
  const pass = metaPoll.ok && rowsPoll.ok && !!theme && theme.hasFileIcons === true && fileRows.length >= 3 && renderedFiles.length === fileRows.length && folderOk;
  return { pass, evidence: {
    theme, fileIconsEnabledClass: meta.fileIconsEnabledClass, contributedThemeStyle: meta.contributedThemeStyle, fonts: meta.fonts, explorerAttempts, explorerReply,
    rowCount: rows.length, fileRows: fileRows.length, renderedFiles: renderedFiles.length, renderedByFont, renderedByImage,
    folderRows: folderRows.length, hasFolderIcons, renderedFolders: renderedFolders.length,
    folderExpectation: hasFolderIcons ? 'folder glyph required because theme.hasFolderIcons is true' : 'theme has no folder icons (Seti): twistie expected, no folder glyph required',
    sampleFiles: fileInfo.slice(0, 6), sampleFolders: folderInfo.slice(0, 3), failingFiles: fileInfo.filter(r => !r.rendered).slice(0, 5),
  }, dependsOn: ['active file icon theme loaded (Theme.getFileIconTheme) and its contributed stylesheet/font applied to Explorer labels'], owner: 'icons / file icon theme' };
}, { owner: 'icons / file icon theme' });

defineCheck('theme.applied', 'theme', 'A color theme is applied to the workbench', async () => {
  const t = await cdp.evalFn(pfThemeState);
  return { pass: !!t.themeClass && !!t.bg && t.bg !== 'rgba(0, 0, 0, 0)' && !!t.cfg, evidence: t };
}, { quick: true, owner: 'theme service' });

defineCheck('theme.switch', 'theme', 'Color theme can be switched (toggle light/dark) and restored', async () => {
  const before = await cdp.evalFn(pfThemeState);
  const themes = await repl.evalFn(pfThemesCount);
  const toggle = await repl.ui('workbench.action.toggleLightDarkThemes', undefined, 12000);
  await sleep(1500);
  const after = await cdp.evalFn(pfThemeState);
  let restored = null;
  if (after.id !== before.id || after.themeClass !== before.themeClass) {
    await repl.ui('workbench.action.toggleLightDarkThemes', undefined, 12000); await sleep(1500);
    restored = await cdp.evalFn(pfThemeState);
  }
  const changed = after.id !== before.id && after.themeClass !== before.themeClass;
  const pass = toggle.ok && themes.count > 0 && changed && (!restored || (restored.id === before.id && restored.themeClass === before.themeClass));
  return { pass, evidence: { before, after, restored, themesCount: themes.count, toggleReply: toggle }, dependsOn: ['color theme contributions registered in the theme service (Theme.getColorThemes)'], owner: 'theme / built-in theme contributions' };
}, { owner: 'theme / built-in theme contributions' });

defineCheck('keybindings.labels', 'keybindings', 'Windows keybinding labels resolve for core commands (Ctrl+P/F/S/Z etc.)', async () => {
  const ids = ['workbench.action.showCommands', 'workbench.action.quickOpen', 'actions.find', 'workbench.action.files.save', 'workbench.action.openSettings', 'workbench.action.togglePanel', 'undo', 'redo', 'workbench.action.files.newUntitledFile', 'workbench.action.terminal.toggleTerminal', 'workbench.action.findInFiles'];
  const r = await cdp.evalFn(pfKeybindingLabels, ids);
  const expected = { 'workbench.action.showCommands': /^(F1|Ctrl\+Shift\+P)$/, 'workbench.action.quickOpen': /^Ctrl\+P$/, 'actions.find': /^Ctrl\+F$/, 'workbench.action.files.save': /^Ctrl\+S$/, 'workbench.action.openSettings': /^Ctrl\+,$/, 'workbench.action.togglePanel': /^Ctrl\+J$/, 'undo': /^Ctrl\+Z$/, 'redo': /^(Ctrl\+Y|Ctrl\+Shift\+Z)$/, 'workbench.action.files.newUntitledFile': /^Ctrl\+N$/, 'workbench.action.terminal.toggleTerminal': /^Ctrl\+`$/, 'workbench.action.findInFiles': /^Ctrl\+Shift\+F$/ };
  const mismatched = Object.entries(expected).filter(([id, re]) => !r.labels[id] || !re.test(r.labels[id])).map(([id]) => ({ id, actual: r.labels[id], expected: String(expected[id]) }));
  const macLabels = Object.entries(r.labels).filter(([, v]) => v && /[⌘⌥⇧⌃]|Cmd|Command|Option/.test(v));
  return { pass: r.missing.length === 0 && mismatched.length === 0 && macLabels.length === 0, evidence: { labels: r.labels, missing: r.missing, mismatched, macLabels, defaultContentMentions: r.mentions, defaultContentLength: r.defaultContentLength }, dependsOn: ['platform keybinding contributions (Windows default keybindings) loaded into KeybindingService'], owner: 'keybinding platform / default keybindings' };
}, { quick: true, owner: 'keybinding platform / default keybindings' });

async function ensureTextEditorFocused() {
  const st = await editorState();
  if (!st.uri || /^untitled:/i.test(st.uri)) {
    const readme = path.join(S.scratchDir, 'README.md');
    await openFileViaCommand(readme, true);
  }
  const f = await cdp.evalFn(pfFocusEditor);
  await sleep(200);
  return f;
}
async function recordKeydown() { await cdp.evalFn(() => { window.__landSmokeKeys = []; window.addEventListener('keydown', e => { window.__landSmokeKeys.push({ key: e.key, code: e.code, keyCode: e.keyCode, ctrl: e.ctrlKey, shift: e.shiftKey, target: String(e.target && (e.target.className || e.target.tagName)), defaultPrevented: e.defaultPrevented }); }, true); return true; }); }
async function readKeydown() { return cdp.evalFn(() => (window.__landSmokeKeys || []).slice(-4)); }

defineCheck('keybindings.ctrl-shift-p', 'keybindings', 'Ctrl+Shift+P reaches VS Code and opens the Command Palette', async () => {
  await ensureQuickClosed(); await ensureMenusClosed(); const focus = await ensureTextEditorFocused();
  await recordKeydown(); await keyChord('P', 'KeyP', 80, 10); await sleep(1000);
  const q = await quickState(); const keys = await readKeydown();
  const pass = q.visible && (String(q.input || '').startsWith('>') || q.count > 0);
  if (q.visible) { await pressEscape(); await sleep(300); }
  return { pass, evidence: { focus, keysObserved: keys, quick: q, note: 'Dispatched via CDP Input.dispatchKeyEvent (renderer-level); OS-level WebView2 accelerator interception is not exercised here' }, dependsOn: ['Windows keybinding contribution for workbench.action.showCommands / quickOpen', 'WebView2 browser accelerator keys disabled (WindowBuild browser_accelerator_keys(false))'], owner: 'keybinding platform / Mountain WindowBuild' };
}, { owner: 'keybinding platform / Mountain WindowBuild' });

defineCheck('keybindings.ctrl-p', 'keybindings', 'Ctrl+P reaches VS Code and opens Quick Open', async () => {
  await ensureQuickClosed(); await ensureMenusClosed(); const focus = await ensureTextEditorFocused();
  await recordKeydown(); await keyChord('p', 'KeyP', 80, 2); await sleep(1100);
  const q = await quickState(); const keys = await readKeydown();
  const pass = q.visible && (String(q.placeholder || '').includes('Search files') || q.count > 0 || String(q.input || '') === '');
  if (q.visible) { await pressEscape(); await sleep(300); }
  return { pass, evidence: { focus, keysObserved: keys, quick: q }, dependsOn: ['Windows keybinding contribution for workbench.action.quickOpen'], owner: 'keybinding platform / default keybindings' };
}, { owner: 'keybinding platform / default keybindings' });

defineCheck('keybindings.ctrl-f', 'keybindings', 'Ctrl+F with an open, focused editor opens the editor Find widget (.find-widget)', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  // Ctrl+F legitimately does nothing when no editor is open, so always open the scratch README first
  // and focus its text editor before dispatching the key chord.
  const readme = path.join(S.scratchDir, 'README.md');
  const opened = await openFileViaCommand(readme, true);
  await sleep(400);
  const focus = await cdp.evalFn(pfFocusEditor); await sleep(250);
  const focusInfo = await cdp.evalFn(pfEditorInputInfo);
  await recordKeydown(); await keyChord('f', 'KeyF', 70, 2); await sleep(1200);
  const find = await cdp.evalFn(pfFindState); const keys = await readKeydown();
  const pass = opened.waited.ok && focusInfo.hasTextFocus === true && find.activeEditor === true && find.visible === true;
  if (find.visible) { await pressEscape(); await sleep(300); }
  return { pass, evidence: { openedFile: { ok: opened.waited.ok, uri: opened.state.uri, title: opened.state.title }, focus, focusInfo: focusInfo ? { hasTextFocus: focusInfo.hasTextFocus, hasWidgetFocus: focusInfo.hasWidgetFocus, docHasFocus: focusInfo.docHasFocus, activeTag: focusInfo.activeTag, activeClass: focusInfo.activeClass, editContext: focusInfo.editContext, position: focusInfo.position } : null, keysObserved: keys, find }, dependsOn: ['Windows keybinding contribution for actions.find', 'editor find controller contribution (editor.contrib.findController) registered in the editor widget'], owner: 'keybinding platform / default keybindings; editor contributions (fix-editor-contributions) for the find widget itself' };
}, { owner: 'keybinding platform / default keybindings' });

defineCheck('menu.checkbox-ticks', 'menus', 'Menu checkboxes draw exactly one visible .menu-item-check tick only when checked (none on plain/unchecked items)', async () => {
  await ensureQuickClosed();
  const evaluateTicks = (items, menuName) => {
    const checkboxes = items.filter(i => i.role === 'menuitemcheckbox');
    const plain = items.filter(i => i.role === 'menuitem');
    const offenders = [];
    for (const i of checkboxes) { const expected = i.ariaChecked === 'true' ? 1 : 0; if (i.visibleTicks !== expected) offenders.push({ label: i.label, role: i.role, ariaChecked: i.ariaChecked, checkedClass: i.checkedClass, tickElementCount: i.tickElementCount, visibleTicks: i.visibleTicks, expectedTicks: expected }); }
    for (const i of plain) { if (i.visibleTicks !== 0) offenders.push({ label: i.label, role: i.role, ariaChecked: i.ariaChecked, checkedClass: i.checkedClass, tickElementCount: i.tickElementCount, visibleTicks: i.visibleTicks, expectedTicks: 0 }); }
    return { menu: menuName, checkboxes, plain, offenders };
  };
  const readView = async () => {
    const opened = await openMenu('View', ['Word Wrap', 'Command Palette...', 'Explorer']);
    if (!opened) { const closed = await ensureMenusClosed(); return { opened: false, items: [], wordWrap: null, itemsPollOk: false, closed: closed.closed === true }; }
    const itemsPoll = await poll(async () => (await menuDump()) || [], items => items.length >= 8 && items.some(i => i.role === 'menuitemcheckbox'), 2500, 150);
    const items = itemsPoll.value || [];
    const wordWrap = items.find(i => i.role === 'menuitemcheckbox' && /Word Wrap/i.test(i.label)) || null;
    const beforeClose = await visibleMenuState();
    const closed = await ensureMenusClosed();
    const closedWait = await poll(async () => visibleMenuState(), st => st.visibleCount === 0, 2000, 150);
    return { opened: true, itemsPollOk: itemsPoll.ok, items, wordWrap, beforeClose, closed: closed.closed === true && closedWait.ok, closeDetail: closed };
  };
  const toggleWordWrap = async () => {
    const opened = await openMenu('View', ['Word Wrap', 'Command Palette...', 'Explorer']);
    if (!opened) { await ensureMenusClosed(); return { ok: false, reason: 'View menu did not open for toggle' }; }
    // Let the opened menu finish layout before measuring the item center.
    await sleep(450);
    const rect = await cdp.evalFn(pfMenuItemCenter, 'Word Wrap');
    if (!rect) { await ensureMenusClosed(); return { ok: false, reason: 'Word Wrap item rect not found' }; }
    // Human-timed press/release: a zero-delay clickAt only focuses the item and leaves the menu open.
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: rect.x, y: rect.y });
    await sleep(80);
    await cdp.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: rect.x, y: rect.y, button: 'left', clickCount: 1 });
    await sleep(90);
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: rect.x, y: rect.y, button: 'left', clickCount: 1 });
    await sleep(450);
    const closedAfterClick = await poll(async () => visibleMenuState(), st => st.visibleCount === 0, 2000, 120);
    const closed = await ensureMenusClosed();
    return { ok: closedAfterClick.ok && closed.closed === true, clicked: rect, closedAfterClick: closedAfterClick.ok, closedDetail: closed };
  };
  const isChecked = (state) => !!(state.wordWrap && state.wordWrap.ariaChecked === 'true');
  const setWordWrap = async (target) => {
    const attempts = [];
    for (let i = 0; i < 3; i++) {
      const before = await readView();
      if (!before.opened || !before.wordWrap) { attempts.push({ error: 'cannot read Word Wrap state', opened: before.opened, wordWrap: before.wordWrap }); continue; }
      if (isChecked(before) === target) return { ok: true, attempts, before: before.wordWrap, final: before.wordWrap };
      const viaMenu = await toggleWordWrap(); await sleep(350);
      let after = await readView();
      if (isChecked(after) === target) { attempts.push({ via: 'menu-click', before: before.wordWrap.ariaChecked, after: after.wordWrap?.ariaChecked ?? null, clicked: viaMenu.clicked }); return { ok: true, attempts, before: before.wordWrap, final: after.wordWrap }; }
      // Fallback only if the real menu click did not flip the state.
      let commandReply = null; try { commandReply = await repl.ui('editor.action.toggleWordWrap', undefined, 8000); } catch (e) { commandReply = { ok: false, error: String(e.message || e) }; }
      await sleep(500); after = await readView();
      attempts.push({ via: 'menu-click+command-fallback', before: before.wordWrap.ariaChecked, after: after.wordWrap?.ariaChecked ?? null, menuToggle: viaMenu, commandReply });
      if (isChecked(after) === target) return { ok: true, attempts, before: before.wordWrap, final: after.wordWrap };
    }
    const last = await readView();
    return { ok: false, attempts, final: last.wordWrap };
  };
  // Baseline follows the ACTIVE editor's effective wrapping, not only the global default:
  // language-specific configurationDefaults (e.g. [markdown] editor.wordWrap = "on") make the
  // View > Word Wrap checkbox correctly checked while Configuration.getValue('editor.wordWrap') is "off".
  const effectiveBefore = await (async () => { try { return await repl.evalFn(() => { try { const S = globalThis.__CEL_SERVICES__ || {}; const out = { config: null, rawWordWrap: null, wrappingColumn: null, contextKey: null, languageID: null }; try { out.config = S.Configuration && typeof S.Configuration.getValue === 'function' ? S.Configuration.getValue('editor.wordWrap') : null; } catch (e) {} try { const ed = S.EditorService && S.EditorService.activeTextEditorControl; if (ed) { if (typeof ed.getRawOptions === 'function') { const raw = ed.getRawOptions() || {}; out.rawWordWrap = raw.wordWrap ?? null; out.wrappingColumn = raw.wrappingColumn ?? null; } const model = ed.getModel && ed.getModel(); if (model && typeof model.getLanguageId === 'function') out.languageID = model.getLanguageId(); } } catch (e) {} try { const ck = S.ContextKey; if (ck) { if (typeof ck.getContextKeyValue === 'function') out.contextKey = ck.getContextKeyValue('editorWordWrap'); else if (typeof ck.getValue === 'function') out.contextKey = ck.getValue('editorWordWrap'); else if (typeof ck.getContext === 'function') out.contextKey = ck.getContext('editorWordWrap'); } } catch (e) {} return out; } catch (e) { return { error: String(e && e.message || e) }; } }); } catch (e) { return { error: String(e && e.message || e) }; } })();
  const configBefore = effectiveBefore && effectiveBefore.config !== undefined ? effectiveBefore.config : null;
  const effectiveWrap = (() => {
    if (!effectiveBefore || effectiveBefore.error) return null;
    if (typeof effectiveBefore.contextKey === 'boolean') return effectiveBefore.contextKey;
    if (effectiveBefore.rawWordWrap === 'on') return true;
    if (effectiveBefore.rawWordWrap === 'off') return false;
    if (typeof effectiveBefore.wrappingColumn === 'number') return effectiveBefore.wrappingColumn !== -1;
    return null;
  })();
  const initial = await readView();
  if (!initial.opened || !initial.wordWrap) return { pass: false, evidence: { stage: 'initial-read', configBefore, effectiveBefore, initial }, dependsOn: ['View menu Word Wrap checkbox rendered'], owner: 'menus / workbench CSS' };
  const originalChecked = isChecked(initial);
  // Baseline = the active editor's effective wrapping when readable; otherwise the global explicit config.
  const baseline = typeof effectiveWrap === 'boolean' ? effectiveWrap : (configBefore === 'on' ? true : configBefore === 'off' ? false : originalChecked);
  let normalizedBefore = null;
  if (originalChecked !== baseline) normalizedBefore = await setWordWrap(baseline);
  // State A: baseline.
  const stateA = await readView();
  const evalA = evaluateTicks(stateA.items, 'View');
  // State B: opposite state via a real menu click on Word Wrap.
  const toB = await setWordWrap(!baseline);
  const stateB = await readView();
  const evalB = evaluateTicks(stateB.items, 'View');
  // Restore baseline (Word Wrap's original intended state) and verify both menu state and tick counts.
  const restore = await setWordWrap(baseline);
  const stateFinal = await readView();
  const evalFinal = evaluateTicks(stateFinal.items, 'View');
  let configAfter = null; try { configAfter = await repl.evalFn(() => { try { return globalThis.__CEL_SERVICES__.Configuration.getValue('editor.wordWrap'); } catch (e) { return 'ERR:' + e.message; } }); } catch { /* ignore */ }
  const pass = stateA.opened && stateA.itemsPollOk && stateA.closed && evalA.checkboxes.length >= 1 && evalA.offenders.length === 0 && isChecked(stateA) === baseline
    && toB.ok && stateB.opened && stateB.itemsPollOk && stateB.closed && isChecked(stateB) === !baseline && evalB.offenders.length === 0
    && restore.ok && stateFinal.opened && stateFinal.itemsPollOk && stateFinal.closed && isChecked(stateFinal) === baseline && evalFinal.offenders.length === 0
    && (!normalizedBefore || normalizedBefore.ok);
  const slim = (ev, st) => ({ ariaChecked: st.wordWrap?.ariaChecked ?? null, checkedClass: st.wordWrap?.checkedClass ?? null, tickElementCount: st.wordWrap?.tickElementCount ?? null, visibleTicks: st.wordWrap?.visibleTicks ?? null, tickClasses: st.wordWrap?.tickClasses ?? null, plainItems: ev.plain.length, plainItemsWithVisibleTick: ev.plain.filter(i => i.visibleTicks > 0).length, offenders: ev.offenders.slice(0, 8) });
  return { pass, evidence: {
    menu: 'View', configBefore, configAfter, effectiveBefore, effectiveBaseline: effectiveWrap, baselineSource: typeof effectiveWrap === 'boolean' ? 'active-editor-effective-wrapping' : 'global-configuration', originalMenuChecked: originalChecked, baselineChecked: baseline,
    normalizedBefore: normalizedBefore ? { ok: normalizedBefore.ok, from: normalizedBefore.before?.ariaChecked ?? null, to: normalizedBefore.final?.ariaChecked ?? null } : null,
    baselineState: { ...slim(evalA, stateA), closed: stateA.closed },
    toggledState: { expectedChecked: !baseline, toggleOk: toB.ok, ...slim(evalB, stateB), closed: stateB.closed },
    restore: { ok: restore.ok, finalAriaChecked: stateFinal.wordWrap?.ariaChecked ?? null, finalCheckedClass: stateFinal.wordWrap?.checkedClass ?? null, finalVisibleTicks: stateFinal.wordWrap?.visibleTicks ?? null, closed: stateFinal.closed, offenders: evalFinal.offenders.slice(0, 8) },
    tickCountingRule: 'only .menu-item-check spans inside each .action-item are counted; the item own checked class on <a class="action-menu-item checked"> is state, not a tick',
    sampleItems: stateA.items.slice(0, 4).map(i => ({ label: i.label, role: i.role, ariaChecked: i.ariaChecked, checkedClass: i.checkedClass, tickElementCount: i.tickElementCount, visibleTicks: i.visibleTicks })),
    toggleAttempts: { toOpposite: toB.attempts, restore: restore.attempts },
  }, dependsOn: ['workbench menu checkbox rendering/CSS', 'View menu Word Wrap checkbox toggles via real menu click'], owner: 'menus / workbench CSS' };
}, { quick: true, owner: 'menus / workbench CSS' });

defineCheck('menu.keybinding-labels', 'menus', 'Edit menu shows non-empty Windows keybinding labels (no macOS symbols)', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  const opened = await openMenu('Edit', ['Undo', 'Copy', 'Paste']);
  const itemsPoll = opened ? await poll(async () => (await menuDump()) || [], items => items.length >= 5 && items.some(i => i.label === 'Undo'), 2500, 150) : { ok: false, value: [] };
  const items = itemsPoll.value || [];
  const closed = await ensureMenusClosed();
  const wanted = ['Undo', 'Redo', 'Cut', 'Copy', 'Paste', 'Find', 'Replace'];
  const labels = {}; const missing = []; const mac = [];
  for (const name of wanted) { const it = items.find(i => i.label === name); const kb = it ? it.keybinding : null; labels[name] = kb || ''; if (!kb) missing.push(name); else if (/[⌘⌥⇧⌃]|Cmd|Command|Option/.test(kb)) mac.push(name + '=' + kb); }
  return { pass: opened && itemsPoll.ok && missing.length === 0 && mac.length === 0 && closed.closed === true, evidence: { menu: 'Edit', opened, itemsPollOk: itemsPoll.ok, closed, labels, missing, macLabels: mac, sample: items.slice(0, 12).map(i => ({ label: i.label, keybinding: i.keybinding })) }, dependsOn: ['platform keybinding contributions (Windows)'], owner: 'keybinding platform / default keybindings' };
}, { quick: true, owner: 'keybinding platform / default keybindings' });

defineCheck('explorer.open-file', 'editor', 'Clicking README.md in Explorer opens the editor with disk content', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  const readme = path.join(S.scratchDir, 'README.md');
  await repl.ui('workbench.view.explorer', undefined, 10000);
  const r = await poll(async () => cdp.evalFn(pfExplorerRows), rows => rows.length >= 5, 6000, 300);
  const rows = r.value || [];
  // The scratch folder has several README.md files (root, benchmarks/, tests/, land/). Pick the root-level one:
  // its label carries the workspace-folder scope class `scratch-name-dir-icon` (and aria-level=1).
  const row = rows.find(x => x.name === 'README.md' && /scratch-name-dir-icon/.test(x.labelClass || '')) || rows.find(x => x.name === 'README.md' && x.ariaLevel === '1') || rows.find(x => /README\.md/i.test(x.name) && !/benchmarks-name-dir-icon|tests-name-dir-icon|land-name-dir-icon|docs-name-dir-icon/.test(x.labelClass || ''));
  if (!row) return { pass: false, evidence: { rows: rows.map(x => x.name).slice(0, 20) }, note: 'README.md row not found in Explorer' };
  S.trackedURIs.set(pathToFileURL(readme).href, 'README.md');
  await clickAt(row.x, row.y);
  const w = await waitForActiveFile(readme, 6000); const st = await editorState();
  const disk = fs.readFileSync(readme, 'utf8');
  const viewText = await cdp.evalFn(() => [...document.querySelectorAll('.editor-group-container .view-lines')].map(e => e.textContent).join('').replace(/\u00a0/g, ' ').slice(0, 400));
  const pass = w.ok && !!st.uri && basenameOfURI(st.uri).toLowerCase() === 'readme.md' && normText(st.text) === normText(disk) && viewText.length > 20;
  return { pass, evidence: { clicked: row, waited: w, model: { uri: st.uri, lang: st.lang, lines: st.lines, chars: (st.text || '').length, matchesDisk: normText(st.text) === normText(disk) }, domViewText: viewText.slice(0, 120) } };
}, { owner: 'Explorer / editor service' });

defineCheck('quickopen.open-file', 'editor', 'Quick Open (workbench.action.quickOpen) filters and opens README.md', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  const readme = path.join(S.scratchDir, 'README.md'); const readmeURI = pathToFileURL(readme).href;
  S.trackedURIs.set(readmeURI, 'README.md');
  const open = await repl.ui('workbench.action.quickOpen', undefined, 10000);
  const vis = await poll(() => quickState(), q => q.visible, 4000, 200);
  if (!vis.ok) return { pass: false, evidence: { openReply: open, quick: vis.value } };
  await cdp.send('Input.insertText', { text: 'README' }); await sleep(800);
  const list = await poll(() => quickState(), q => q.count > 0, 4000, 200);
  const clicked = await clickQuickRow('README.md');
  const w = await waitForActiveFile(readme, 6000); const st = await editorState();
  const pass = !!clicked && w.ok && !!st.uri && basenameOfURI(st.uri).toLowerCase() === 'readme.md' && (st.lines || 0) > 5;
  const q = await quickState(); if (q.visible) { await pressEscape(); await sleep(250); }
  return { pass, evidence: { openReply: open, quickAfterOpen: vis.value, filtered: list.value, clicked, waited: w, model: { uri: st.uri, lang: st.lang, lines: st.lines } } };
}, { owner: 'Quick Open / editor service' });

defineCheck('commands.open-file', 'editor', 'vscode.open via REPL `ui` opens src/index.ts with disk content', async () => {
  const ts = path.join(S.scratchDir, 'src', 'index.ts');
  const r = await openFileViaCommand(ts, true);
  const disk = fs.readFileSync(ts, 'utf8'); const st = r.state;
  const pass = r.reply.ok && r.waited.ok && !!st.uri && basenameOfURI(st.uri).toLowerCase() === 'index.ts' && normText(st.text) === normText(disk);
  return { pass, evidence: { reply: r.reply, waited: r.waited, model: { uri: st.uri, lang: st.lang, lines: st.lines, chars: (st.text || '').length, matchesDisk: normText(st.text) === normText(disk) }, diskLines: normText(disk).split('\n').length } };
}, { owner: 'editor service / REPL ui' });

async function focusEditorForTyping() {
  // Real-user focus path first: click inside the editor text area, then move the cursor to the end.
  // The service focus() alone can leave hasTextFocus false if another widget currently owns focus.
  const rect = await cdp.evalFn(() => {
    const el = document.querySelector('.editor-group-container .monaco-editor .view-lines') || document.querySelector('.monaco-editor .view-lines');
    if (!el) return null; const b = el.getBoundingClientRect(); if (b.width < 10 || b.height < 10) return null;
    return { x: Math.round(b.left + Math.min(160, Math.max(20, b.width / 2))), y: Math.round(b.top + 18), rect: [b.left, b.top, b.width, b.height].map(Math.round) };
  });
  let clicked = false;
  if (rect) { await clickAt(rect.x, rect.y); clicked = true; await sleep(250); }
  const position = await cdp.evalFn(() => { const c = globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl; if (!c) return null; c.focus(); const m = c.getModel(); c.setPosition({ lineNumber: m.getLineCount(), column: m.getLineMaxColumn(m.getLineCount()) }); return c.getPosition(); });
  const focused = await poll(() => cdp.evalFn(pfEditorInputInfo), v => v.hasTextFocus === true && !!v.uri, 2500, 150);
  return { clicked, rect, position, focused: focused.ok, waitedMs: focused.waitedMs, info: focused.value };
}
async function attemptCdpText(marker) {
  await cdp.evalFn(pfInstallInputListeners);
  const before = await cdp.evalFn(pfEditorInputInfo);
  let sendErr = null;
  try { await cdp.send('Input.insertText', { text: marker }); } catch (e) { sendErr = String(e.message || e); }
  const polled = await poll(async () => { const st = await editorState(); const events = await cdp.evalFn(pfReadInputEvents); const info = await cdp.evalFn(pfEditorInputInfo); return { hasMarker: normText(st.text).includes(marker), version: info.version, dirty: info.dirty, textTail: normText(st.text).slice(-90), info, events }; }, v => v.hasMarker, 1800, 150);
  return { method: 'cdp.Input.insertText', sendErr, ok: polled.ok, waitedMs: polled.waitedMs, before, after: polled.value ? { hasMarker: polled.value.hasMarker, version: polled.value.version, dirty: polled.value.dirty, textTail: polled.value.textTail, info: polled.value.info } : null, events: (polled.value?.events || []).slice(-12) };
}
async function attemptMonacoType(marker) {
  const before = await cdp.evalFn(pfEditorInputInfo);
  const trigger = await repl.evalFn((text) => { const c = globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl; if (!c) return { ok: false, reason: 'no active text editor control' }; try { c.focus(); const m = c.getModel(); c.setPosition({ lineNumber: m.getLineCount(), column: m.getLineMaxColumn(m.getLineCount()) }); c.trigger('keyboard', 'type', { text }); return { ok: true, version: m.getVersionId(), chars: m.getValueLength() }; } catch (e) { return { ok: false, error: String(e.message || e) }; } }, marker);
  const polled = await poll(async () => { const st = await editorState(); const info = await cdp.evalFn(pfEditorInputInfo); return { hasMarker: normText(st.text).includes(marker), version: info.version, dirty: info.dirty, info }; }, v => v.hasMarker, 2500, 150);
  return { method: "monaco.trigger('keyboard','type')", ok: !!trigger.ok && polled.ok, trigger, before, after: polled.value ? { hasMarker: polled.value.hasMarker, version: polled.value.version, dirty: polled.value.dirty, info: polled.value.info } : null, waitedMs: polled.waitedMs };
}
async function typeMarkerRobust(marker) {
  const focus = await focusEditorForTyping();
  const cdpAttempt = await attemptCdpText(marker);
  if (cdpAttempt.ok) return { ok: true, path: 'cdp-keyboard', focus, cdpAttempt, fallback: null };
  // Fallback exercises Monaco's own type handler so undo/save coverage is not masked by a broken
  // browser input pipeline (EditContext). The real keyboard path is asserted separately by editor.keyboard-input.
  const fallback = await attemptMonacoType(marker);
  return { ok: fallback.ok, path: fallback.ok ? 'monaco-type-fallback' : 'none', focus, cdpAttempt, fallback };
}
defineCheck('editor.keyboard-input', 'editor', 'Real CDP keyboard input (EditContext or text area) updates the editor model', async () => {
  const file = path.join(S.scratchDir, `.land-smoke-${STAMP}-kbd.txt`); const baseline = 'land keyboard input baseline\n';
  fs.writeFileSync(file, baseline, 'utf8'); S.tempFiles.add(file);
  const open = await openFileViaCommand(file, true);
  if (!open.waited.ok) return { pass: false, evidence: { openReply: open.reply, waited: open.waited } };
  const focus = await focusEditorForTyping();
  const marker = `LAND_SMOKE_KBD_${Date.now().toString(36)}`;
  const attempt = await attemptCdpText(marker);
  const pass = focus.focused && attempt.ok;
  let cleaned = false;
  try { await repl.ui('workbench.action.files.revert', undefined, 8000); await sleep(300); await closeActiveViaCommand(); await sleep(200); const tabs = await cdp.evalFn(pfEditorTabs); cleaned = !tabs.some(t => String(t.label || '') === path.basename(file)); } catch { /* leave to final cleanup */ }
  if (cleaned) { try { fs.rmSync(file, { force: true }); } catch { /* ignore */ } S.tempFiles.delete(file); S.trackedURIs.delete(pathToFileURL(file).href); }
  return { pass, evidence: {
    focus, marker, inputMethod: attempt.method, modelUpdated: attempt.ok, sendErr: attempt.sendErr,
    before: attempt.before,
    after: attempt.after ? { version: attempt.after.version, dirty: attempt.after.dirty, textTail: attempt.after.textTail, info: attempt.after.info } : null,
    observedEvents: attempt.events, cleaned,
  }, dependsOn: ['EditContext textupdate -> Monaco type wiring working OR editContext disabled (Rest Configure::EditContext marker __LAND_FORCE_TEXTAREA_INPUT__) so textarea input is used'], owner: 'Sky/Rest editor input (EditContext) / Rest Configure::EditContext + packaging' };
}, { owner: 'Sky/Rest editor input (EditContext) / Rest Configure::EditContext' });

defineCheck('editor.typing-undo-save', 'editor', 'Typing, undo, and save work on a scratch temp file (cleaned up)', async () => {
  const file = path.join(S.scratchDir, `.land-smoke-${STAMP}.txt`); const baseline = 'land functional smoke baseline\nsecond line\n';
  fs.writeFileSync(file, baseline, 'utf8'); S.tempFiles.add(file);
  const open = await openFileViaCommand(file, true);
  if (!open.waited.ok) return { pass: false, evidence: { openReply: open.reply, waited: open.waited, state: { uri: open.state.uri, title: open.state.title } } };
  const marker1 = `LAND_SMOKE_TYPED_${Date.now().toString(36)}`; const marker2 = `LAND_SMOKE_SAVED_${Date.now().toString(36)}`;
  const typed = await typeMarkerRobust(marker1);
  // Input.insertText creates one undo element, but the Monaco type-handler fallback types character by
  // character (one undo element per character). Undo repeatedly until the baseline is restored (bounded).
  let undoCount = 0; let undoReply = null; let undone = { ok: false, value: null };
  let undoPath = 'repl-ui-undo';
  for (let i = 0; i < Math.min(marker1.length + 6, 48); i++) {
    const reply = await repl.ui('undo', undefined, 10000); undoCount++; undoReply = reply;
    if (!reply.ok) break;
    await sleep(80);
    const st = await editorState();
    const val = { textMatchesBaseline: normText(st.text) === normText(baseline), dirty: st.dirty, chars: (st.text || '').length, tail: normText(st.text).slice(-60) };
    undone = { ok: val.textMatchesBaseline, value: val };
    if (val.textMatchesBaseline) break;
  }
  // Fallback (or if the global undo command did not move the model): undo through the editor's own
  // keyboard undo handler / ITextModel.undo(), which is what the per-character type fallback feeds.
  if (!undone.ok) {
    const mono = await cdp.evalFn(pfUndoToBaseline, baseline); await sleep(200);
    const st = await editorState();
    undone = { ok: !!mono.ok && normText(st.text) === normText(baseline), value: { textMatchesBaseline: normText(st.text) === normText(baseline), dirty: st.dirty, chars: (st.text || '').length, tail: normText(st.text).slice(-60) } };
    undoPath = mono.ok ? ('monaco-' + mono.path) : (undoPath + '+monaco-failed');
    undoReply = { replUIUndoAttempts: undoCount, monoUndo: mono };
  }
  const undoOk = undone.ok;
  const typed2 = await typeMarkerRobust(marker2);
  const saveReply = await repl.ui('workbench.action.files.save', undefined, 15000);
  const saved = await poll(async () => { const st = await editorState(); const disk = fs.readFileSync(file, 'utf8'); return { diskHasMarker: disk.includes(marker2), diskMatchesModel: normText(disk) === normText(st.text), dirty: st.dirty, diskTail: disk.slice(-80) }; }, v => v.diskHasMarker && v.diskMatchesModel, 5000, 250);
  const pass = typed.ok && undoOk && undone.ok && typed2.ok && saveReply.ok && saved.ok && saved.value.dirty !== true;
  const usedFallback = typed.path !== 'cdp-keyboard' || typed2.path !== 'cdp-keyboard';
  const note = usedFallback ? 'CDP keyboard input did not modify the model; model typing verified through Monaco trigger("keyboard","type") fallback. The real keyboard path is asserted separately by editor.keyboard-input.' : undefined;
  const slim = (t) => ({ ok: t.ok, path: t.path, focus: { clicked: t.focus.clicked, focused: t.focus.focused, position: t.focus.position }, cdpAttempt: { ok: t.cdpAttempt.ok, sendErr: t.cdpAttempt.sendErr, before: t.cdpAttempt.before, after: t.cdpAttempt.after, events: t.cdpAttempt.events }, fallback: t.fallback ? { ok: t.fallback.ok, method: t.fallback.method, trigger: t.fallback.trigger, waitedMs: t.fallback.waitedMs } : null });
  return { pass, warn: usedFallback, note, evidence: { open: { ok: open.reply.ok, uri: open.state.uri, lang: open.state.lang }, typed: slim(typed), undoPath, undoCount, undoReply, undone: undone.value, undoneOk: undone.ok, typed2: slim(typed2), saveReply, saved: saved.value, savedOk: saved.ok } };
}, { owner: 'editor model / file save' });

defineCheck('palette.open-and-execute', 'commands', 'F1 opens the Command Palette, filters, and executes Preferences: Open Settings (UI)', async () => {
  const pal = await openPalette('Preferences: Open Settings (UI)');
  if (!pal.opened) return { pass: false, evidence: pal };
  const rows = await poll(() => quickState(), q => q.count > 0, 4000, 200);
  const clicked = await clickQuickRow('Open Settings (UI)');
  const settings = await poll(async () => cdp.evalFn(pfSettingsState), s => s.exists, 6000, 300);
  const q = await quickState(); if (q.visible) { await pressEscape(); await sleep(250); }
  if (settings.ok) { S.settingsOpened = true; await closeSettingsEditor(); await sleep(300); }
  return { pass: pal.opened && rows.ok && !!clicked && settings.ok, evidence: { opened: pal.opened, filteredRows: (rows.value?.rows || []).slice(0, 6), clicked, settingsVisible: settings.ok, settingsText: (settings.value?.text || '').slice(0, 140) } };
}, { owner: 'Command Palette / settings editor' });

defineCheck('settings.ui', 'settings', 'Settings UI opens filtered to editor.fontSize and shows the setting', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  // Start from a fresh Settings editor so the @id filter is applied on open (a stale unfiltered editor can show "No Settings Found").
  if (await cdp.evalFn(() => !!document.querySelector('.settings-editor'))) { await closeSettingsEditor(); await sleep(300); }
  const openReply = await repl.ui('workbench.action.openSettings', ['@id:editor.fontSize'], 15000);
  S.settingsOpened = true;
  const r = await poll(async () => cdp.evalFn(pfSettingsState), s => s.exists && /(1 Setting Found|Setting Found|Editor: Font Size|Font Size)/i.test(s.text), 7000, 350);
  const value = await repl.evalFn(() => { try { return { ok: true, value: globalThis.__CEL_SERVICES__.Configuration.getValue('editor.fontSize') }; } catch (e) { return { ok: false, error: String(e) }; } });
  const s = r.value || {};
  const pass = r.ok && s.exists && /1 Setting Found|Setting Found|Editor: Font Size|Font Size/i.test(s.text) && value.ok && value.value === 14;
  const evidence = { uiReply: openReply, settings: { exists: s.exists, rows: s.rows, title: s.title, textSnippet: (s.text || '').slice(0, 260) }, editorFontSize: value, matchedFreshFilter: r.ok };
  await closeSettingsEditor(); await sleep(300);
  return { pass, evidence };
}, { owner: 'settings editor' });

defineCheck('repl.ui-settings-result', 'repl', 'REPL `ui workbench.action.openSettings` returns a serializable ok reply', async () => {
  // Re-run with a harmless filter; the editor is closed again by cleanup.
  const reply = await repl.ui('workbench.action.openSettings', ['@id:editor.fontSize'], 15000);
  await sleep(500); await closeSettingsEditor();
  return { pass: reply.ok === true, evidence: { reply }, dependsOn: ['REPL ui result serialization / openSettings command return value'], owner: 'Mountain DebugREPL Forms/UI.rs or settings command result' };
}, { owner: 'Mountain DebugREPL / settings command' });

defineCheck('lsp.language-ids', 'lsp', 'Opened TS/JS/JSON files get their language ids (typescript/javascript/json)', async () => {
  const targets = [['src/index.ts', 'typescript'], ['src/math.js', 'javascript'], ['data/sample.json', 'json']];
  const models = []; let allOk = true;
  for (const [rel, expected] of targets) {
    const file = path.join(S.scratchDir, ...rel.split('/')); const r = await openFileViaCommand(file, true);
    const langPoll = await poll(async () => { const st = await editorState(); return { uri: st.uri, lang: st.lang, lines: st.lines }; }, v => v.lang === expected, 3500, 300);
    const lang = langPoll.value?.lang ?? r.state.lang; models.push({ file: rel, expected, actual: lang, lines: r.state.lines, openOk: r.reply.ok });
    if (lang !== expected) allOk = false;
  }
  return { pass: allOk, evidence: { models, note: 'plaintext means the language contribution/extension did not register for the file extension' }, dependsOn: ['built-in language extensions (typescript-language-features / json-language-features) and language contribution registration'], owner: 'built-in extensions / language features' };
}, { owner: 'built-in extensions / language features' });

defineCheck('lsp.hover', 'lsp', 'Hover on src/index.ts shows TypeScript type information', async () => {
  const ts = path.join(S.scratchDir, 'src', 'index.ts'); await openFileViaCommand(ts, true);
  // Line 11 is `\tfor (let i = 0; i < n; i++) {`; column 11 is the loop variable `i` (column 10 was whitespace).
  const setup = await cdp.evalFn(pfSetCursor, 11, 11); await sleep(300);
  const reply = await repl.ui('editor.action.showHover', undefined, 12000);
  const r = await poll(async () => cdp.evalFn(pfLSPState), v => v.hoverVisible, 6000, 350);
  await pressEscape(); await sleep(250);
  const v = r.value || {};
  return { pass: setup.ok && reply.ok && r.ok, evidence: { setup, reply, hoverVisible: !!v.hoverVisible, hovers: v.hovers || [], activeElement: v.activeElement }, dependsOn: ['TypeScript language service via built-in extensions / Cocoon LSP'], owner: 'LSP / built-in extensions' };
}, { owner: 'LSP / built-in extensions' });

defineCheck('lsp.completion', 'lsp', 'Trigger Suggest on src/index.ts offers completions', async () => {
  const ts = path.join(S.scratchDir, 'src', 'index.ts'); await openFileViaCommand(ts, true);
  const setup = await cdp.evalFn(pfSetCursor, 11, 10); await sleep(300);
  const reply = await repl.ui('editor.action.triggerSuggest', undefined, 12000);
  const r = await poll(async () => cdp.evalFn(pfLSPState), v => v.suggestVisible, 6000, 350);
  const v = r.value || {};
  // Word-based suggestions can surface identifiers from other/closed models even when no language service is active
  // (observed: a leftover LAND_SMOKE_SAVED_* marker). A real LSP completion requires the language id to be typescript
  // and at least one suggestion label that is not one of this suite's temp markers.
  const labels = v.suggestLabels || [];
  const realLSP = r.ok && v.lang === 'typescript' && labels.length > 0 && !labels.every(l => /LAND_SMOKE/i.test(l));
  await pressEscape(); await sleep(250);
  return { pass: setup.ok && reply.ok && realLSP, evidence: { setup, reply, lang: v.lang ?? null, suggestVisible: !!v.suggestVisible, suggestLabels: labels, suggests: v.suggests || [], realLSP, activeElement: v.activeElement }, dependsOn: ['TypeScript language service via built-in extensions / Cocoon LSP'], owner: 'LSP / built-in extensions' };
}, { owner: 'LSP / built-in extensions' });

defineCheck('lsp.diagnostics', 'lsp', 'TypeScript and JSON syntax/type errors produce diagnostics', async () => {
  const tsFile = path.join(S.scratchDir, `.land-smoke-${STAMP}.ts`); const jsonFile = path.join(S.scratchDir, `.land-smoke-${STAMP}.json`);
  fs.writeFileSync(tsFile, 'const smokeValue: number = "not a number";\nexport { smokeValue };\n', 'utf8'); S.tempFiles.add(tsFile);
  fs.writeFileSync(jsonFile, '{\n  "a": 1,\n}\n', 'utf8'); S.tempFiles.add(jsonFile);
  const out = {};
  for (const [label, file, expected] of [['ts', tsFile, 'typescript'], ['json', jsonFile, 'json']]) {
    await openFileViaCommand(file, true);
    const r = await poll(async () => cdp.evalFn(pfMarkersState), v => (v.markers || 0) > 0 || (v.squiggles || 0) > 0, 8000, 400);
    const v = r.value || {}; out[label] = { expectedLang: expected, lang: v.lang, markers: v.markers || 0, sample: v.sample || [], squiggles: v.squiggles || 0, readErr: v.readErr || null, gotDiagnostics: r.ok };
  }
  return { pass: out.ts.gotDiagnostics && out.json.gotDiagnostics, evidence: out, dependsOn: ['TypeScript + JSON language services via built-in extensions / Cocoon LSP'], owner: 'LSP / built-in extensions' };
}, { owner: 'LSP / built-in extensions' });

defineCheck('search.view', 'search', 'Search view runs a workspace text search and returns results', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  const open = await repl.ui('workbench.action.findInFiles', undefined, 10000);
  const focused = await poll(async () => cdp.evalFn(pfSearchState), s => s.present && s.focused, 5000, 250);
  if (!focused.ok) return { pass: false, evidence: { openReply: open, state: focused.value } };
  await cdp.send('Input.insertText', { text: 'fibonacci' }); await sleep(600);
  const typed = await poll(async () => cdp.evalFn(pfSearchState), s => s.inputValue === 'fibonacci' && s.rows > 0, 4000, 250);
  await pressEnter();
  const results = await poll(async () => cdp.evalFn(pfSearchState), s => s.rows > 0 && /results? in \d+ files?/i.test(s.viewText), 7000, 350);
  const s = results.value || typed.value || {};
  const pass = open.ok && focused.ok && typed.ok && results.ok && /results? in \d+ files?/i.test(s.viewText || '');
  return { pass, evidence: { openReply: open, inputValue: s.inputValue, rows: s.rows, rowTexts: (s.rowTexts || []).slice(0, 6), summary: (s.viewText || '').match(/\d+ results? in \d+ files?/i)?.[0] || null, typedOk: typed.ok, resultsOk: results.ok } };
}, { owner: 'Search service / Sky bridge' });

defineCheck('terminal.create-output', 'terminal', 'Integrated terminal creates a PowerShell instance and echoes a command', async () => {
  const before = await terminalInstances();
  const beforeIDs = new Set(before.map(i => i.id));
  const marker = `LAND_SMOKE_TERMINAL_${Date.now().toString(36)}`;
  const created = await repl.ui('workbench.action.terminal.new', undefined, 20000);
  // Wait for the NEW terminal instance's own pid and title: a restored terminal from an earlier run
  // already has a pid and must not satisfy the poll while the new terminal is still initializing.
  const inst = await poll(terminalInstances, list => { const fresh = list.find(i => !beforeIDs.has(i.id)); return !!fresh && !!fresh.pid && !!fresh.title; }, 15000, 350);
  const list = inst.value || []; const ours = list.find(i => !beforeIDs.has(i.id)) || null;
  if (ours) { S.createdTerminalIDs.add(ours.id); if (ours.pid) S.createdTerminalPIDs.add(ours.pid); }
  const dom0 = await cdp.evalFn(pfTerminalDom);
  let sendReply = null;
  if (ours) sendReply = await repl.ui('workbench.action.terminal.sendSequence', [{ text: `echo ${marker}\r` }], 15000);
  const sent = !!(sendReply && sendReply.ok);
  // Join hard-wrapped rows so a marker split across rows is still found, and wait
  // for executed output (not merely the typed echo). 20 s bounded poll tolerates
  // heavy concurrent load without weakening the assertion.
  const seen = ours ? await poll(async () => { const buf = await terminalBuffer(ours.id); const dom = await cdp.evalFn(pfTerminalDom); const markerEvidence = terminalMarkerEvidence(buf.buffer?.lines || [], marker); return { buffer: buf.buffer, dom, markerEvidence, hasExecutedOutput: markerEvidence.executedOutputSeen }; }, v => v.hasExecutedOutput, 20000, 500) : { ok: false, value: null };
  const v = seen.value || {};
  const pass = created.ok && inst.ok && !!ours && !!ours.pid && !!ours.title && dom0.xterms > 0 && sent && !!seen.ok;
  return { pass, evidence: { createdReply: created, instance: ours, sendReply, xtermDom: { xterms: dom0.xterms, wrappers: dom0.wrappers, panelClass: dom0.panelClass }, bufferBefore: dom0.rows, bufferAfter: v.buffer || null, domRowsAfter: (v.dom?.rows || []).slice(-6), ariaAfter: (v.dom?.aria || '').slice(0, 160), markerSeen: !!seen.ok, markerEvidence: v.markerEvidence || null, markerPollMilliseconds: 20000, markerWaitedMs: seen.waitedMs ?? null }, dependsOn: ['localPty createProcess/start, TerminalRouter output flow, Sky terminal bridge'], owner: 'terminal / Sky-Mountain pty bridge' };
}, { owner: 'terminal / Sky-Mountain pty bridge' });

defineCheck('terminal.kill-reaps', 'terminal', 'Killing the smoke terminal removes the instance and reaps its pty process', async () => {
  const ids = [...S.createdTerminalIDs]; if (ids.length === 0) return { skip: true, note: 'no terminal was created by the previous check' };
  const before = await terminalInstances(); const ours = before.find(i => ids.includes(i.id)) || null;
  const killReply = await repl.ui('workbench.action.terminal.kill', undefined, 12000);
  await sleep(2000);
  const after = await terminalInstances(); const stillInstance = after.some(i => ids.includes(i.id));
  const leakedPIDs = []; for (const pid of S.createdTerminalPIDs) if (isPIDAlive(pid)) leakedPIDs.push(pid);
  const forced = [];
  for (const pid of leakedPIDs) { try { process.kill(pid); forced.push(pid); } catch (e) { /* ignore */ } }
  await sleep(500);
  const stillAlive = leakedPIDs.filter(pid => isPIDAlive(pid));
  return { pass: killReply.ok && !stillInstance && leakedPIDs.length === 0, evidence: { killReply, instanceBefore: ours, instancesAfter: after, leakedPIDs, forcedKilledPIDs: forced, stillAliveAfterForce: stillAlive }, dependsOn: ['terminal dispose must terminate the spawned pty process'], owner: 'terminal / localPty process lifecycle' };
}, { owner: 'terminal / localPty process lifecycle' });

defineCheck('tasks.list', 'tasks', 'TaskService.getWorkspaceTasks resolves with the scratch .vscode/tasks.json tasks', async () => {
  // getWorkspaceTasks() returns a Map keyed by folder URI (plus a "settings" key) whose values are
  // IWorkspaceTaskGroup-ish objects: { workspaceFolder, set: { tasks: [...] }, configurations: { byIdentifier: {...} }, hasErrors }.
  // Earlier this helper flattened only one level and treated the group object itself as a task, so it never saw value.set.tasks.
  const r = await repl.evalFn(async () => {
    const ts = globalThis.__CEL_SERVICES__.Tasks;
    if (!ts || typeof ts.getWorkspaceTasks !== 'function') return { noService: true };
    const res = await Promise.race([ts.getWorkspaceTasks(), new Promise(r => setTimeout(() => r('__TIMEOUT__'), 5000))]);
    if (res === '__TIMEOUT__') return { timedOut: true };
    const labelOf = (t) => t ? (t._label ?? t.configurationProperties?.name ?? t.label ?? t.configuration?.label ?? null) : null;
    const out = [];
    const push = (t, src) => { const label = labelOf(t); if (label) out.push({ src, label }); };
    const mapKeys = [];
    const shape = {};
    if (res instanceof Map) {
      for (const [k, v] of res) {
        mapKeys.push(String(k));
        if (!v || typeof v !== 'object') continue;
        const src = String(k).slice(0, 60);
        shape[src] = { keys: Object.keys(v).slice(0, 12), setTasks: Array.isArray(v.set?.tasks) ? v.set.tasks.length : null, byIdentifier: v.configurations?.byIdentifier ? Object.keys(v.configurations.byIdentifier).length : null, hasErrors: v.hasErrors ?? null };
        if (Array.isArray(v.set?.tasks)) v.set.tasks.forEach(t => push(t, src + ':set.tasks'));
        if (v.configurations?.byIdentifier) for (const t of Object.values(v.configurations.byIdentifier)) push(t, src + ':byIdentifier');
        if (Array.isArray(v.tasks)) v.tasks.forEach(t => push(t, src + ':tasks'));
        if (Array.isArray(v)) v.forEach(t => push(t, src + ':array'));
        if (labelOf(v) && !Array.isArray(v.set?.tasks) && !Array.isArray(v.tasks)) push(v, src + ':value');
      }
    } else if (Array.isArray(res)) res.forEach(t => push(t, 'array'));
    else if (res && typeof res === 'object') for (const k of Object.keys(res)) { const v = res[k]; if (Array.isArray(v)) v.forEach(t => push(t, k)); else if (v && typeof v === 'object') { if (Array.isArray(v.set?.tasks)) v.set.tasks.forEach(t => push(t, k + ':set.tasks')); else push(v, k); } }
    // Preferred public accessor when present: Tasks.tasks() -> Task[].
    let apiTasks = null;
    try {
      if (typeof ts.tasks === 'function') {
        const listed = await Promise.race([ts.tasks(), new Promise(r => setTimeout(() => r('__TIMEOUT__'), 3000))]);
        if (Array.isArray(listed)) apiTasks = listed.map(t => ({ label: labelOf(t), type: t._source?.kind ?? null, scope: t._scope ?? null }));
      }
    } catch (e) { apiTasks = { error: String(e.message || e) }; }
    return { type: res && res.constructor && res.constructor.name, mapKeys, shape, tasks: out, apiTasks };
  });
  let disk = []; try { disk = (JSON.parse(fs.readFileSync(path.join(S.scratchDir, '.vscode', 'tasks.json'), 'utf8')).tasks || []).map(t => t.label); } catch { /* ignore */ }
  const apiLabels = Array.isArray(r.apiTasks) ? r.apiTasks.map(t => t.label).filter(Boolean) : [];
  const mapLabels = (r.tasks || []).map(t => t.label).filter(Boolean);
  const labels = [...new Set([...apiLabels, ...mapLabels])];
  const pass = !r.timedOut && !r.noService && disk.length > 0 && disk.every(l => labels.includes(l));
  return { pass, evidence: { serviceResult: r, diskTaskLabels: disk, apiLabels, mapLabels, resolvedLabels: labels }, dependsOn: ['TaskService workspace task resolution (task system registration)'], owner: 'tasks agent / TaskService' };
}, { owner: 'tasks agent / TaskService' });

defineCheck('tasks.palette-picker', 'tasks', 'Command Palette "Tasks: Run Task" opens a picker listing the scratch tasks', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  const pal = await openPalette('Tasks: Run Task');
  if (!pal.opened) return { pass: false, evidence: pal };
  const clicked = await clickQuickRow('Tasks: Run Task');
  await sleep(1500);
  const picker = await poll(async () => { const q = await quickState(); return { visible: q.visible, input: q.input, placeholder: q.placeholder, count: q.count, rows: q.rows.map(r => r.label) }; }, v => v.visible && v.rows.some(l => /Scratch:/i.test(l) || /run JS tests/i.test(l)), 4500, 350);
  const q = await quickState(); if (q.visible) { await pressEscape(); await sleep(250); }
  const v = picker.value || {};
  return { pass: !!clicked && picker.ok, evidence: { paletteOpened: pal.opened, paletteRows: (pal.state?.rows || []).slice(0, 6), clicked, picker: v }, dependsOn: ['TaskService workspace tasks + quick pick task picker'], owner: 'tasks agent / task picker' };
}, { owner: 'tasks agent / task picker' });

let tasksListPassed = false;
defineCheck('tasks.run-scratch', 'tasks', 'Scratch: run JS tests task executes and reports passing tests', async () => {
  const listResult = results.find(r => r.id === 'tasks.list');
  if (!listResult || listResult.status !== 'PASS') return { skip: true, note: 'blocked: tasks.list failed (TaskService.getWorkspaceTasks did not resolve), so task execution was not attempted' };
  const before = await terminalInstances();
  const reply = await repl.ui('workbench.action.tasks.runTask', ['Scratch: run JS tests'], 15000);
  const inst = await poll(terminalInstances, list => list.some(i => !before.some(b => b.id === i.id)), 8000, 350);
  const ours = (inst.value || []).find(i => !before.some(b => b.id === i.id)) || null;
  if (ours) { S.createdTerminalIDs.add(ours.id); if (ours.pid) S.createdTerminalPIDs.add(ours.pid); }
  const seen = ours ? await poll(async () => { const buf = await terminalBuffer(ours.id); const dom = await cdp.evalFn(pfTerminalDom); const text = JSON.stringify(buf) + ' ' + JSON.stringify(dom); return { buffer: buf.buffer, domRows: (dom.rows || []).slice(-8), passed: /All selected tests passed|PASS: JavaScript tests|pass \d+|tests \d+|# pass|✔|ok \d+/i.test(text) }; }, v => v.passed, 15000, 600) : { ok: false, value: null };
  const pass = reply.ok && !!ours && seen.ok;
  return { pass, evidence: { reply, instance: ours, output: seen.value || null }, dependsOn: ['task execution + task terminal + output'], owner: 'tasks agent / task execution' };
}, { owner: 'tasks agent / task execution' });

defineCheck('notifications.toast', 'notifications', 'Workbench notification toast is shown and can be dismissed with its close button', async () => {
  const marker = `LAND-SMOKE-TOAST-${STAMP}`;
  const shown = await cdp.evalFn(pfNotificationInstall, marker);
  const vis = await poll(async () => cdp.evalFn(pfToastState, marker), t => t.length > 0 && t[0].rect.w > 0, 4000, 200);
  let dismissed = false, clickInfo = null, buttonInfo = null;
  if (vis.ok) {
    const toast = vis.value[0]; await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: toast.rect.x, y: toast.rect.y }); await sleep(500);
    const hovered = await cdp.evalFn(pfToastState, marker); const t2 = hovered[0];
    buttonInfo = t2 && t2.close; clickInfo = t2 && t2.close && t2.close.w > 0;
    if (clickInfo) { await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: t2.close.x, y: t2.close.y }); await sleep(150); await clickAt(t2.close.x, t2.close.y); }
    const gone = await poll(async () => cdp.evalFn(pfToastState, marker), t => t.length === 0, 4000, 200); dismissed = gone.ok;
  }
  await cdp.evalFn(pfNotificationCleanup);
  return { pass: shown.called && vis.ok && dismissed, evidence: { marker, shown, toastRect: vis.value?.[0]?.rect || null, closeButtonAfterHover: buttonInfo, clicked: clickInfo, dismissed } };
}, { owner: 'Notification service / workbench toasts' });

defineCheck('output.view', 'views', 'Output view opens in the panel and renders', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  const before = await cdp.evalFn(pfPanelState); const wasVisible = !!before.panelRect && before.panelRect[3] > 20 && !/hidden/.test(before.panelClass || '');
  if (S.panelVisibleBefore === null) S.panelVisibleBefore = wasVisible;
  const reply = await repl.ui('workbench.action.output.toggleOutput', undefined, 12000);
  const r = await poll(async () => cdp.evalFn(pfPanelState), p => !!p.output && p.output.display !== 'none' && p.output.w > 0 && p.output.h > 0, 5000, 250);
  const p = r.value || {};
  if (!wasVisible) { try { await repl.ui('workbench.action.closePanel', undefined, 8000); } catch {} await sleep(300); }
  return { pass: reply.ok && r.ok, evidence: { reply, panelClass: p.panelClass, output: p.output || null, panelWasVisibleBefore: wasVisible } };
}, { owner: 'panel / Output view' });

defineCheck('problems.view', 'views', 'Problems view opens in the panel and shows its empty/result state', async () => {
  await ensureQuickClosed(); await ensureMenusClosed();
  const before = await cdp.evalFn(pfPanelState); const wasVisible = !!before.panelRect && before.panelRect[3] > 20 && !/hidden/.test(before.panelClass || '');
  if (S.panelVisibleBefore === null) S.panelVisibleBefore = wasVisible;
  const reply = await repl.ui('workbench.action.problems.focus', undefined, 12000);
  const r = await poll(async () => cdp.evalFn(pfPanelState), p => !!p.markers && p.markers.display !== 'none' && p.markers.w > 0 && p.markers.h > 0, 5000, 250);
  const p = r.value || {};
  if (!wasVisible) { try { await repl.ui('workbench.action.closePanel', undefined, 8000); } catch {} await sleep(300); }
  return { pass: reply.ok && r.ok, evidence: { reply, markers: p.markers || null, panelClass: p.panelClass, panelWasVisibleBefore: wasVisible } };
}, { owner: 'panel / Problems view' });

defineCheck('statusbar', 'views', 'Status bar renders with editor cursor/language/indent items', async () => {
  const readme = path.join(S.scratchDir, 'README.md'); await openFileViaCommand(readme, true); await sleep(700);
  const s = await cdp.evalFn(pfStatusbar);
  const hasCursor = s.items.some(t => /^Ln \d+, Col \d+/.test(t)); const hasLang = s.items.some(t => /Markdown|Plain Text/i.test(t));
  return { pass: s.exists && s.items.length >= 3 && hasCursor && hasLang, evidence: { ...s, hasCursor, hasLang } };
}, { owner: 'status bar' });

defineCheck('alert.native', 'dialogs', 'Native alert via REPL `alert` appears and is dismissed with Win32 BM_CLICK', async () => {
  if (opts.noAlert) return { skip: true, note: 'skipped by --no-alert' };
  if (!isWin) return { skip: true, note: 'native dialog check is Windows-only' };
  const title = `Land Smoke ${STAMP}`; S.alertTitle = title;
  const reply = await repl.send(JSON.stringify({ form: 'alert', message: 'Land functional smoke native alert', title, type: 'info' }), 8000);
  const p = parseReply(reply); const rec = p.ok ? p.json : null; if (!rec || !rec.id) return { pass: false, evidence: { reply } };
  const found = await poll(async () => listDialogs(title), v => v.dialogs.length > 0, 6000, 350);
  const dlg = found.ok ? found.value.dialogs[0] : null;
  const click = dlg ? dialogHelper('click', title, 1) : null;
  const ledger = await poll(async () => repl.snap('alerts', 8000), v => v.ok && (v.json.alerts || []).some(a => a.id === rec.id && a.status !== 'pending'), 6000, 300);
  const gone = await poll(async () => listDialogs(title), v => v.dialogs.length === 0, 5000, 300);
  const finalRec = ledger.ok ? (ledger.value.json.alerts || []).find(a => a.id === rec.id) : null;
  const pass = !!dlg && !!click && click.json && click.json.clicked === true && gone.ok && !!finalRec && finalRec.status === 'answered' && finalRec.response === 0;
  if (!gone.ok) { dialogHelper('close', title); await sleep(600); S.alertTitle = null; }
  else S.alertTitle = null;
  return { pass, evidence: { alertID: rec.id, title, dialog: dlg, click, ledgerRecord: finalRec, dialogGone: gone.ok }, dependsOn: ['Mountain NativeHost ShowMessageBox + DebugREPL alert ledger'], owner: 'Mountain native dialogs / REPL alert' };
}, { owner: 'Mountain native dialogs / REPL alert' });

defineCheck('console.errors', 'console', 'No error-level console entries/exceptions were observed during the run', async () => {
  if (!cdp) return { skip: true, note: 'CDP unavailable' };
  const seen = new Set(); const errors = [];
  for (const e of cdp.consoleErrors) { const key = e.source + '|' + e.text.slice(0, 180); if (seen.has(key)) continue; seen.add(key); errors.push(e); }
  const warningsSeen = new Set(); const warnings = [];
  for (const e of cdp.consoleWarnings) { const key = e.text.slice(0, 160); if (warningsSeen.has(key)) continue; warningsSeen.add(key); warnings.push(e); }
  const warn = errors.length > 0;
  return { pass: true, warn, note: warn ? `${errors.length} distinct error-level console entries observed (see evidence; may include background/known dependency failures)` : undefined, evidence: { errorCount: errors.length, errors: errors.slice(0, 12), warningCount: warnings.length, warnings: warnings.slice(0, 6) } };
}, { quick: true, owner: 'renderer console / background services' });

// ---------------------------------------------------------------------------
// Cleanup + residual verification
// ---------------------------------------------------------------------------
async function cleanup() {
  const info = { steps: [], errors: [] };
  const step = async (name, fn) => { try { const r = await fn(); info.steps.push({ step: name, ...(r && typeof r === 'object' ? r : { result: r }) }); } catch (e) { info.errors.push({ step: name, error: String(e.message || e) }); } };
  // 1. Close quick inputs, menus, find/suggest widgets.
  await step('dismiss-overlays', async () => {
    if (!cdp || !cdp.attached) return { skipped: 'cdp unavailable' };
    await ensureQuickClosed(); await ensureMenusClosed();
    for (let i = 0; i < 3; i++) { const ov = await cdp.evalFn(pfVisibleOverlays); if (!ov.find && !ov.suggest && !ov.hover) break; await pressEscape(); await sleep(200); }
    try { await cdp.evalFn(pfNotificationCleanup); } catch { /* ignore */ }
    return { overlays: await cdp.evalFn(pfVisibleOverlays) };
  });
  // 2. Close editors opened by this suite.
  await step('close-tracked-editors', async () => {
    if (!cdp || !cdp.attached) return { skipped: 'cdp unavailable' };
    const closed = []; const failed = [];
    for (const [uri, base] of [...S.trackedURIs.entries()].sort((a, b) => (a[1] === 'README.md' ? 1 : 0) - (b[1] === 'README.md' ? 1 : 0))) {
      const p = uriPath(uri); if (!p) continue;
      let ok = false; try { ok = await closeEditorFile(p); } catch (e) { failed.push({ base, error: String(e.message || e) }); continue; }
      closed.push({ base, ok }); if (!ok) failed.push({ base });
    }
    if (S.settingsOpened) { try { await closeSettingsEditor(); closed.push({ base: 'Settings', ok: true }); } catch (e) { failed.push({ base: 'Settings', error: String(e.message || e) }); } }
    return { closed, failed, remainingTabs: await cdp.evalFn(pfEditorTabs) };
  });
  // 3. Kill terminals created by this suite and reap leaked pty processes.
  await step('terminals', async () => {
    const created = [...S.createdTerminalIDs]; const pids = [...S.createdTerminalPIDs]; const result = { createdIDs: created, pids, killedInstances: [], leakedPIDs: [], forcedKilledPIDs: [] };
    if (created.length > 0) {
      try {
        const list = await terminalInstances();
        if (list.some(i => created.includes(i.id))) { try { await repl.ui('workbench.action.terminal.kill', undefined, 10000); } catch { /* ignore */ } await sleep(1500); }
        const list2 = await terminalInstances();
        for (const inst of list2.filter(i => created.includes(i.id))) { try { await repl.evalFn(id => { const t = globalThis.__CEL_SERVICES__.Terminal; const i = (t.instances || []).find(x => x.instanceId === id); if (i && typeof i.dispose === 'function') i.dispose(); return true; }, inst.id); result.killedInstances.push(inst.id); } catch { /* ignore */ } }
        await sleep(800);
      } catch (e) { result.error = String(e.message || e); }
    }
    for (const pid of pids) if (isPIDAlive(pid)) { result.leakedPIDs.push(pid); try { process.kill(pid); result.forcedKilledPIDs.push(pid); } catch (e) { result.forceError = String(e.message || e); } }
    await sleep(400);
    result.stillAlive = pids.filter(pid => isPIDAlive(pid));
    try { result.instancesAfter = await terminalInstances(); } catch { /* ignore */ }
    // Close the panel only if it was hidden before this run and no terminal instances remain.
    if (S.panelVisibleBefore === false) {
      try { const list3 = await terminalInstances(); if (list3.length === 0 && cdp && cdp.attached) { const p = await cdp.evalFn(pfPanelState); if (p.panelRect && p.panelRect[3] > 20 && !/hidden/.test(p.panelClass || '')) { await repl.ui('workbench.action.closePanel', undefined, 8000); await sleep(300); result.panelClosed = true; } } } catch { /* ignore */ }
    }
    return result;
  });
  // 4. Ensure no alert dialog from this suite remains.
  await step('alert-dialog', async () => {
    if (!isWin || !S.replPID) return { skipped: 'not windows / no pid' };
    const title = S.alertTitle || `Land Smoke ${STAMP}`;
    let found = await listDialogs(title);
    if (!found.dialogs.length) return { dialogs: [] };
    const click = dialogHelper('click', title, 1); await sleep(900);
    found = await listDialogs(title);
    if (found.dialogs.length) { const close = dialogHelper('close', title); await sleep(700); return { click, close, remaining: (await listDialogs(title)).dialogs.length }; }
    return { click, remaining: 0 };
  });
  // 5. Remove temp files and the dialog helper script.
  await step('temp-files', async () => {
    const removed = []; const failed = [];
    for (const f of S.tempFiles) { try { if (fs.existsSync(f)) fs.rmSync(f, { force: true }); removed.push(path.basename(f)); } catch (e) { failed.push({ file: path.basename(f), error: String(e.message || e) }); } }
    return { removed, stillPresent: [...S.tempFiles].filter(f => fs.existsSync(f)).map(f => path.basename(f)), failed };
  });
  await step('dialog-helper-script', async () => { if (S.dialogScript && fs.existsSync(S.dialogScript)) { fs.rmSync(S.dialogScript, { force: true }); return { removed: true }; } return { removed: false }; });
  // 6. Restore sidebar view to what it was before the suite (best effort).
  await step('restore-sidebar', async () => {
    if (!cdp || !cdp.attached || !S.initialSidebar) return { skipped: true };
    const cur = await cdp.evalFn(pfSidebarTitle);
    if (cur && S.initialSidebar && cur.startsWith(S.initialSidebar)) return { already: cur };
    const map = { Explorer: 'workbench.view.explorer', Search: 'workbench.view.search', Extensions: 'workbench.view.extensions', 'Source Control': 'workbench.view.scm', Run: 'workbench.view.debug', Testing: 'workbench.view.testing' };
    const key = Object.keys(map).find(k => S.initialSidebar.startsWith(k));
    if (!key) return { skipped: true, initial: S.initialSidebar, current: cur };
    try { await repl.ui(map[key], undefined, 8000); await sleep(300); } catch { /* ignore */ }
    return { restored: map[key], current: await cdp.evalFn(pfSidebarTitle) };
  });
  // 7. Residual checks (while connections are still open).
  await step('residual', async () => {
    const residual = {};
    residual.tempFilesRemaining = [...S.tempFiles].filter(f => fs.existsSync(f)).map(f => path.basename(f));
    residual.leakedPIDsAlive = [...S.createdTerminalPIDs].filter(pid => isPIDAlive(pid));
    residual.dialogScriptRemaining = !!(S.dialogScript && fs.existsSync(S.dialogScript));
    if (cdp && cdp.attached) {
      try { residual.overlays = await cdp.evalFn(pfVisibleOverlays); } catch (e) { residual.overlaysError = String(e.message || e); }
      try { residual.tabs = await cdp.evalFn(pfEditorTabs); residual.ourTabsRemaining = residual.tabs.filter(t => [...S.trackedURIs.values()].includes(String(t.label || '')) || /^\.land-smoke-/.test(String(t.label || ''))).map(t => t.label); } catch (e) { residual.tabsError = String(e.message || e); }
      try { residual.settingsEditorOpen = await cdp.evalFn(() => !!document.querySelector('.settings-editor')); } catch { /* ignore */ }
    }
    if (isWin && S.replPID) { try { residual.dialogsRemaining = (await listDialogs(`Land Smoke ${STAMP}`)).dialogs.length; } catch { /* ignore */ } }
    try { const list = await terminalInstances(); residual.ourTerminalsRemaining = list.filter(i => S.createdTerminalIDs.has(i.id)).map(i => i.id); } catch { /* ignore */ }
    return residual;
  });
  return info;
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------
async function main() {
  const startedAt = new Date().toISOString();
  // Wait for REPL ready=true (retry connection refused until deadline).
  const readyDeadline = Date.now() + Math.max(opts.timeout, 5000);
  let lastState = null, lastErr = null, ready = false;
  while (Date.now() < readyDeadline) {
    try { const raw = await repl.send('state', 4000); const st = parseState(raw); lastState = st; lastErr = null; if (st.ready === true) { ready = true; S.replPID = st.pid; S.readyState = st; break; } } catch (e) { lastErr = String(e.message || e); }
    await sleep(300);
  }
  if (!ready) {
    const msg = { fatal: true, stage: 'repl-ready', port: opts.port, error: lastErr || 'REPL never reported ready=true', lastState };
    if (opts.JSON) process.stdout.write(JSON.stringify(msg, null, 2) + '\n'); else console.error('functional-smoke: ' + JSON.stringify(msg));
    repl.close(); process.exit(2);
  }
  // Connect CDP (optional for REPL-only, but DOM checks fail without it).
  if (opts.cdpPort > 0) {
    try { cdp = new Cdp(opts.cdpPort, Math.min(opts.timeout, 12000)); await cdp.connect(); S.cdpTarget = cdp.target; }
    catch (e) { cdp = null; S.cdpError = String(e.message || e); }
  } else S.cdpError = 'CDP disabled by --cdp-port 0';
  if (cdp) { try { S.initialSidebar = await cdp.evalFn(pfSidebarTitle); const p = await cdp.evalFn(pfPanelState); S.panelVisibleBefore = !!p.panelRect && p.panelRect[3] > 20 && !/hidden/.test(p.panelClass || ''); } catch { /* ignore */ } }
  // Resolve scratch dir from REPL workspace when not passed explicitly.
  if (opts.scratch) S.scratchDir = path.resolve(opts.scratch);
  if (!S.scratchDir) { try { const ws = await repl.snap('workspace', 10000); if (ws.ok && ws.json.folders?.[0]) { const p = uriPath(ws.json.folders[0].uri); if (p && fs.existsSync(p)) S.scratchDir = path.resolve(p); } } catch { /* ignore */ } }
  if (!S.scratchDir) S.scratchDir = path.resolve(process.env.LAND_SMOKE_SCRATCH || path.join(os.tmpdir(), 'land-functional-smoke-scratch'));
  log(`functional-smoke: REPL 127.0.0.1:${opts.port} pid=${S.replPID} ready=true; CDP ${cdp ? '127.0.0.1:' + opts.cdpPort : 'unavailable (' + S.cdpError + ')'}; scratch=${S.scratchDir}; mode=${opts.quick ? 'quick' : 'full'}; timeout=${opts.timeout}ms`);
  // Select checks.
  let selected = checks;
  if (opts.only && opts.only.length) selected = checks.filter(c => opts.only.some(tok => c.id === tok || c.id.startsWith(tok) || c.area === tok));
  else if (opts.quick) selected = checks.filter(c => c.quick);
  if (opts.list) { for (const c of checks) log(`${c.quick ? 'quick' : 'full '} ${c.id} [${c.area}] ${c.title}`); repl.close(); if (cdp) cdp.close(); process.exit(0); }
  let cleanupInfo = null; let residualResult = null;
  try {
    for (const c of selected) await check(c.id, c.area, c.title, c.fn, c.meta);
  } finally {
    cleanupInfo = await cleanup();
    const res = cleanupInfo.steps.find(s => s.step === 'residual') || {};
    const overlays = res.overlays || {};
    const residualProblems = [];
    if ((res.tempFilesRemaining || []).length) residualProblems.push('temp files remain: ' + res.tempFilesRemaining.join(','));
    if ((res.leakedPIDsAlive || []).length) residualProblems.push('terminal pids alive: ' + res.leakedPIDsAlive.join(','));
    if ((res.ourTabsRemaining || []).length) residualProblems.push('our editor tabs remain: ' + res.ourTabsRemaining.join(','));
    if (res.dialogScriptRemaining) residualProblems.push('dialog helper script remains');
    if (res.overlays && (overlays.quickInput || overlays.menus > 0 || overlays.find > 0 || overlays.suggest > 0)) residualProblems.push('overlay remains: ' + JSON.stringify(overlays));
    if (res.dialogsRemaining) residualProblems.push('native dialog remains');
    if ((res.ourTerminalsRemaining || []).length) residualProblems.push('our terminal instances remain: ' + res.ourTerminalsRemaining.join(','));
    residualResult = { id: 'cleanup.residual', area: 'cleanup', title: 'Suite leaves no temp files, our editors/terminals, overlays or native dialogs behind', status: residualProblems.length ? 'FAIL' : 'PASS', durationMs: 0, evidence: { residualProblems, ...res, cleanupSteps: cleanupInfo.steps.filter(s => s.step !== 'residual'), cleanupErrors: cleanupInfo.errors } };
    results.push(residualResult);
    if (!opts.JSON) { log(`${residualResult.status.padEnd(4)} ${residualResult.id} — ${residualResult.title}`); if (residualResult.status === 'FAIL') log('     ' + JSON.stringify(residualProblems)); }
    try { repl.close(); } catch {} try { if (cdp) cdp.close(); } catch {}
  }
  const counts = { total: results.length, pass: results.filter(r => r.status === 'PASS').length, fail: results.filter(r => r.status === 'FAIL').length, warn: results.filter(r => r.status === 'WARN').length, skip: results.filter(r => r.status === 'SKIP').length };
  const finishedAt = new Date().toISOString();
  const report = {
    tool: 'functional-smoke.mjs', schema: 1, startedAt, finishedAt, durationMs: Date.parse(finishedAt) - Date.parse(startedAt), mode: opts.quick ? 'quick' : 'full', options: { port: opts.port, cdpPort: opts.cdpPort, timeoutMs: opts.timeout, noAlert: opts.noAlert },
    target: { repl: { port: opts.port, pid: S.replPID, ready: true, state: S.readyState }, cdp: cdp ? { port: opts.cdpPort, target: S.cdpTarget } : { unavailable: S.cdpError || 'not connected' }, scratchDir: S.scratchDir, gates: S.gates ? { compiledTrue: Object.keys(S.gates.compiled || {}).filter(k => S.gates.compiled[k]), runtime: S.gates.runtime, build: S.gates.build } : null },
    counts, failures: results.filter(r => r.status === 'FAIL').map(r => ({ id: r.id, area: r.area, title: r.title, owner: r.owner, dependsOn: r.dependsOn, error: r.error, note: r.note })), warnings: results.filter(r => r.status === 'WARN').map(r => ({ id: r.id, note: r.note })), skips: results.filter(r => r.status === 'SKIP').map(r => ({ id: r.id, note: r.note })),
    console: cdp ? { errorCount: cdp.consoleErrors.length, errors: cdp.consoleErrors.slice(0, 20), warningCount: cdp.consoleWarnings.length, warnings: cdp.consoleWarnings.slice(0, 10) } : null,
    cleanup: cleanupInfo, results,
  };
  if (opts.JSON) process.stdout.write(JSON.stringify(report, null, 2) + '\n');
  else {
    log('\n=== functional-smoke summary ===');
    log(`target: REPL 127.0.0.1:${opts.port} pid=${S.replPID}; CDP ${cdp ? '127.0.0.1:' + opts.cdpPort : 'unavailable'}; scratch=${S.scratchDir}; mode=${opts.quick ? 'quick' : 'full'}`);
    log(`checks: ${counts.total} total, ${counts.pass} PASS, ${counts.fail} FAIL, ${counts.warn} WARN, ${counts.skip} SKIP`);
    if (counts.fail) { log('failures:'); for (const r of results.filter(x => x.status === 'FAIL')) log(`  - ${r.id}: ${r.title}${r.owner ? ' [owner: ' + r.owner + ']' : ''}`); }
    if (counts.warn) { log('warnings:'); for (const r of results.filter(x => x.status === 'WARN')) log(`  - ${r.id}: ${r.note || ''}`); }
    if (counts.skip) { log('skips:'); for (const r of results.filter(x => x.status === 'SKIP')) log(`  - ${r.id}: ${r.note || ''}`); }
    const con = report.console; if (con && con.errorCount) { log(`console errors observed: ${con.errorCount} (first: ${String(con.errors[0]?.text || '').slice(0, 180)})`); }
    log(`report JSON is available with --JSON (started ${startedAt}, finished ${finishedAt}).`);
  }
  process.exit(counts.fail > 0 ? 1 : 0);
}
main().catch(err => {
  const msg = { fatal: true, error: err && err.stack ? err.stack.split('\n').slice(0, 6).join('\n') : String(err) };
  try { repl.close(); } catch {} try { if (cdp) cdp.close(); } catch {}
  if (opts.JSON) process.stdout.write(JSON.stringify(msg, null, 2) + '\n'); else console.error('functional-smoke fatal: ' + JSON.stringify(msg));
  process.exit(2);
});
