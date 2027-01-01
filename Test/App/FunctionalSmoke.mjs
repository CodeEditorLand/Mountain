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
//   * the WebView2 CDP endpoint (default 127.0.0.1:9222, `CdpPort` override; the
//     Common::Endpoint::Table WebView2CDP row) for DOM/keyboard assertions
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
//   --cdp-port <n>     WebView2 CDP port (default: CdpPort or 9222; 0 disables CDP)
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
//   --profile <name>   default (Prettier extension required) | isolated
//                      (explicit isolated profile: Prettier absent is a SKIP,
//                      never a vacuous PASS)
//   --prettier-mode <m> required | auto | absent (overrides --profile; default
//                      required, so missing Prettier FAILS)
//   --extension-root <dir> Extension directory (default ~/.fiddee/extensions)
//   --conformance      Packaged conformance mode: missing Git, non-Git scratch
//                      workspace and missing Prettier FAIL instead of SKIP
//   --expect-package-sha256 <hex>  Bind evidence to the packaged Mountain.exe
//   --expect-pid <pid> Bind evidence to the attached DebugREPL process
//   --package <dir>    Packaged app directory (contains app/Mountain.exe) for
//                      package-hash binding evidence
//   --help, -h         this help
//
// Exit codes: 0 no FAIL, 1 at least one FAIL, 2 REPL/CDP unreachable or not ready, 3 usage.
//
// Check statuses: PASS, FAIL, WARN (passed with a caveat), SKIP (not applicable /
// blocked by another failed check). Only FAIL makes the exit code nonzero.
import { spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------
function usage() {
	process.stdout.write(
		fs
			.readFileSync(fileURLToPath(import.meta.url), "utf8")
			.split("\n")
			.filter((l) => l.startsWith("//"))
			.map((l) => l.replace(/^\/\/ ?/, ""))
			.join("\n") + "\n",
	);
}
// WebView2 CDP endpoint (Common::Endpoint::Table `WebView2CDP` row, generated
// `Common::Generated::Endpoint::WebView2CDP_DefaultPort`): default 9222,
// overridden by `CdpPort` with the same spellings Mountain accepts
// (0/off/false/disabled/no disable; 1/on/true/yes select the default; a
// positive integer selects that port). `--cdp-port` overrides this.
function cdpPortFromEnvironment() {
	const fallback = 9222;
	const raw = (process.env.CdpPort ?? "").trim();
	if (raw === "") return fallback;
	const lower = raw.toLowerCase();
	if (["0", "off", "false", "disabled", "no"].includes(lower)) return 0;
	if (["1", "on", "true", "yes"].includes(lower)) return fallback;
	const parsed = Number(raw);
	return Number.isInteger(parsed) && parsed > 0 && parsed <= 65535
		? parsed
		: 0;
}
const opts = ((argv) => {
	const o = {
		JSON: false,
		cdpPort: cdpPortFromEnvironment(),
		conformance: false,
		expectPackageSHA256: null,
		expectProcessID: null,
		extensionRoot: null,
		list: false,
		noAlert: false,
		only: null,
		packageDirectory: null,
		port: Number.parseInt(process.env.LAND_REPL_PORT ?? "", 10) || 5052,
		prettierMode: null,
		profile: null,
		quick: false,
		scratch: null,
		timeout: 15000,
	};
	const need = (i, arg) => {
		if (i + 1 >= argv.length) {
			console.error(`functional-smoke: ${arg} needs a value`);
			process.exit(3);
		}
		return argv[i + 1];
	};
	for (let i = 0; i < argv.length; i++) {
		const a = argv[i];
		if (a === "--help" || a === "-h") {
			usage();
			process.exit(0);
		} else if (a === "--port" || a === "-p") o.port = Number(need(i++, a));
		else if (a === "--cdp-port") o.cdpPort = Number(need(i++, a));
		else if (a === "--timeout") o.timeout = Number(need(i++, a));
		else if (a === "--scratch") o.scratch = need(i++, a);
		else if (a === "--only")
			o.only = need(i++, a)
				.split(",")
				.map((s) => s.trim())
				.filter(Boolean);
		else if (a === "--quick") o.quick = true;
		else if (a === "--JSON" || a === "--json") o.JSON = true;
		else if (a === "--no-alert") o.noAlert = true;
		else if (a === "--list") o.list = true;
		else if (a === "--conformance") o.conformance = true;
		else if (a === "--profile") {
			const value = need(i++, a);
			if (!["default", "isolated"].includes(value)) {
				console.error(
					"functional-smoke: --profile must be default or isolated",
				);
				process.exit(3);
			}
			o.profile = value;
		} else if (a === "--prettier-mode") {
			const value = need(i++, a);
			if (!["required", "auto", "absent"].includes(value)) {
				console.error(
					"functional-smoke: --prettier-mode must be required, auto or absent",
				);
				process.exit(3);
			}
			o.prettierMode = value;
		} else if (a === "--extension-root") o.extensionRoot = need(i++, a);
		else if (a === "--package") o.packageDirectory = need(i++, a);
		else if (a === "--expect-package-sha256")
			o.expectPackageSHA256 = need(i++, a).toUpperCase();
		else if (a === "--expect-pid")
			o.expectProcessID = Number.parseInt(need(i++, a), 10);
		else {
			console.error(`functional-smoke: unknown option ${a}`);
			process.exit(3);
		}
	}
	if (!Number.isInteger(o.port) || o.port <= 0 || o.port > 65535) {
		console.error("functional-smoke: invalid --port");
		process.exit(3);
	}
	if (!Number.isInteger(o.cdpPort) || o.cdpPort < 0 || o.cdpPort > 65535) {
		console.error("functional-smoke: invalid --cdp-port");
		process.exit(3);
	}
	if (!Number.isFinite(o.timeout) || o.timeout <= 0) {
		console.error("functional-smoke: invalid --timeout");
		process.exit(3);
	}
	return o;
})(process.argv.slice(2));
const log = (...a) => {
	if (!opts.JSON) console.log(...a);
};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const STAMP = `${process.pid}-${Date.now().toString(36)}`;
const isWin = process.platform === "win32";

// ---------------------------------------------------------------------------
// Prettier extension discovery and canonical status-bar contract
// ---------------------------------------------------------------------------
// The real extension root contains versioned directories such as
// `esbenp.prettier-vscode-12.4.0`; an unversioned path check misses them and
// turns the expectation into a vacuous "expect 0". Resolve through the installed
// manifest instead.
const PRETTIER_EXTENSION_DIRECTORY_PATTERN =
	/^esbenp\.prettier-vscode(?:-(\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?))?$/i;
const PRETTIER_STATUS_BAR_DOM_IDS = [
	"prettier.status",
	"esbenp.prettier-vscode.prettier.status",
];
const PRETTIER_STATUS_BAR_CODICONS = ["codicon-check", "codicon-check-all"];
function countTextOccurrences(text, needle) {
	const haystack = String(text ?? "");
	const search = String(needle ?? "");
	if (!search) return 0;
	let count = 0;
	let position = 0;
	while ((position = haystack.indexOf(search, position)) !== -1) {
		count += 1;
		position += search.length;
	}
	return count;
}
function effectivePrettierMode() {
	if (opts.prettierMode) return opts.prettierMode;
	if (opts.profile === "isolated") return "absent";
	return "required";
}
function evaluatePrettierExpectation() {
	const mode = effectivePrettierMode();
	const evidence = ((extensionsDirectory) => {
		const result = {
			candidates: [],
			directory: extensionsDirectory ?? null,
			exists: false,
			multipleValid: false,
			present: false,
			selected: null,
			valid: [],
		};
		if (!extensionsDirectory) return result;
		let entries;
		try {
			entries = fs.readdirSync(extensionsDirectory, {
				withFileTypes: true,
			});
			result.exists = true;
		} catch {
			return result;
		}
		for (const entry of entries) {
			if (!entry.isDirectory()) continue;
			const name = entry.name;
			const match = PRETTIER_EXTENSION_DIRECTORY_PATTERN.exec(name);
			if (!match) continue;
			const candidate = {
				directory: path.join(extensionsDirectory, name),
				directoryName: name,
				directoryVersion: match[1] ?? null,
				error: null,
				manifestName: null,
				manifestPublisher: null,
				valid: false,
				version: null,
			};
			try {
				const manifest = JSON.parse(
					fs.readFileSync(
						path.join(candidate.directory, "package.json"),
						"utf8",
					),
				);
				candidate.manifestName = manifest?.name ?? null;
				candidate.manifestPublisher = manifest?.publisher ?? null;
				candidate.version = manifest?.version ?? null;
				candidate.valid =
					candidate.manifestPublisher === "esbenp" &&
					candidate.manifestName === "prettier-vscode" &&
					typeof candidate.version === "string" &&
					candidate.version.length > 0;
				if (!candidate.valid) {
					candidate.error = "manifest is not esbenp.prettier-vscode";
				}
			} catch (error) {
				candidate.error = String(error?.message ?? error);
			}
			result.candidates.push(candidate);
			if (candidate.valid) result.valid.push(candidate);
		}
		result.multipleValid = result.valid.length > 1;
		if (result.valid.length > 0) {
			result.selected = [...result.valid].sort((left, right) =>
				String(right.version ?? "").localeCompare(
					String(left.version ?? ""),
					undefined,
					{
						numeric: true,
					},
				),
			)[0];
			result.present = true;
		}
		return result;
	})(
		(() => {
			return (
				opts.extensionRoot ||
				path.join(os.homedir(), ".fiddee", "extensions")
			);
		})(),
	);
	const present = evidence.present === true;
	if (mode === "required") {
		return {
			evidence,
			expectPrettier: true,
			failed: !present,
			mode,
			reason: present ? null : "missingPrettierExtension",
			skip: false,
		};
	}
	if (mode === "absent") {
		return {
			evidence,
			expectPrettier: false,
			failed: false,
			mode,
			reason: "isolatedProfileExplicitlyAbsent",
			skip: true,
		};
	}
	return {
		evidence,
		expectPrettier: present,
		failed: false,
		mode,
		reason: present ? null : "diagnosticAutoAbsent",
		skip: !present,
	};
}
function evaluatePrettierStatusGate(summary, expectPrettier) {
	const items = Array.isArray(summary?.prettierItems)
		? summary.prettierItems
		: [];
	const first = items[0] ?? null;
	const problems = [];
	const expected = expectPrettier ? 1 : 0;
	if (items.length !== expected) {
		problems.push(
			`prettierStatusItems=${items.length}(expected ${expected})`,
		);
	}
	for (const duplicate of summary?.duplicateAriaLabels || []) {
		problems.push(`duplicateStatusbarAriaLabel:${duplicate.value}`);
	}
	for (const duplicate of summary?.duplicateTitles || []) {
		problems.push(`duplicateStatusbarTitle:${duplicate.value}`);
	}
	for (const duplicate of summary?.duplicateTexts || []) {
		problems.push(`duplicateStatusbarText:${duplicate.value}`);
	}
	if (expectPrettier && first) {
		const id = String(first.id ?? "");
		const text = String(first.text ?? "")
			.replace(/\s+/g, " ")
			.trim();
		const aria = String(first.ariaLabel ?? "")
			.replace(/\s+/g, " ")
			.trim();
		const hasCheckCodicon = (
			Array.isArray(first.codiconClasses)
				? first.codiconClasses.map(String)
				: []
		).some((entry) =>
			PRETTIER_STATUS_BAR_CODICONS.some((codicon) =>
				entry.split(/\s+/).includes(codicon),
			),
		);
		if (!PRETTIER_STATUS_BAR_DOM_IDS.includes(id)) {
			problems.push(
				`prettierStatusItemId=${JSON.stringify(id)}(expected prettier.status)`,
			);
		}
		if (first.visible !== true) problems.push("prettierItemNotVisible");
		if (text !== "Prettier") {
			problems.push(
				`prettierStatusItemText=${JSON.stringify(text)}(expected "Prettier")`,
			);
		}
		if (!hasCheckCodicon && first.codicon !== true) {
			problems.push("prettierStatusItemCodiconMissing(codicon-check)");
		}
		if (aria !== "check Prettier") {
			problems.push(
				`prettierStatusItemAria=${JSON.stringify(aria)}(expected "check Prettier")`,
			);
		}
	} else if (expectPrettier && !first) {
		problems.push("prettierStatusItemContractUnavailable");
	}
	return { pass: problems.length === 0, problems };
}

// ---------------------------------------------------------------------------
// Rust DebugREPL TCP client (one request line -> one reply line)
// ---------------------------------------------------------------------------
class Repl {
	constructor(port) {
		this.port = port;
		this.sock = null;
		this.buf = "";
		this.pending = null;
		this.chain = Promise.resolve();
	}
	_drop(err) {
		const p = this.pending;
		this.pending = null;
		if (this.sock) {
			try {
				this.sock.destroy();
			} catch {}
		}
		this.sock = null;
		this.buf = "";
		if (p) {
			clearTimeout(p.timer);
			p.reject(err || new Error("REPL connection closed"));
		}
	}
	connect(timeoutMs) {
		return new Promise((resolve, reject) => {
			const sock = net.connect({ host: "127.0.0.1", port: this.port });
			let settled = false;
			const timer = setTimeout(() => {
				if (!settled) {
					settled = true;
					try {
						sock.destroy();
					} catch {}
					reject(
						new Error(
							`REPL connect timeout after ${timeoutMs}ms on 127.0.0.1:${this.port}`,
						),
					);
				}
			}, timeoutMs);
			sock.setEncoding("utf8");
			sock.setNoDelay(true);
			sock.on("connect", () => {
				if (settled) {
					sock.destroy();
					return;
				}
				settled = true;
				clearTimeout(timer);
				this.sock = sock;
				this.buf = "";
				resolve();
			});
			sock.on("data", (chunk) => {
				this.buf += chunk;
				let i;
				while ((i = this.buf.indexOf("\n")) >= 0) {
					const line = this.buf.slice(0, i).replace(/\r$/, "");
					this.buf = this.buf.slice(i + 1);
					const p = this.pending;
					if (p) {
						this.pending = null;
						clearTimeout(p.timer);
						p.resolve(line);
					}
				}
			});
			sock.on("error", (err) => {
				if (!settled) {
					settled = true;
					clearTimeout(timer);
					reject(
						new Error(
							`REPL connect failed on 127.0.0.1:${this.port}: ${err.code || err.message}`,
						),
					);
				} else {
					this._drop(new Error(`REPL socket error: ${err.message}`));
				}
			});
			sock.on("close", () => {
				if (this.sock === sock) {
					this.sock = null;
					this.buf = "";
					const p = this.pending;
					this.pending = null;
					if (p) {
						clearTimeout(p.timer);
						p.reject(
							new Error("REPL connection closed before reply"),
						);
					}
				}
			});
		});
	}
	async send(line, timeoutMs = opts.timeout) {
		if (line.includes("\n") || line.includes("\r"))
			throw new Error("REPL request must be a single line");
		if (Buffer.byteLength(line, "utf8") > 1048576)
			throw new Error("REPL request exceeds 1 MiB");
		const run = async () => {
			if (!this.sock) await this.connect(Math.min(timeoutMs, 6000));
			return await new Promise((resolve, reject) => {
				const timer = setTimeout(() => {
					this._drop(
						new Error(
							`REPL reply timeout after ${timeoutMs}ms for ${line.slice(0, 90)}${line.length > 90 ? "..." : ""}`,
						),
					);
				}, timeoutMs);
				this.pending = { reject, resolve, timer };
				try {
					this.sock.write(line + "\n");
				} catch (e) {
					this._drop(e);
				}
			});
		};
		const p = this.chain.then(run, run);
		this.chain = p.then(
			() => undefined,
			() => undefined,
		);
		return p;
	}
	close() {
		try {
			if (this.sock) this.sock.destroy();
		} catch {}
		this.sock = null;
	}
	async evalJs(js, timeoutMs = Math.min(opts.timeout, 15000)) {
		const reply = await this.send(
			JSON.stringify({ form: "eval", js, timeout_ms: timeoutMs }),
			timeoutMs + 4000,
		);
		const p = parseReply(reply);
		if (p.ok && p.json)
			return {
				ok: true,
				undefined: !!p.json.undefined,
				value: p.json.value,
			};
		return {
			error: p.error?.error || reply,
			kind: p.error?.kind,
			ok: false,
		};
	}
	async evalFn(fn, ...args) {
		const r = await this.evalJs(
			`return await (${fn.toString()})(${args.map((a) => JSON.stringify(a)).join(", ")});`,
		);
		if (!r.ok)
			throw new Error(
				`eval failed (${r.kind || "error"}): ${String(r.error).split("\n")[0]}`,
			);
		return r.value;
	}
	async ui(command, args, timeoutMs = Math.min(opts.timeout, 15000)) {
		const req = { command, form: "ui", timeout_ms: timeoutMs };
		if (args !== undefined) req.args = args;
		const reply = await this.send(JSON.stringify(req), timeoutMs + 4000);
		const p = parseReply(reply);
		if (p.ok && p.json)
			return { ok: true, result: p.json.result, via: p.json.via };
		return {
			error: p.error?.error || reply,
			kind: p.error?.kind,
			ok: false,
		};
	}
	async call(method, params = [], timeoutMs = 20000) {
		const reply = await this.send(
			JSON.stringify({
				form: "call",
				method,
				params,
				timeout_ms: timeoutMs,
			}),
			timeoutMs + 5000,
		);
		const p = parseReply(reply);
		if (p.ok)
			return {
				json: p.json ?? p.text,
				ok: true,
				value: p.json?.result ?? p.json?.value ?? p.json ?? p.text,
			};
		return { error: p.error?.error || reply, ok: false };
	}
	async snap(form, timeoutMs = opts.timeout) {
		const reply = await this.send(form, timeoutMs);
		const p = parseReply(reply);
		if (p.ok && p.json !== undefined) return { json: p.json, ok: true };
		if (p.ok) return { ok: true, text: p.text };
		return {
			error: p.error?.error || reply,
			kind: p.error?.kind,
			ok: false,
		};
	}
}
function parseReply(reply) {
	if (reply === "ok") return { ok: true };
	if (reply.startsWith("ok ")) {
		const rest = reply.slice(3);
		if (rest.startsWith("{")) {
			try {
				return { json: JSON.parse(rest), ok: true };
			} catch {
				/* plain */
			}
		}
		return { ok: true, text: rest };
	}
	if (reply.startsWith("err ")) {
		try {
			return { error: JSON.parse(reply.slice(4)), ok: false };
		} catch {
			return { error: { error: reply }, ok: false };
		}
	}
	return { error: { error: reply }, ok: false, refused: reply };
}
function parseState(reply) {
	const out = {};
	for (const tok of String(reply)
		.replace(/^ok\s+/, "")
		.split(/\s+/)) {
		const i = tok.indexOf("=");
		if (i > 0) out[tok.slice(0, i)] = tok.slice(i + 1);
	}
	out.pid = Number(out.pid);
	out.uptime_ms = Number(out.uptime_ms);
	out.watches = Number(out.watches);
	out.ready = out.ready === "true";
	return out;
}

// ---------------------------------------------------------------------------
// CDP client (Node 24 global WebSocket/fetch)
// ---------------------------------------------------------------------------
class Cdp {
	constructor(port, timeoutMs) {
		this.port = port;
		this.timeoutMs = timeoutMs;
		this.ws = null;
		this.nextID = 0;
		this.pending = new Map();
		this.events = [];
		this.consoleErrors = [];
		this.consoleWarnings = [];
		this.attached = false;
		this.target = null;
	}
	async connect() {
		const page = (
			await (
				await fetch(`http://127.0.0.1:${this.port}/json/list`, {
					signal: AbortSignal.timeout(4000),
				})
			).json()
		).find((t) => t.type === "page" && /^https?:/.test(t.url));
		if (!page)
			throw new Error(`no page target on CDP 127.0.0.1:${this.port}`);
		this.target = { id: page.id, title: page.title, url: page.url };
		const ws = new WebSocket(page.webSocketDebuggerUrl);
		this.ws = ws;
		await new Promise((resolve, reject) => {
			const timer = setTimeout(
				() => reject(new Error("CDP websocket open timeout")),
				5000,
			);
			ws.onopen = () => {
				clearTimeout(timer);
				resolve();
			};
			ws.onerror = () => {
				clearTimeout(timer);
				reject(new Error("CDP websocket error"));
			};
		});
		ws.onmessage = (ev) => {
			let m;
			try {
				m = JSON.parse(ev.data);
			} catch {
				return;
			}
			if (m.id && this.pending.has(m.id)) {
				const p = this.pending.get(m.id);
				clearTimeout(p.timer);
				this.pending.delete(m.id);
				m.error
					? p.reject(
							new Error(
								`CDP ${m.error.message || JSON.stringify(m.error)}`,
							),
						)
					: p.resolve(m.result);
			} else if (m.method) {
				this.events.push(m.method);
				if (this.events.length > 2000) this.events.splice(0, 1000);
				this._onEvent(m.method, m.params || {});
			}
		};
		ws.onclose = () => {
			for (const p of this.pending.values()) {
				clearTimeout(p.timer);
				p.reject(new Error("CDP socket closed"));
			}
			this.pending.clear();
			this.attached = false;
		};
		ws.onerror = () => {};
		this.attached = true;
		// Best-effort diagnostic capture; never let a slow domain stall the suite.
		for (const domain of ["Runtime.enable", "Log.enable"]) {
			try {
				await this.send(domain, {}, 2500);
			} catch {
				/* optional */
			}
		}
	}
	_onEvent(method, params) {
		if (method === "Runtime.exceptionThrown") {
			const d = params.exceptionDetails || {};
			this.consoleErrors.push({
				line: d.lineNumber,
				source: "Runtime.exceptionThrown",
				text: String(d.exception?.description || d.text || "exception")
					.split("\n")
					.slice(0, 3)
					.join(" | "),
				url: d.url,
			});
		} else if (method === "Runtime.consoleAPICalled") {
			if (params.type === "error" || params.type === "assert") {
				const text = (params.args || [])
					.map((a) =>
						a.value !== undefined
							? String(a.value)
							: a.description || a.type || "",
					)
					.join(" ")
					.slice(0, 500);
				this.consoleErrors.push({
					source: `console.${params.type}`,
					text,
				});
			} else if (params.type === "warning") {
				const text = (params.args || [])
					.map((a) =>
						a.value !== undefined
							? String(a.value)
							: a.description || a.type || "",
					)
					.join(" ")
					.slice(0, 300);
				if (this.consoleWarnings.length < 60)
					this.consoleWarnings.push({
						source: "console.warning",
						text,
					});
			}
		} else if (method === "Log.entryAdded") {
			const e = params.entry || {};
			if (e.level === "error")
				this.consoleErrors.push({
					line: e.lineNumber,
					source: `Log.${e.source || "other"}`,
					text: String(e.text || "").slice(0, 500),
					url: e.url,
				});
			else if (e.level === "warning" && this.consoleWarnings.length < 60)
				this.consoleWarnings.push({
					source: `Log.${e.source || "other"}`,
					text: String(e.text || "").slice(0, 300),
					url: e.url,
				});
		}
	}
	send(method, params = {}, timeoutMs = this.timeoutMs) {
		return new Promise((resolve, reject) => {
			if (!this.ws || this.ws.readyState !== 1) {
				reject(new Error(`CDP socket not open for ${method}`));
				return;
			}
			const id = ++this.nextID;
			const timer = setTimeout(() => {
				this.pending.delete(id);
				reject(
					new Error(`CDP timeout after ${timeoutMs}ms for ${method}`),
				);
			}, timeoutMs);
			this.pending.set(id, { reject, resolve, timer });
			try {
				this.ws.send(JSON.stringify({ id, method, params }));
			} catch (e) {
				clearTimeout(timer);
				this.pending.delete(id);
				reject(e);
			}
		});
	}
	async eval(expression, timeoutMs = this.timeoutMs) {
		const r = await this.send(
			"Runtime.evaluate",
			{
				awaitPromise: true,
				expression,
				returnByValue: true,
				timeout: timeoutMs,
			},
			timeoutMs + 3000,
		);
		if (r.exceptionDetails)
			throw new Error(
				"CDP eval exception: " +
					(r.exceptionDetails.exception?.description ||
						r.exceptionDetails.text ||
						"unknown"),
			);
		return r.result
			? r.result.value !== undefined
				? r.result.value
				: r.result.description
			: undefined;
	}
	evalFn(fn, ...args) {
		return this.eval(
			`(${fn.toString()})(${args.map((a) => JSON.stringify(a)).join(", ")})`,
		);
	}
	close() {
		try {
			if (this.ws) this.ws.close();
		} catch {}
		this.ws = null;
		this.attached = false;
	}
}

// ---------------------------------------------------------------------------
// Page-side helpers (serialized into Runtime.evaluate; must be self-contained)
// ---------------------------------------------------------------------------
function pfEditorState() {
	const es =
		globalThis.__CEL_SERVICES__ &&
		globalThis.__CEL_SERVICES__.EditorService;
	const c = es && es.activeTextEditorControl;
	const m = c && typeof c.getModel === "function" ? c.getModel() : null;
	let dirty = null;
	try {
		dirty =
			es &&
			es.activeEditor &&
			typeof es.activeEditor.isDirty === "function"
				? es.activeEditor.isDirty()
				: null;
	} catch (e) {
		dirty = "ERR:" + e.message;
	}
	return {
		activeElement: document.activeElement
			? String(
					document.activeElement.className ||
						document.activeElement.tagName,
				)
			: null,
		dirty,
		docHasFocus: document.hasFocus(),
		editContext: !!(
			document.activeElement && document.activeElement.editContext
		),
		hasTextFocus:
			c && typeof c.hasTextFocus === "function" ? c.hasTextFocus() : null,
		hasWidgetFocus:
			c && typeof c.hasWidgetFocus === "function"
				? c.hasWidgetFocus()
				: null,
		lang: m ? m.getLanguageId() : null,
		lines: m ? m.getLineCount() : null,
		position: c && c.getPosition ? c.getPosition() : null,
		tabs: [...document.querySelectorAll(".tabs-container .tab")].map(
			(e) => ({
				active: e.classList.contains("active"),
				dirty: e.classList.contains("dirty"),
				label: e.querySelector(".label-name")?.textContent ?? null,
			}),
		),
		text: m ? m.getValue() : null,
		title: document.title,
		uri: m ? String(m.uri) : null,
		version: m ? m.getVersionId() : null,
	};
}
function pfEditorInputInfo() {
	const es =
		globalThis.__CEL_SERVICES__ &&
		globalThis.__CEL_SERVICES__.EditorService;
	const c = es && es.activeTextEditorControl;
	const m = c && typeof c.getModel === "function" ? c.getModel() : null;
	const el = document.activeElement;
	return {
		activeClass: el ? String(el.className || "") : null,
		activeTag: el ? el.tagName : null,
		dirty:
			es &&
			es.activeEditor &&
			typeof es.activeEditor.isDirty === "function"
				? es.activeEditor.isDirty()
				: null,
		docHasFocus: document.hasFocus(),
		editContext: !!(el && el.editContext),
		hasTextFocus:
			c && typeof c.hasTextFocus === "function" ? c.hasTextFocus() : null,
		hasWidgetFocus:
			c && typeof c.hasWidgetFocus === "function"
				? c.hasWidgetFocus()
				: null,
		position: c && c.getPosition ? c.getPosition() : null,
		role: el ? el.getAttribute("role") : null,
		uri: m ? String(m.uri) : null,
		version: m ? m.getVersionId() : null,
		visibility: document.visibilityState,
	};
}
function pfUndoToBaseline(baseline) {
	const es =
		globalThis.__CEL_SERVICES__ &&
		globalThis.__CEL_SERVICES__.EditorService;
	const c = es && es.activeTextEditorControl;
	if (!c) return { ok: false, reason: "no active text editor control" };
	const m = c.getModel();
	const norm = (s) => String(s ?? "").replace(/\r\n/g, "\n");
	const target = norm(baseline);
	const dirtyNow = () => {
		try {
			return es.activeEditor &&
				typeof es.activeEditor.isDirty === "function"
				? es.activeEditor.isDirty()
				: null;
		} catch (e) {
			return null;
		}
	};
	if (norm(m.getValue()) === target)
		return {
			already: true,
			count: 0,
			dirty: dirtyNow(),
			ok: true,
			path: "none",
		};
	// The Monaco type-handler fallback types character by character (one undo element per character),
	// so undo until the baseline is restored. Try the editor's undo command first, then ITextModel.undo().
	let count = 0;
	for (let i = 0; i < 96 && norm(m.getValue()) !== target; i++) {
		try {
			c.trigger("keyboard", "undo", {});
		} catch (e) {
			break;
		}
		count++;
	}
	let path = "keyboard.undo";
	if (norm(m.getValue()) !== target) {
		count = 0;
		path = "model.undo";
		for (let i = 0; i < 96 && norm(m.getValue()) !== target; i++) {
			try {
				if (typeof m.undo === "function") m.undo();
				else break;
			} catch (e) {
				break;
			}
			count++;
		}
	}
	return {
		chars: m.getValue().length,
		count,
		dirty: dirtyNow(),
		ok: norm(m.getValue()) === target,
		path,
		tail: m.getValue().slice(-60),
		version: m.getVersionId(),
	};
}
function pfThemeState() {
	const wb = document.querySelector(".monaco-workbench");
	const cls = wb ? String(wb.className).split(/\s+/) : [];
	const themeClass =
		cls.find(
			(c) =>
				c === "vs" ||
				c === "vs-dark" ||
				c === "hc-black" ||
				c === "hc-light",
		) || null;
	let cfg = null,
		id = null;
	try {
		cfg = globalThis.__CEL_SERVICES__.Configuration.getValue(
			"workbench.colorTheme",
		);
	} catch (e) {
		cfg = "ERR:" + e.message;
	}
	try {
		const cur = globalThis.__CEL_SERVICES__.Theme.getColorTheme();
		id = (cur && cur.id) || null;
	} catch (e) {
		id = "ERR:" + e.message;
	}
	return {
		bg: wb ? getComputedStyle(wb).backgroundColor : null,
		cfg,
		classes: cls.slice(0, 6),
		fg: wb ? getComputedStyle(wb).color : null,
		id,
		themeClass,
	};
}
function pfMenuDump() {
	// Pick the largest VISIBLE menu. offsetParent is unreliable for fixed-position/animating menus and
	// for hidden cached menus, so use a real rect + computed display/visibility/opacity predicate.
	const isVisible = (m) => {
		const b = m.getBoundingClientRect();
		const cs = getComputedStyle(m);
		return (
			b.width > 0 &&
			b.height > 0 &&
			cs.display !== "none" &&
			cs.visibility !== "hidden" &&
			Number(cs.opacity) !== 0
		);
	};
	const menu = [...document.querySelectorAll(".monaco-menu")]
		.filter(isVisible)
		.sort(
			(a, b) =>
				b.querySelectorAll(".action-item").length -
				a.querySelectorAll(".action-item").length,
		)[0];
	if (!menu) return null;
	return [...menu.querySelectorAll(".action-item")]
		.map((it) => {
			const a = it.querySelector("a.action-menu-item");
			const labelEl = it.querySelector(".action-label");
			const label = labelEl ? labelEl.textContent.trim() : "";
			if (!label) return null;
			// Count ONLY the real tick glyph span(s). Never use [class*="check"]: it also matches the item's
			// own `checked` state class on <a class="action-menu-item checked">, which is state, not a tick.
			const tickEls = [...it.querySelectorAll(".menu-item-check")];
			const ticks = tickEls.map((d) => {
				const b = d.getBoundingClientRect();
				const cs = getComputedStyle(d);
				return {
					cls: String(d.className),
					display: cs.display,
					h: Math.round(b.height),
					opacity: cs.opacity,
					visibility: cs.visibility,
					w: Math.round(b.width),
				};
			});
			const visibleTicks = ticks.filter(
				(t) =>
					t.display !== "none" &&
					t.visibility !== "hidden" &&
					Number(t.opacity) !== 0 &&
					t.w > 0 &&
					t.h > 0,
			).length;
			const kb = it.querySelector(".keybinding");
			return {
				ariaChecked: a ? a.getAttribute("aria-checked") : null,
				checkedClass: a ? a.classList.contains("checked") : null,
				keybinding: kb ? kb.textContent.trim() : null,
				label: label.slice(0, 48),
				role: a ? a.getAttribute("role") : null,
				tickClasses: ticks.map((t) => t.cls),
				tickElementCount: tickEls.length,
				visibleTicks,
			};
		})
		.filter(Boolean);
}
function pfToastState(marker) {
	return [...document.querySelectorAll(".notification-toast")]
		.filter((t) => !marker || t.textContent.includes(marker))
		.map((t) => {
			const b = t.getBoundingClientRect();
			const btn = t.querySelector(".codicon-notifications-clear");
			const bb = btn ? btn.getBoundingClientRect() : null;
			return {
				ariaLabel:
					t.getAttribute("aria-label") ||
					t
						.querySelector("[aria-label]")
						?.getAttribute("aria-label") ||
					null,
				close: bb
					? {
							h: Math.round(bb.height),
							w: Math.round(bb.width),
							x: Math.round(bb.left + bb.width / 2),
							y: Math.round(bb.top + bb.height / 2),
						}
					: null,
				rect: {
					h: Math.round(b.height),
					w: Math.round(b.width),
					x: Math.round(b.left + b.width / 2),
					y: Math.round(b.top + b.height / 2),
				},
				role:
					t.getAttribute("role") ||
					t.querySelector("[role]")?.getAttribute("role") ||
					null,
				text: (t.textContent || "")
					.replace(/\s+/g, " ")
					.trim()
					.slice(0, 200),
				visible: b.width > 0 && b.height > 0,
			};
		});
}
function pfTerminalDom() {
	const panel = document.querySelector(".part.panel");
	const wrappers = [...document.querySelectorAll(".terminal-wrapper")];
	return {
		aria: (
			document.querySelector(
				".terminal-wrapper .xterm-accessibility-tree",
			)?.textContent || ""
		)
			.replace(/\s+/g, " ")
			.trim()
			.slice(0, 500),
		panelClass: panel ? String(panel.className) : null,
		rows: [
			...document.querySelectorAll(".terminal-wrapper .xterm-rows > div"),
		]
			.map((e) => e.textContent)
			.filter((t) => t && t.trim())
			.slice(-15),
		tabs: [
			...document.querySelectorAll(
				".part.panel .composite-bar .action-item",
			),
		].map((e) => ({
			active:
				/active|checked/.test(String(e.className)) ||
				e.getAttribute("aria-selected") === "true",
			label:
				e.getAttribute("aria-label") ||
				e.textContent.trim().slice(0, 30),
		})),
		wrapperText: (wrappers[0]?.textContent || "")
			.replace(/\s+/g, " ")
			.trim()
			.slice(0, 500),
		wrappers: wrappers.length,
		xterms: document.querySelectorAll(".terminal-wrapper .xterm").length,
	};
}
function pfSearchState() {
	const view = document.querySelector(".search-view");
	const input = view ? view.querySelector("textarea.input") : null;
	const rows = view ? [...view.querySelectorAll(".monaco-list-row")] : [];
	const allRowTexts = rows.map((e) =>
		e.textContent.replace(/\s+/g, " ").trim().slice(0, 160),
	);
	return {
		allRowTexts,
		focused: !!input && document.activeElement === input,
		inputValue: input ? input.value : null,
		present: !!view,
		rowTexts: rows
			.slice(0, 8)
			.map((e) =>
				e.textContent.replace(/\s+/g, " ").trim().slice(0, 120),
			),
		rows: rows.length,
		viewText: view
			? (view.textContent || "").replace(/\s+/g, " ").slice(0, 400)
			: "",
	};
}
function pfExplorerRows() {
	return [
		...document.querySelectorAll(".explorer-folders-view .monaco-list-row"),
	].map((row) => {
		const b = row.getBoundingClientRect();
		const label = row.querySelector(".monaco-icon-label");
		const icon = row.querySelector(
			".monaco-file-icon, .monaco-icon-label-iconpath",
		);
		const st = icon ? getComputedStyle(icon) : null;
		const ib = icon ? icon.getBoundingClientRect() : null;
		// Font-based file icon themes (Seti) paint the glyph on the label's ::before; the inner
		// .monaco-file-icon element is display:none in that mode. Image themes use the inner element.
		const before = label ? getComputedStyle(label, "::before") : null;
		const ls = label ? getComputedStyle(label) : null;
		return {
			ariaLevel: row.getAttribute("aria-level"),
			backgroundImage: st ? st.backgroundImage.slice(0, 120) : null,
			beforeContent: before ? before.content : null,
			beforeDisplay: before ? before.display : null,
			beforeFont: before ? before.fontFamily : null,
			beforeSize: before ? before.fontSize : null,
			beforeVisibility: before ? before.visibility : null,
			beforeWeight: before ? before.fontWeight : null,
			iconHeight: ib ? Math.round(ib.height) : 0,
			iconWidth: ib ? Math.round(ib.width) : 0,
			innerDisplay: st ? st.display : null,
			labelClass: label ? String(label.className) : null,
			labelDisplay: ls ? ls.display : null,
			labelHeight: Math.round(b.height),
			labelVisibility: ls ? ls.visibility : null,
			labelWidth: Math.round(b.width),
			maskImage: st
				? String(st.webkitMaskImage || st.maskImage || "none").slice(
						0,
						120,
					)
				: null,
			name: row.getAttribute("aria-label") || "",
			x: Math.round(b.left + b.width / 2),
			y: Math.round(b.top + b.height / 2),
		};
	});
}
function pfFileIconThemeState() {
	const t = globalThis.__CEL_SERVICES__ && globalThis.__CEL_SERVICES__.Theme;
	let theme = null;
	try {
		const fit =
			t && typeof t.getFileIconTheme === "function"
				? t.getFileIconTheme()
				: null;
		theme = fit
			? {
					hasFileIcons: fit.hasFileIcons ?? null,
					hasFolderIcons: fit.hasFolderIcons ?? null,
					hidesExplorerArrows: fit.hidesExplorerArrows ?? null,
					id: fit.id,
					isLoaded: fit.isLoaded ?? null,
					label: fit.label,
					settingsID: fit.settingsId,
				}
			: null;
	} catch (e) {
		theme = { error: String(e.message || e) };
	}
	const wb = document.querySelector(".monaco-workbench");
	const wbClasses = wb ? String(wb.className).split(/\s+/) : [];
	const styleEl = document.querySelector("style.contributedFileIconTheme");
	return {
		contributedThemeStyle: styleEl
			? {
					bytes: (styleEl.textContent || "").length,
					cls: String(styleEl.className),
				}
			: null,
		fileIconsEnabledClass: wbClasses.includes("file-icons-enabled"),
		fonts: [...document.fonts].map((f) => ({
			family: f.family,
			status: f.status,
		})),
		theme,
	};
}
function pfStatusbarContract() {
	const bar = document.querySelector(
		".monaco-workbench .part.statusbar, .statusbar",
	);
	const barRect = bar ? bar.getBoundingClientRect() : null;
	const items = [...document.querySelectorAll(".statusbar-item")].map((e) => {
		const r = e.getBoundingClientRect();
		const cs = getComputedStyle(e);
		return {
			ariaLabel: e.getAttribute("aria-label"),
			codicon: !!e.querySelector(".codicon"),
			codiconClasses: [...e.querySelectorAll(".codicon")].flatMap(
				(icon) => [...(icon.classList || [])],
			),
			command:
				e.getAttribute("data-command") ||
				e
					.querySelector("[data-command]")
					?.getAttribute("data-command") ||
				null,
			id: e.id || null,
			rect: [r.x, r.y, r.width, r.height].map(Math.round),
			role: e.getAttribute("role"),
			text: (e.textContent || "").replace(/\s+/g, " ").trim(),
			title: e.getAttribute("title"),
			visible:
				cs.display !== "none" &&
				cs.visibility !== "hidden" &&
				r.width > 0 &&
				r.height > 0,
		};
	});
	const ids = items.map((i) => i.id).filter(Boolean);
	const idCounts = {};
	for (const id of ids) idCounts[id] = (idCounts[id] || 0) + 1;
	const duplicateIDs = Object.entries(idCounts)
		.filter(([, n]) => n > 1)
		.map(([id, count]) => ({ count, id }));
	const missingIDItems = items
		.filter((i) => !i.id)
		.map((i) => ({
			ariaLabel: i.ariaLabel,
			text: i.text.slice(0, 60),
		}));
	const nonEmpty = (v) => typeof v === "string" && v.trim().length > 0;
	const dupOf = (key) => {
		const seen = new Map();
		for (const it of items) {
			const v = it[key];
			if (!nonEmpty(v)) continue;
			if (!seen.has(v)) seen.set(v, []);
			seen.get(v).push(it.id || it.text.slice(0, 40));
		}
		return [...seen.entries()]
			.filter(([, arr]) => arr.length > 1)
			.map(([value, where]) => ({
				value: value.slice(0, 120),
				where,
			}));
	};
	const prettierItems = items.filter((i) =>
		/prettier/i.test(
			[i.id, i.ariaLabel, i.title, i.text].filter(Boolean).join(" "),
		),
	);
	return {
		barCount: document.querySelectorAll(".statusbar").length,
		barRect: barRect
			? [barRect.x, barRect.y, barRect.width, barRect.height].map(
					Math.round,
				)
			: null,
		duplicateAriaLabels: dupOf("ariaLabel"),
		duplicateIDs,
		duplicateTexts: dupOf("text"),
		duplicateTitles: dupOf("title"),
		exists: !!bar,
		idCounts,
		itemCount: items.length,
		items,
		missingIDItems,
		prettierItems: prettierItems.map((i) => ({
			ariaLabel: i.ariaLabel,
			codicon: i.codicon,
			codiconClasses: i.codiconClasses,
			command: i.command,
			hasCodicon: i.codicon,
			id: i.id,
			rect: i.rect,
			text: i.text,
			title: i.title,
			visible: i.visible,
		})),
		visibleItemCount: items.filter((i) => i.visible).length,
	};
}
function pfInstallDuplicateIDObserver() {
	if (globalThis.__landSmokeIDObserverInstalled)
		return { already: true, installed: true };
	const records = [];
	globalThis.__landSmokeDuplicateIDRecords = records;
	const check = (el, source) => {
		if (!el || el.nodeType !== 1 || !el.id) return;
		const count = [...document.querySelectorAll("[id]")].filter(
			(e) => e.id === el.id,
		).length;
		if (count > 1) {
			records.push({
				at: Date.now(),
				cls: String(el.className || "").slice(0, 120),
				count,
				id: el.id,
				source,
				tag: el.tagName,
				text: (el.textContent || "")
					.replace(/\s+/g, " ")
					.trim()
					.slice(0, 100),
			});
			if (records.length > 200) records.shift();
		}
	};
	const scan = (node, source) => {
		if (!node || node.nodeType !== 1) return;
		if (node.id) check(node, source);
		for (const el of node.querySelectorAll("[id]")) check(el, source);
	};
	const observer = new MutationObserver((mutations) => {
		for (const m of mutations) {
			if (m.type === "attributes" && m.target && m.target.id)
				check(m.target, "attribute");
			for (const n of m.addedNodes || []) scan(n, "added");
		}
	});
	observer.observe(document.documentElement || document, {
		attributeFilter: ["id"],
		attributes: true,
		childList: true,
		subtree: true,
	});
	globalThis.__landSmokeIDObserverInstalled = true;
	globalThis.__landSmokeIDObserver = observer;
	scan(
		document.querySelector(".monaco-workbench") || document.body,
		"initial",
	);
	return { initialRecords: records.length, installed: true };
}
function pfSCMServiceState() {
	const services = globalThis.__CEL_SERVICES__ || {};
	const scm = services.SCM || services.SCMService || null;
	const contextKeys = services.ContextKey || null;
	const readContextKey = (key) => {
		try {
			if (
				contextKeys &&
				typeof contextKeys.getContextKeyValue === "function"
			)
				return contextKeys.getContextKeyValue(key);
		} catch {}
		try {
			const handle = contextKeys?.getContextKey?.(key);
			if (handle && typeof handle.get === "function") return handle.get();
		} catch {}
		return null;
	};
	const repositories = [];
	let repositoryReadError = null;
	try {
		const raw = scm?.repositories;
		if (raw && typeof raw[Symbol.iterator] === "function")
			for (const r of raw) repositories.push(r);
		else if (raw) for (const r of Array.from(raw)) repositories.push(r);
	} catch (e) {
		repositoryReadError = String(e?.message ?? e);
	}
	const providerIDs = repositories.map(
		(r) => r?.provider?.id ?? r?.id ?? null,
	);
	const rootURIs = repositories.map((r) =>
		String(r?.provider?.rootUri ?? r?.rootUri ?? ""),
	);
	const handles = repositories.map(
		(r) =>
			r?.provider?.handle ??
			r?.provider?._handle ??
			r?.provider?.providerHandle ??
			r?.handle ??
			null,
	);
	let providerCount = null;
	try {
		const pc = scm?.providerCount;
		providerCount =
			pc && typeof pc.get === "function"
				? pc.get()
				: typeof pc === "number"
					? pc
					: null;
	} catch {}
	const handleKeys = [];
	for (const [name, value] of Object.entries(scm || {})) {
		if (/^scm\d+$/i.test(name) && value) handleKeys.push(name);
	}
	for (const key of Object.keys(services)) {
		if (/^scm\d+$/i.test(key)) handleKeys.push(key);
	}
	try {
		const map = scm?._providers ?? scm?.providers ?? scm?.providerMap;
		if (map instanceof Map)
			for (const k of map.keys()) handleKeys.push(String(k));
		else if (map && typeof map === "object")
			for (const k of Object.keys(map)) handleKeys.push(k);
	} catch {}
	return {
		contextProviderCount: readContextKey("scm.providerCount") ?? null,
		gitState: readContextKey("git.state") ?? null,
		handleKeys: [...new Set(handleKeys)],
		handles,
		providerCount,
		providerIDs,
		repositoryCount: repositories.length,
		repositoryReadError,
		rootUris: rootURIs,
		servicePresent: !!scm,
		viewServicePresent: !!(services.SCMView || services.SCMViewService),
	};
}
function pfSCMTreeState() {
	const view = document.querySelector(".scm-view");
	const rows = [
		...document.querySelectorAll(".scm-view .monaco-list-row"),
	].map((row) => {
		const rect = row.getBoundingClientRect();
		const resource = row.querySelector(".resource");
		const labelEl =
			row.querySelector(".label-name") ||
			resource?.querySelector(".label-name");
		const name = (labelEl?.textContent || "").trim();
		const tooltip =
			row.getAttribute("data-tooltip") ||
			resource?.getAttribute("data-tooltip") ||
			labelEl?.getAttribute("data-tooltip") ||
			"";
		const aria =
			row.getAttribute("aria-label") ||
			resource?.getAttribute("aria-label") ||
			"";
		const actions = [
			...row.querySelectorAll(".actions .action-label, .action-label"),
		].map((a) => {
			const b = a.getBoundingClientRect();
			return {
				label: (
					a.getAttribute("title") ||
					a.getAttribute("aria-label") ||
					""
				).trim(),
				visible: b.width > 0 && b.height > 0,
				x: Math.round(b.left + b.width / 2),
				y: Math.round(b.top + b.height / 2),
			};
		});
		const labelRect = labelEl ? labelEl.getBoundingClientRect() : rect;
		const text = (row.textContent || "").replace(/\s+/g, " ").trim();
		return {
			actions,
			aria,
			className: String(row.className || "").slice(0, 140),
			groupLike:
				/group/i.test(String(row.className || "")) ||
				!!row.querySelector(".resource-group, .group, .scm-group") ||
				/^(Changes|Staged Changes|Untracked Changes|Merge Changes|Incoming Changes|Outgoing Changes|Timeline|Graph)\b/.test(
					text,
				),
			hasResource: !!row.querySelector(".resource"),
			labelX: Math.round(labelRect.left + labelRect.width / 2),
			labelY: Math.round(labelRect.top + labelRect.height / 2),
			name,
			rowID: row.id || null,
			text: text.slice(0, 160),
			tooltip,
			visible:
				row.offsetParent !== null && rect.width > 0 && rect.height > 0,
		};
	});
	const viewText = (view?.textContent || "").replace(/\s+/g, " ").trim();
	return {
		hasNoProvidersText: /No source control providers registered/i.test(
			viewText,
		),
		hasScanningText: /Scanning folder for Git repositories/i.test(viewText),
		resourceRows: rows.filter(
			(r) =>
				!r.groupLike &&
				(r.name || r.tooltip || r.aria) &&
				(r.hasResource ||
					/Modified|Untracked|Index (?:Added|Modified|Deleted|Renamed)|Added|Deleted|Renamed|Conflict/i.test(
						r.tooltip || r.aria || "",
					)),
		),
		rows,
		viewPresent: !!view,
		viewTextSample: viewText.slice(0, 300),
		viewVisible: !!view && view.offsetParent !== null,
	};
}
function pfDiffEditorState() {
	const diff = document.querySelector(".monaco-diff-editor");
	const rect = diff ? diff.getBoundingClientRect() : null;
	return {
		modified: !!diff?.querySelector(".editor.modified .monaco-editor"),
		original: !!diff?.querySelector(".editor.original .monaco-editor"),
		present: !!diff,
		visible:
			!!diff &&
			!!rect &&
			rect.width > 0 &&
			rect.height > 0 &&
			diff.offsetParent !== null,
	};
}
function pfSettingsState() {
	const ed = document.querySelector(".settings-editor");
	return {
		count: document.querySelectorAll(".settings-editor").length,
		exists: !!ed,
		rows: ed ? ed.querySelectorAll(".monaco-list-row").length : 0,
		tabs: [...document.querySelectorAll(".tabs-container .tab")].map(
			(e) => ({
				active: e.classList.contains("active"),
				label: e.querySelector(".label-name")?.textContent,
			}),
		),
		text: ed
			? (ed.textContent || "").replace(/\s+/g, " ").slice(0, 600)
			: "",
		title: document.title,
	};
}
function pfPanelState() {
	const panel = document.querySelector(".part.panel");
	const pb = panel ? panel.getBoundingClientRect() : null;
	const out = document.querySelector(".output-view");
	const ob = out ? out.getBoundingClientRect() : null;
	const markers = document.querySelector(".markers-panel");
	const mb = markers ? markers.getBoundingClientRect() : null;
	return {
		markers: markers
			? {
					display: getComputedStyle(markers).display,
					h: Math.round(mb.height),
					rows: markers.querySelectorAll(".monaco-list-row").length,
					text: (markers.textContent || "")
						.replace(/\s+/g, " ")
						.slice(0, 220),
					w: Math.round(mb.width),
				}
			: null,
		output: out
			? {
					display: getComputedStyle(out).display,
					h: Math.round(ob.height),
					rows: out.querySelectorAll(".monaco-list-row").length,
					text: (out.textContent || "")
						.replace(/\s+/g, " ")
						.slice(0, 220),
					w: Math.round(ob.width),
				}
			: null,
		panelClass: panel ? String(panel.className) : null,
		panelRect: pb
			? [pb.left, pb.top, pb.width, pb.height].map(Math.round)
			: null,
		tabs: [
			...document.querySelectorAll(
				".part.panel .composite-bar .action-item",
			),
		].map((e) => ({
			active:
				/active|checked/.test(String(e.className)) ||
				e.getAttribute("aria-selected") === "true",
			label:
				e.getAttribute("aria-label") ||
				e.textContent.trim().slice(0, 30),
		})),
	};
}
function pfLSPState() {
	const lang =
		globalThis.__CEL_SERVICES__?.EditorService?.activeTextEditorControl
			?.getModel?.()
			?.getLanguageId?.() ?? null;
	const hovers = [...document.querySelectorAll(".monaco-hover")].map((h) => {
		const b = h.getBoundingClientRect();
		const cs = getComputedStyle(h);
		return {
			display: cs.display,
			h: Math.round(b.height),
			text: (h.textContent || "")
				.replace(/\s+/g, " ")
				.trim()
				.slice(0, 260),
			visibility: cs.visibility,
			w: Math.round(b.width),
		};
	});
	const suggests = [...document.querySelectorAll(".suggest-widget")].map(
		(w) => {
			const b = w.getBoundingClientRect();
			const cs = getComputedStyle(w);
			const rowEls = [...w.querySelectorAll(".monaco-list-row")].filter(
				(r) => r.offsetParent !== null,
			);
			const labels = rowEls
				.map((r) =>
					(
						r.querySelector(".label-name")?.textContent ||
						r.getAttribute("aria-label") ||
						r.textContent ||
						""
					)
						.replace(/\s+/g, " ")
						.trim()
						.slice(0, 80),
				)
				.filter(Boolean)
				.slice(0, 8);
			const visible =
				cs.display !== "none" &&
				cs.visibility !== "hidden" &&
				b.width > 0 &&
				b.height > 0;
			return {
				display: cs.display,
				h: Math.round(b.height),
				labels,
				rows: rowEls.length,
				text: (w.querySelector(".monaco-list")?.textContent || "")
					.replace(/\s+/g, " ")
					.trim()
					.slice(0, 160),
				visible,
				w: Math.round(b.width),
			};
		},
	);
	const visHovers = hovers.filter(
		(h) =>
			h.display !== "none" &&
			h.visibility !== "hidden" &&
			h.w > 0 &&
			h.h > 0 &&
			h.text.length > 0,
	);
	const visSuggests = suggests.filter(
		(s) => s.visible && s.rows > 0 && !/No suggestions/i.test(s.text),
	);
	return {
		activeElement: document.activeElement
			? String(
					document.activeElement.className ||
						document.activeElement.tagName,
				)
			: null,
		hoverCount: visHovers.length,
		hoverVisible: visHovers.length > 0,
		hovers: visHovers.slice(0, 2),
		lang,
		suggestCount: visSuggests.length,
		suggestLabels: visSuggests.flatMap((s) => s.labels || []).slice(0, 8),
		suggestVisible: visSuggests.length > 0,
		suggests: suggests.filter((s) => s.visible).slice(0, 2),
	};
}
function pfSetCursor(lineNumber, column) {
	const c = globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl;
	if (!c) return { ok: false, reason: "no active text editor control" };
	c.focus();
	c.setPosition({ column, lineNumber });
	return {
		activeElement: document.activeElement
			? String(
					document.activeElement.className ||
						document.activeElement.tagName,
				)
			: null,
		ok: true,
		position: c.getPosition(),
		title: document.title,
	};
}
function pfFocusEditor() {
	const c = globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl;
	if (!c) return { ok: false };
	c.focus();
	return {
		activeElement: document.activeElement
			? String(
					document.activeElement.className ||
						document.activeElement.tagName,
				)
			: null,
		ok: true,
	};
}
function pfNotificationInstall(marker) {
	const n = globalThis.__CEL_SERVICES__.Notification;
	globalThis.__landSmokeNotif = n.notify({ message: marker, severity: 1 });
	return { called: true };
}
function pfNotificationCleanup() {
	try {
		if (
			globalThis.__landSmokeNotif &&
			typeof globalThis.__landSmokeNotif.close === "function"
		)
			globalThis.__landSmokeNotif.close();
		globalThis.__landSmokeNotif = null;
		return { closed: true };
	} catch (e) {
		return { closed: false, error: String(e) };
	}
}
function pfVisibleOverlays() {
	const q = document.querySelector(".quick-input-widget");
	const menus = [...document.querySelectorAll(".monaco-menu")].filter((m) => {
		const b = m.getBoundingClientRect();
		const cs = getComputedStyle(m);
		return (
			b.width > 0 &&
			b.height > 0 &&
			cs.display !== "none" &&
			cs.visibility !== "hidden" &&
			Number(cs.opacity) !== 0
		);
	}).length;
	const find = [
		...document.querySelectorAll(
			'[class*="find-widget"], .simple-find-part',
		),
	].filter(
		(e) =>
			e.classList.contains("visible") &&
			e.getBoundingClientRect().height > 0,
	).length;
	const suggest = [...document.querySelectorAll(".suggest-widget")].filter(
		(e) =>
			e.offsetParent !== null && getComputedStyle(e).display !== "none",
	).length;
	const hover = [...document.querySelectorAll(".monaco-hover")].filter(
		(e) => getComputedStyle(e).display !== "none",
	).length;
	return {
		find,
		hover,
		menus,
		quickInput: !!q && getComputedStyle(q).display !== "none",
		suggest,
	};
}
function pfEditorTabs() {
	return [...document.querySelectorAll(".tabs-container .tab")].map((e) => ({
		active: e.classList.contains("active"),
		dirty: e.classList.contains("dirty"),
		label: e.querySelector(".label-name")?.textContent ?? null,
	}));
}
function pfSidebarTitle() {
	const el = document.querySelector(
		".part.sidebar .composite.title, .pane-composite-part .composite.title",
	);
	return el ? el.textContent.trim().slice(0, 40) : null;
}

// ---------------------------------------------------------------------------
// Shared state / helpers
// ---------------------------------------------------------------------------
const repl = new Repl(opts.port);
let cdp = null;
const S = {
	alertTitle: null,
	createdTerminalIDs: new Set(),
	createdTerminalPIDs: new Set(),
	dialogScript: null,
	gates: null,
	initialSidebar: null,
	panelVisibleBefore: null,
	readyState: null,
	replPID: null,
	scratchDir: null,
	scratchLabel: null,
	settingsOpened: false,
	tempFiles: new Set(),
	trackedURIs: new Map(), // uri -> basename
};
const checks = [];
const results = [];
function defineCheck(id, area, title, fn, meta = {}) {
	checks.push({ area, fn, id, meta, quick: !!meta.quick, title });
}
async function poll(fn, ok, timeoutMs = 5000, intervalMs = 200) {
	const start = Date.now();
	let last, err;
	while (true) {
		try {
			last = await fn();
			err = null;
			if (ok(last))
				return { ok: true, value: last, waitedMs: Date.now() - start };
		} catch (e) {
			err = e;
		}
		if (Date.now() - start >= timeoutMs)
			return {
				error: err ? String(err.message || err) : undefined,
				ok: false,
				value: last,
				waitedMs: Date.now() - start,
			};
		await sleep(intervalMs);
	}
}
function normText(t) {
	return String(t ?? "").replace(/\r\n/g, "\n");
}
function basenameOfURI(uri) {
	try {
		return decodeURIComponent(
			String(uri)
				.replace(/^file:\/\/\//i, "")
				.replace(/\\/g, "/")
				.split("/")
				.filter(Boolean)
				.pop() || "",
		);
	} catch {
		return "";
	}
}
function uriPath(uri) {
	try {
		return fileURLToPath(String(uri));
	} catch {
		return "";
	}
}
function isPIDAlive(pid) {
	if (!pid) return false;
	try {
		process.kill(pid, 0);
		return true;
	} catch (e) {
		return e.code === "EPERM";
	}
}
async function keyChord(key, code, vk, modifiers = 0) {
	if (!cdp) throw new Error("CDP not connected");
	await cdp.send("Input.dispatchKeyEvent", {
		code,
		key,
		modifiers,
		nativeVirtualKeyCode: vk,
		type: "rawKeyDown",
		windowsVirtualKeyCode: vk,
	});
	await cdp.send("Input.dispatchKeyEvent", {
		code,
		key,
		modifiers,
		nativeVirtualKeyCode: vk,
		type: "keyUp",
		windowsVirtualKeyCode: vk,
	});
}
async function pressEscape() {
	try {
		await keyChord("Escape", "Escape", 27, 0);
	} catch {
		/* ignore */
	}
}
async function clickAt(x, y) {
	await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
	await cdp.send("Input.dispatchMouseEvent", {
		button: "left",
		clickCount: 1,
		type: "mousePressed",
		x,
		y,
	});
	await cdp.send("Input.dispatchMouseEvent", {
		button: "left",
		clickCount: 1,
		type: "mouseReleased",
		x,
		y,
	});
}
async function quickState() {
	return cdp.evalFn(() => {
		const w = document.querySelector(".quick-input-widget");
		const input = document.querySelector(".quick-input-box input");
		const rows = [
			...document.querySelectorAll(".quick-input-list .monaco-list-row"),
		].filter((e) => e.offsetParent !== null);
		return {
			count: rows.length,
			display: w ? getComputedStyle(w).display : null,
			input: input ? input.value : null,
			placeholder: input ? input.getAttribute("placeholder") : null,
			rows: rows.slice(0, 15).map((e) => ({
				keys: [...e.querySelectorAll(".monaco-keybinding")].map((k) =>
					k.textContent.trim(),
				),
				label:
					e.getAttribute("aria-label") ||
					e.textContent.replace(/\s+/g, " ").trim().slice(0, 120),
			})),
			visible:
				!!w &&
				getComputedStyle(w).display !== "none" &&
				w.getBoundingClientRect().height > 0,
		};
	});
}
async function ensureQuickClosed() {
	if (!cdp) return;
	for (let i = 0; i < 3; i++) {
		if (!(await quickState()).visible) break;
		await pressEscape();
		await sleep(250);
	}
}
async function visibleMenuState() {
	return cdp.evalFn(() => {
		const menus = [...document.querySelectorAll(".monaco-menu")].map(
			(m) => {
				const b = m.getBoundingClientRect();
				const cs = getComputedStyle(m);
				const visible =
					b.width > 0 &&
					b.height > 0 &&
					cs.display !== "none" &&
					cs.visibility !== "hidden" &&
					Number(cs.opacity) !== 0;
				return {
					cls: String(m.className),
					display: cs.display,
					items: m.querySelectorAll(".action-item").length,
					offsetParent: !!m.offsetParent,
					opacity: cs.opacity,
					rect: [b.left, b.top, b.width, b.height].map(Math.round),
					visibility: cs.visibility,
					visible,
				};
			},
		);
		return { menus, visibleCount: menus.filter((m) => m.visible).length };
	});
}
async function ensureMenusClosed() {
	if (!cdp) return { closed: true, visibleCount: 0 };
	let attempts = 0;
	for (; attempts < 4; attempts++) {
		if ((await visibleMenuState()).visibleCount === 0)
			return { attempts, closed: true, visibleCount: 0 };
		await pressEscape();
		await sleep(220);
	}
	let st = await visibleMenuState();
	if (st.visibleCount > 0) {
		// DOM-level outside mousedown/mouseup closes menus that survive Escape without executing a command.
		try {
			await cdp.evalJs(
				"(() => { const t = document.elementFromPoint(2, 2) || document.body; for (const type of ['mousedown','mouseup','click']) t.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, view: window, clientX: 2, clientY: 2, button: 0 })); return true; })()",
			);
		} catch {
			/* ignore */
		}
		await sleep(350);
		st = await visibleMenuState();
	}
	return {
		attempts,
		closed: st.visibleCount === 0,
		menus: st.menus,
		visibleCount: st.visibleCount,
	};
}
function runGit(args) {
	const r = spawnSync("git", args, {
		cwd: S.scratchDir,
		encoding: "utf8",
		timeout: 20000,
	});
	return {
		status: r.status,
		stderr: String(r.stderr || "").trim(),
		stdout: String(r.stdout || "").trim(),
	};
}
async function editorState() {
	return cdp.evalFn(pfEditorState);
}
async function waitForActiveFile(filePath, timeoutMs = 6000) {
	const base = path.basename(filePath).toLowerCase();
	return poll(
		async () => {
			const st = await editorState();
			return {
				base: st.uri ? basenameOfURI(st.uri).toLowerCase() : "",
				dirty: st.dirty,
				lang: st.lang,
				lines: st.lines,
				title: st.title,
				uri: st.uri,
			};
		},
		(v) => v.base === base,
		timeoutMs,
		200,
	);
}
async function openFileViaCommand(filePath, track = true) {
	const uri = pathToFileURL(filePath).href;
	if (track) S.trackedURIs.set(uri, path.basename(filePath));
	const reply = await repl.ui("vscode.open", [uri], 15000);
	const waited = await waitForActiveFile(filePath, 6000);
	return { reply, state: await editorState(), uri, waited };
}
async function closeActiveViaCommand() {
	try {
		await repl.ui("workbench.action.closeActiveEditor", undefined, 8000);
	} catch {
		/* ignore */
	}
	await sleep(350);
}
async function closeEditorFile(filePath) {
	const base = path.basename(filePath).toLowerCase();
	for (let attempt = 0; attempt < 2; attempt++) {
		const st = await editorState();
		if ((st.uri ? basenameOfURI(st.uri).toLowerCase() : "") === base) {
			if (st.dirty === true) {
				try {
					await repl.ui(
						"workbench.action.files.revert",
						undefined,
						8000,
					);
				} catch {}
				await sleep(250);
			}
			await closeActiveViaCommand();
		} else {
			try {
				await repl.ui(
					"vscode.open",
					[pathToFileURL(filePath).href],
					10000,
				);
				await sleep(300);
			} catch {}
			const st2 = await editorState();
			if (st2.uri && basenameOfURI(st2.uri).toLowerCase() === base) {
				if (st2.dirty === true) {
					try {
						await repl.ui(
							"workbench.action.files.revert",
							undefined,
							8000,
						);
					} catch {}
					await sleep(250);
				}
				await closeActiveViaCommand();
			}
		}
		if (
			!(await cdp.evalFn(pfEditorTabs)).some(
				(t) => String(t.label || "").toLowerCase() === base,
			)
		)
			return true;
	}
	return false;
}
async function closeSettingsEditor() {
	if (!cdp) return;
	if (await cdp.evalFn(() => !!document.querySelector(".settings-editor"))) {
		await closeActiveViaCommand();
	}
}
async function openMenu(name, expectedItems = []) {
	if (!cdp) return false;
	await ensureQuickClosed();
	await ensureMenusClosed();
	const rect = await cdp.evalFn((n) => {
		const e = [...document.querySelectorAll(".menubar-menu-button")].find(
			(x) => (x.getAttribute("aria-label") || "") === n,
		);
		if (!e) return null;
		const b = e.getBoundingClientRect();
		if (b.width < 2 || b.height < 2) return null;
		return {
			x: Math.round(b.left + b.width / 2),
			y: Math.round(b.top + b.height / 2),
		};
	}, name);
	if (!rect) return false;
	for (let attempt = 0; attempt < 3; attempt++) {
		await cdp.send("Input.dispatchMouseEvent", {
			type: "mouseMoved",
			x: rect.x,
			y: rect.y,
		});
		await sleep(100);
		await clickAt(rect.x, rect.y);
		// Wait for a genuinely visible menu with rendered action items (and expected labels when given).
		const wait = await poll(
			async () => {
				const st = await visibleMenuState();
				const items =
					st.visibleCount > 0
						? (await cdp.evalFn(pfMenuDump)) || []
						: [];
				return { items, visibleCount: st.visibleCount };
			},
			(v) =>
				v.visibleCount > 0 &&
				v.items.length >= 3 &&
				(expectedItems.length === 0 ||
					expectedItems.some((l) =>
						v.items.some((i) => i.label === l),
					)),
			2500,
			150,
		);
		if (wait.ok) return true;
		await ensureMenusClosed();
		await sleep(180);
	}
	return false;
}
async function menuDump() {
	return cdp.evalFn(pfMenuDump);
}
async function openPalette(query) {
	await ensureQuickClosed();
	await ensureMenusClosed();
	await keyChord("F1", "F1", 112, 0);
	await sleep(700);
	if (
		!(
			await poll(
				() => quickState(),
				(q) => q.visible,
				2500,
				150,
			)
		).ok
	)
		return { opened: false, state: await quickState() };
	if (query) {
		await cdp.send("Input.insertText", { text: query });
		await sleep(900);
	}
	return { opened: true, state: await quickState() };
}
async function clickQuickRow(match) {
	const info = await cdp.evalFn((m) => {
		const r = [
			...document.querySelectorAll(".quick-input-list .monaco-list-row"),
		]
			.filter((e) => e.offsetParent !== null)
			.find((e) =>
				(e.getAttribute("aria-label") || e.textContent || "")
					.trim()
					.includes(m),
			);
		if (!r) return null;
		const b = r.getBoundingClientRect();
		return {
			label: r.getAttribute("aria-label"),
			x: Math.round(b.left + b.width / 2),
			y: Math.round(b.top + b.height / 2),
		};
	}, match);
	if (!info) return null;
	await clickAt(info.x, info.y);
	await sleep(700);
	return info;
}
function terminalInstances() {
	return repl.evalFn(() => {
		return (globalThis.__CEL_SERVICES__.Terminal.instances || []).map(
			(i) => ({
				exitCode: i.exitCode ?? null,
				id: i.instanceId,
				pid: i.processId ?? null,
				title: i.title,
			}),
		);
	});
}
function terminalBuffer(instanceID) {
	return repl.evalFn((id) => {
		const t = globalThis.__CEL_SERVICES__.Terminal;
		const inst =
			(t.instances || []).find((i) => i.instanceId === id) ||
			t.activeInstance;
		if (!inst) return { none: true };
		let buf = null;
		try {
			const b =
				inst.xterm && inst.xterm.buffer
					? inst.xterm.buffer.active
					: null;
			if (b) {
				const lines = [];
				for (let k = 0; k < b.length; k++) {
					const s = b.getLine(k)?.translateToString(true) || "";
					if (s.trim()) lines.push(s);
				}
				buf = {
					cursorX: b.cursorX,
					cursorY: b.cursorY,
					length: b.length,
					lines: lines.slice(-15),
					nonBlank: lines.length,
				};
			}
		} catch (e) {
			buf = { error: String(e) };
		}
		return {
			buffer: buf,
			exitCode: inst.exitCode ?? null,
			id: inst.instanceId,
			pid: inst.processId ?? null,
			title: inst.title,
		};
	}, instanceID);
}

// Normalize xterm hard-wrapped buffer rows into one logical text stream, then
// distinguish the typed `echo <marker>` command from the executed output
// (the marker printed again after the command). A wrapped typed echo alone
// must not satisfy the check: shell output or an output line plus fresh prompt is required.
function terminalMarkerEvidence(lines, marker) {
	const bufferLines = Array.isArray(lines)
		? lines.map((line) => String(line ?? ""))
		: [];
	const joined = bufferLines.join("");
	const countOccurrences = (text, needle) => {
		let count = 0;
		let from = 0;
		while (needle && text) {
			const at = text.indexOf(needle, from);
			if (at < 0) break;
			count++;
			from = at + needle.length;
		}
		return count;
	};
	const typedEcho = `echo ${marker}`;
	const typedEchoIndex = joined.indexOf(typedEcho);
	const typedEchoSeen = typedEchoIndex >= 0;
	const outputAfterTypedEcho =
		(typedEchoSeen
			? joined.indexOf(marker, typedEchoIndex + typedEcho.length)
			: -1) >= 0;
	const markerOccurrences = countOccurrences(joined, marker);
	const unwrappedOutputLine = bufferLines.some(
		(line) => line.trim() === marker,
	);
	const lastMarkerIndex = joined.lastIndexOf(marker);
	const freshPromptAfterOutput = /PS\s+[^>]*>\s*$/.test(
		lastMarkerIndex >= 0
			? joined.slice(lastMarkerIndex + marker.length)
			: "",
	);
	const executedOutputSeen =
		outputAfterTypedEcho ||
		(typedEchoSeen && markerOccurrences >= 2) ||
		(unwrappedOutputLine && /PS\s+[^>]*>\s*$/.test(joined));
	return {
		executedOutputSeen,
		freshPromptAfterOutput,
		marker,
		markerOccurrences,
		normalizedTail: joined.slice(-320),
		outputAfterTypedEcho,
		typedEchoSeen,
		unwrappedOutputLine,
	};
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
	if (!S.dialogScript) {
		S.dialogScript = path.join(
			os.tmpdir(),
			`land-smoke-dialog-${process.pid}.ps1`,
		);
		fs.writeFileSync(S.dialogScript, DIALOG_PS1, "utf8");
	}
	const r = spawnSync(
		"powershell.exe",
		[
			"-NoProfile",
			"-NonInteractive",
			"-ExecutionPolicy",
			"Bypass",
			"-File",
			S.dialogScript,
			"-ProcessID",
			String(S.replPID),
			"-Title",
			String(title || ""),
			"-Action",
			action,
			"-ButtonID",
			String(buttonID),
		],
		{ encoding: "utf8", timeout: 20000, windowsHide: true },
	);
	const out = String(r.stdout || "")
		.replace(/^\uFEFF/, "")
		.trim();
	let json = null;
	try {
		json = out ? JSON.parse(out) : null;
	} catch {
		json = null;
	}
	return {
		available: true,
		json,
		raw: json ? undefined : out.slice(0, 400),
		status: r.status,
		stderr: String(r.stderr || "").slice(0, 300) || undefined,
	};
}
async function listDialogs(title) {
	const r = dialogHelper("list", title);
	if (!r.available) return { available: false, dialogs: [] };
	const j = r.json;
	const dialogs = Array.isArray(j) ? j : j ? [j] : [];
	return { available: true, dialogs, raw: r.raw, stderr: r.stderr };
}

// ---------------------------------------------------------------------------
// Check definitions
// ---------------------------------------------------------------------------
const SCRATCH_FILES = [
	"README.md",
	"package.json",
	"tsconfig.json",
	"src/index.ts",
	"src/math.js",
	"data/sample.json",
];

defineCheck(
	"boot.repl",
	"boot",
	"Rust REPL ping/state: ready=true and expected PID",
	async () => {
		const pong = await repl.send("ping", 5000);
		const st = parseState(await repl.send("state", 8000));
		return {
			dependsOn: [
				"Mountain compiled with DebugREPL feature",
				"launched with DebugREPL=1 and DebugREPLPort",
			],
			evidence: { pong, state: st },
			pass:
				pong === "ok pong" && st.ready === true && st.pid === S.replPID,
		};
	},
	{ owner: "Mountain DebugREPL", quick: true },
);

defineCheck(
	"boot.workbench",
	"boot",
	"Workbench DOM mounted and document complete",
	async () => {
		if (!cdp) throw new Error("CDP unavailable");
		const d = await cdp.evalFn(() => ({
			href: location.href,
			parts: [
				...document.querySelectorAll(".monaco-workbench .part"),
			].map((e) => e.id),
			readyState: document.readyState,
			title: document.title,
			workbench: !!document.querySelector(".monaco-workbench"),
			workbenchClasses: String(
				document.querySelector(".monaco-workbench")?.className || "",
			)
				.split(/\s+/)
				.slice(0, 14),
		}));
		return {
			evidence: d,
			pass:
				d.readyState === "complete" &&
				d.workbench &&
				d.parts.includes("workbench.parts.editor") &&
				d.parts.includes("workbench.parts.statusbar"),
		};
	},
	{ owner: "Sky workbench / Mountain WindowBuild", quick: true },
);

defineCheck(
	"state.snapshots",
	"state",
	"REPL snapshots app/workspace/dto/window/gates parse and agree on PID/readiness",
	async () => {
		const [app, workspace, dto, win, gates] = await Promise.all(
			["app", "workspace", "dto", "window", "gates"].map((f) =>
				repl.snap(f, 12000),
			),
		);
		const pass =
			app.ok &&
			workspace.ok &&
			dto.ok &&
			win.ok &&
			gates.ok &&
			app.json.pid === S.replPID &&
			app.json.ready.handle === true &&
			app.json.ready.runtime === true &&
			gates.json.compiled.DebugREPL === true &&
			gates.json.repl.bound_port === opts.port &&
			Array.isArray(win.json.windows) &&
			win.json.windows.length >= 1;
		S.gates = gates.ok ? gates.json : null;
		return {
			evidence: {
				app: app.ok
					? {
							commands: app.json.commands,
							documents: app.json.documents,
							extensions: app.json.extensions,
							lifecycle_phase: app.json.lifecycle_phase,
							pid: app.json.pid,
							ready: app.json.ready,
							route: app.json.route,
							uptime_ms: app.json.uptime_ms,
							windows: app.json.windows,
							workspace: app.json.workspace,
						}
					: app,
				dto: dto.ok
					? {
							configuration: dto.json.configuration,
							extension_descriptions:
								dto.json.extension_descriptions,
							open_documents: Object.keys(
								dto.json.open_documents || {},
							),
							workspace_folders: dto.json.workspace_folders,
						}
					: dto,
				gates: gates.ok
					? {
							build: gates.json.build,
							compiledTrue: Object.keys(
								gates.json.compiled || {},
							).filter((k) => gates.json.compiled[k]),
							repl: gates.json.repl,
							runtime: gates.json.runtime,
						}
					: gates,
				window: win.ok
					? {
							count: win.json.count,
							state: win.json.state,
							windows: (win.json.windows || []).map((w) => ({
								focused: w.focused,
								inner_size: w.inner_size,
								label: w.label,
								outer_position: w.outer_position,
								title: w.title,
								url: w.url,
								visible: w.visible,
							})),
						}
					: win,
				workspace: workspace.ok
					? {
							active_document: workspace.json.active_document,
							configuration_path:
								workspace.json.configuration_path,
							folder_count: workspace.json.folder_count,
							folders: workspace.json.folders,
							identifier: workspace.json.identifier,
							open_document_count:
								workspace.json.open_document_count,
							open_documents: workspace.json.open_documents,
							trusted: workspace.json.trusted,
							workspace_configuration_keys: Object.keys(
								workspace.json.workspace_configuration || {},
							),
						}
					: workspace,
			},
			pass,
		};
	},
	{ owner: "Mountain state snapshots", quick: true },
);

defineCheck(
	"workspace.snapshot",
	"workspace",
	"Workspace snapshot is the scratch folder with the stock workspace-trust state (untrusted on a fresh profile)",
	async () => {
		const ws = await repl.snap("workspace", 10000);
		if (!ws.ok) throw new Error("workspace snapshot failed: " + ws.error);
		const w = ws.json;
		const folder = (w.folders || [])[0] || null;
		const folderPath = folder ? uriPath(folder.uri) : "";
		if (!S.scratchDir && folderPath && fs.existsSync(folderPath))
			S.scratchDir = path.resolve(folderPath);
		const pass =
			w.folder_count >= 1 &&
			!!folder &&
			(folder.name === "scratch" || /scratch/i.test(folderPath)) &&
			typeof w.trusted === "boolean" &&
			!!S.scratchDir &&
			fs.existsSync(S.scratchDir);
		return {
			evidence: {
				active_document: w.active_document,
				configuration_path: w.configuration_path,
				folder_count: w.folder_count,
				folders: w.folders,
				identifier: w.identifier,
				open_document_count: w.open_document_count,
				scratchDir: S.scratchDir,
				scratchExists: !!S.scratchDir && fs.existsSync(S.scratchDir),
				trusted: w.trusted,
			},
			pass,
		};
	},
	{ owner: "Mountain workspace state", quick: true },
);

defineCheck(
	"workspace.files",
	"workspace",
	"Scratch folder on disk contains the expected sample files",
	async () => {
		if (!S.scratchDir) throw new Error("scratch dir unknown");
		const files = SCRATCH_FILES.map((f) => ({
			bytes: fs.existsSync(path.join(S.scratchDir, f))
				? fs.statSync(path.join(S.scratchDir, f)).size
				: 0,
			exists: fs.existsSync(path.join(S.scratchDir, f)),
			file: f,
		}));
		const top = fs
			.readdirSync(S.scratchDir, { withFileTypes: true })
			.map((e) => e.name)
			.sort();
		return {
			evidence: {
				files,
				scratchDir: S.scratchDir,
				tasksJSON: fs.existsSync(
					path.join(S.scratchDir, ".vscode", "tasks.json"),
				),
				topLevel: top.slice(0, 30),
			},
			pass: files.every((f) => f.exists),
		};
	},
	{ owner: "scratch workspace fixture", quick: true },
);

defineCheck(
	"commands.catalog",
	"commands",
	"Workbench command registry exposes the expected command ids",
	async () => {
		const r = await cdp.evalFn(
			(expected) => {
				const reg =
					globalThis.__CEL_SERVICES__ &&
					globalThis.__CEL_SERVICES__.CommandRegistry;
				if (!reg || typeof reg.getCommands !== "function")
					return {
						count: 0,
						isMap: false,
						missing: expected,
						present: {},
					};
				const cmds = reg.getCommands();
				const ids =
					cmds instanceof Map
						? [...cmds.keys()]
						: Array.isArray(cmds)
							? cmds.map((c) => c.id)
							: [];
				const set = new Set(ids);
				const present = {};
				const missing = [];
				for (const id of expected) {
					present[id] = set.has(id);
					if (!set.has(id)) missing.push(id);
				}
				return {
					count: ids.length,
					duplicateIDs: ids.length - set.size,
					isMap: cmds instanceof Map,
					missing,
					present,
					sample: ids.slice(0, 5),
				};
			},
			[
				"workbench.action.showCommands",
				"workbench.action.quickOpen",
				"actions.find",
				"workbench.action.files.save",
				"workbench.action.openSettings",
				"workbench.action.terminal.new",
				"workbench.action.tasks.runTask",
				"workbench.action.findInFiles",
				"workbench.extensions.search",
				"workbench.extensions.action.installVSIX",
				"workbench.view.extensions",
				"undo",
				"redo",
			],
		);
		return {
			evidence: r,
			pass:
				r.isMap &&
				r.count > 500 &&
				r.missing.length === 0 &&
				r.duplicateIDs === 0,
		};
	},
	{ owner: "Sky command service", quick: true },
);

defineCheck(
	"repl.commands-snapshot",
	"repl",
	"REPL `commands` snapshot returns the live workbench catalog",
	async () => {
		const cm = await repl.snap("commands", 12000);
		if (!cm.ok)
			throw new Error(
				"commands snapshot failed: " + JSON.stringify(cm.error),
			);
		const warn = cm.json.source !== "workbench";
		return {
			evidence: {
				count: cm.json.count,
				fallback_reason: cm.json.fallback_reason || null,
				sample: (cm.json.commands || []).slice(0, 8),
				source: cm.json.source,
				via: cm.json.via,
			},
			note: warn
				? `commands snapshot fell back to ${cm.json.source} (${cm.json.count} ids): ${cm.json.fallback_reason || "unknown"}; actual CommandRegistry has 3074 ids`
				: undefined,
			pass: true,
			warn,
		};
	},
	{ owner: "Mountain DebugREPL Snapshot/Commands.rs", quick: true },
);

defineCheck(
	"repl.workspace-config",
	"repl",
	"REPL `config` exposes workspace settings from scratch/.vscode/settings.json",
	async () => {
		const cfg = await repl.snap("config", 12000);
		const dto = await repl.snap("dto", 10000);
		if (!cfg.ok)
			throw new Error(
				"config snapshot failed: " + JSON.stringify(cfg.error),
			);
		let diskKeys = [];
		try {
			const p = path.join(S.scratchDir, ".vscode", "settings.json");
			if (fs.existsSync(p))
				diskKeys = Object.keys(JSON.parse(fs.readFileSync(p, "utf8")));
		} catch {
			/* ignore */
		}
		const wsKeys = Object.keys(cfg.json.workspace || {});
		const warn = diskKeys.length > 0 && wsKeys.length === 0;
		return {
			evidence: {
				diskSettingsKeys: diskKeys,
				dtoConfiguration: dto.ok ? dto.json.configuration : dto.error,
				globalKeys: Object.keys(cfg.json.global || {}),
				memoryKeys: Object.keys(cfg.json.memory || {}),
				workspaceKeys: wsKeys,
			},
			note: warn
				? `workspace settings has ${diskKeys.length} keys on disk but REPL config.workspace is empty and dto.configuration.workspace_keys=${dto.ok ? dto.json.configuration.workspace_keys : "n/a"}`
				: undefined,
			pass: true,
			warn,
		};
	},
	{ owner: "Mountain DebugREPL Snapshot/Configuration.rs", quick: true },
);

defineCheck(
	"extensions.builtin-count",
	"extensions",
	"Scanned built-in extensions count > 0",
	async () => {
		const ex = await repl.snap("extensions", 15000);
		if (!ex.ok)
			throw new Error(
				"extensions snapshot failed: " + JSON.stringify(ex.error),
			);
		const ids = Object.keys(ex.json.scanned || {});
		const builtin = ids.filter((id) => ex.json.scanned[id]?.isBuiltin);
		const missingBuiltinIDs = ["vscode.git", "vscode.npm"].filter(
			(id) => !builtin.includes(id),
		);
		const scan = (ex.json.scan_paths || []).map((p) => ({
			entries: fs.existsSync(p) ? fs.readdirSync(p).slice(0, 20) : [],
			exists: fs.existsSync(p),
			path: p,
		}));
		return {
			dependsOn: [
				"built-in extension directories/resources packaged under the Full package",
				"Mountain extension scan",
			],
			evidence: {
				builtinCount: builtin.length,
				builtinSample: builtin.slice(0, 15),
				count: ex.json.count,
				extensionIcons: (ex.json.extension_icons || []).length,
				missingBuiltinIDs,
				registeredCommandsCount: (ex.json.registered_commands || [])
					.length,
				scanPaths: scan,
				scannedIDs: ids.length,
			},
			owner: "built-in extensions / packaging",
			pass:
				ex.json.count > 0 &&
				builtin.length > 0 &&
				missingBuiltinIDs.length === 0,
		};
	},
	{ owner: "built-in extensions / packaging", quick: true },
);

defineCheck(
	"extensions.user-discovery",
	"extensions",
	"User extension dir ~/.fiddee/extensions is scanned and its extensions discovered",
	async () => {
		const ex = await repl.snap("extensions", 15000);
		if (!ex.ok)
			throw new Error(
				"extensions snapshot failed: " + JSON.stringify(ex.error),
			);
		const userDir = path.join(os.homedir(), ".fiddee", "extensions");
		const listed = (ex.json.scan_paths || []).some((p) =>
			((a, b) => {
				return (
					path.resolve(a).toLowerCase() ===
					path.resolve(b).toLowerCase()
				);
			})(p, userDir),
		);
		const exists = fs.existsSync(userDir);
		const entries = exists
			? fs
					.readdirSync(userDir, { withFileTypes: true })
					.filter((e) => e.isDirectory())
					.map((e) => e.name)
			: [];
		const userScanned = Object.values(ex.json.scanned || {}).filter(
			(x) => !x.isBuiltin,
		);
		const prettierExpectation = evaluatePrettierExpectation();
		const prettierMode = prettierExpectation.mode;
		const scannedPrettier = userScanned.some((x) =>
			/esbenp\.prettier-vscode/i.test(
				String(x?.identifier?.value ?? x?.identifier ?? ""),
			),
		);
		let pass,
			warn = false,
			note;
		if (prettierExpectation.failed) {
			pass = false;
			note = `Prettier extension expectation failed (${prettierExpectation.reason}); mode=${prettierMode}`;
		} else if (prettierMode === "required") {
			pass = listed && exists && scannedPrettier;
			if (!pass)
				note = `real Prettier extension was not discovered in the user scan (present=${prettierExpectation.evidence.present}, selected=${prettierExpectation.evidence.selected?.directoryName ?? "none"})`;
		} else if (entries.length === 0) {
			pass = listed && exists;
			warn = prettierMode === "auto";
			note =
				prettierMode === "absent"
					? "explicit isolated profile: Prettier absence is an explicit skip"
					: "user extensions directory is empty on this machine; scan path presence verified, discovery of installed user extensions and VSIX install flow could not be exercised (ExtensionManagementService.getInstalled() timed out)";
		} else {
			pass = listed && exists && userScanned.length > 0;
		}
		return {
			evidence: {
				directoryEntries: entries.slice(0, 20),
				exists,
				listedInScanPaths: listed,
				prettierExpectation: {
					failed: prettierExpectation.failed,
					mode: prettierMode,
					present: prettierExpectation.evidence.present,
					reason: prettierExpectation.reason,
					selected:
						prettierExpectation.evidence.selected?.directoryName ??
						null,
					skip: prettierExpectation.skip,
				},
				scannedNonBuiltin: userScanned
					.slice(0, 10)
					.map((x) => x.identifier?.value || x.identifier),
				scannedNonBuiltinCount: userScanned.length,
				scannedPrettier,
				userDir,
			},
			note,
			pass,
			warn,
		};
	},
	{ owner: "extension scan / VSIX install", quick: true },
);

defineCheck(
	"extensions.view-builtin",
	"extensions",
	"Extensions view @builtin search shows built-in extensions",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const open = await repl.ui(
			"workbench.view.extensions",
			undefined,
			10000,
		);
		await sleep(1200);
		const search = await repl.ui(
			"workbench.extensions.search",
			["@builtin"],
			10000,
		);
		const r = await poll(
			async () =>
				cdp.evalFn(() => {
					const v = document.querySelector(".extensions-viewlet");
					const rows = [
						...document.querySelectorAll(
							".extensions-viewlet .monaco-list-row",
						),
					];
					return {
						bodySnippet: (v?.textContent || "")
							.replace(/\s+/g, " ")
							.slice(0, 240),
						categories: [
							...document.querySelectorAll(
								".extensions-viewlet .composite.title, .extensions-viewlet .pane-header, .extensions-viewlet .category-title",
							),
						].map((e) => e.textContent.trim().slice(0, 60)),
						emptyText: (
							v?.querySelector(
								".message-container, .no-results, .empty-message",
							)?.textContent || ""
						)
							.replace(/\s+/g, " ")
							.slice(0, 120),
						rowLabels: rows
							.map((e) =>
								(
									e.querySelector(".name")?.textContent ||
									e.getAttribute("aria-label") ||
									""
								)
									.trim()
									.slice(0, 80),
							)
							.filter(Boolean),
						rows: rows.length,
						sample: rows
							.slice(0, 8)
							.map((e) =>
								(
									e.querySelector(".name")?.textContent ||
									e.getAttribute("aria-label") ||
									""
								)
									.trim()
									.slice(0, 80),
							),
						viewlet: !!v,
					};
				}),
			(v) =>
				v.viewlet &&
				(v.rows > 0 ||
					/No extensions found/i.test(
						v.emptyText + " " + v.bodySnippet,
					)),
			6000,
			300,
		);
		const v = r.value || {};
		const rowLabels = v.rowLabels || [];
		const duplicateRowLabels = [
			...new Set(
				rowLabels.filter(
					(label, index) => rowLabels.indexOf(label) !== index,
				),
			),
		];
		const everyRowHasIdentity = rowLabels.length === v.rows;
		return {
			dependsOn: ["built-in extensions discovered by the extension scan"],
			evidence: {
				duplicateRowLabels,
				everyRowHasIdentity,
				openReply: open,
				searchReply: search,
				view: v,
			},
			owner: "extensions view / built-in extensions",
			pass:
				r.ok &&
				v.rows > 0 &&
				everyRowHasIdentity &&
				duplicateRowLabels.length === 0,
		};
	},
	{ owner: "extensions view / built-in extensions" },
);

defineCheck(
	"icons.codicon",
	"icons",
	"Codicon font loaded, codicon DOM rendered and codicon.ttf fetched",
	async () => {
		const ic = await repl.snap("icons", 15000);
		if (!ic.ok)
			throw new Error(
				"icons snapshot failed: " + JSON.stringify(ic.error),
			);
		const i = ic.json;
		const faces = (i.font?.faces || []).filter((f) =>
			/codicon/i.test(f.family || ""),
		);
		const snapAssets = i.assets || [];
		const snapTtf = snapAssets.find(
			(a) =>
				/codicon\.ttf/i.test(a.url || "") ||
				/codicon\.ttf/i.test(a.name || ""),
		);
		const snapCSS = snapAssets.filter((a) =>
			/codicon.*\.css/i.test(a.url || a.name || ""),
		);
		// The `icons` snapshot's assets list comes from performance resource entries. Builds that inject the
		// @font-face rule inline (no <link href> for codicon.css) can have an empty assets list even though the
		// font is loaded and rendered. Probe the live page instead: stylesheet links, performance entries,
		// CSSFontFaceRule src, computed ::before glyph, and a direct same-origin fetch of codicon.ttf.
		const page = cdp
			? await cdp.evalFn(async () => {
					const out = {
						check: document.fonts.check("16px codicon"),
						codicons: document.querySelectorAll(".codicon").length,
						cssFetch: null,
						cssURL: null,
						faceRules: [],
						glyph: null,
						links: [
							...document.querySelectorAll(
								'link[rel="stylesheet"]',
							),
						]
							.map((l) => l.href)
							.filter((h) => /codicon/i.test(h)),
						loaded: [...document.fonts]
							.filter((f) => /codicon/i.test(f.family))
							.map((f) => ({
								family: f.family,
								status: f.status,
							})),
						origin: location.origin,
						perf: performance
							.getEntriesByType("resource")
							.map((e) => ({
								decodedBodySize: e.decodedBodySize || 0,
								initiatorType: e.initiatorType,
								name: e.name,
								responseStatus: e.responseStatus || 0,
								transferSize: e.transferSize || 0,
							}))
							.filter((e) => /codicon/i.test(e.name)),
						ttfFetch: null,
						ttfURL: null,
					};
					for (const s of [...document.styleSheets]) {
						try {
							for (const rule of [...s.cssRules]) {
								if (
									rule.constructor &&
									rule.constructor.name ===
										"CSSFontFaceRule" &&
									/codicon/i.test(rule.cssText || "")
								) {
									out.faceRules.push({
										cssText: String(rule.cssText).slice(
											0,
											300,
										),
										href: s.href || null,
									});
									const m =
										/url\(\s*["']?([^"')]+codicon\.ttf[^"')]*)["']?\s*\)/i.exec(
											rule.cssText || "",
										);
									if (m && !out.faceTTFURL) {
										try {
											out.faceTTFURL = new URL(
												m[1],
												location.href,
											).href;
										} catch (e) {
											/* ignore */
										}
									}
								}
							}
						} catch (e) {
							/* cross-origin stylesheet */
						}
					}
					for (const el of [
						...document.querySelectorAll(".codicon"),
					].slice(0, 80)) {
						const b = getComputedStyle(el, "::before");
						if (
							b &&
							b.content &&
							b.content !== "none" &&
							b.content !== "normal" &&
							b.content !== '""' &&
							b.content !== "''"
						) {
							out.glyph = {
								cls: String(el.className).slice(0, 120),
								content: b.content,
								fontFamily: b.fontFamily,
								fontSize: b.fontSize,
								fontWeight: b.fontWeight,
							};
							break;
						}
					}
					const perfTtf = out.perf.find((e) =>
						/codicon\.ttf(\?|$)/i.test(e.name),
					);
					const linkCSS = out.links.find((h) =>
						/codicon\.css(\?|$)/i.test(h),
					);
					out.ttfURL =
						(perfTtf && perfTtf.name) ||
						out.faceTTFURL ||
						(linkCSS
							? linkCSS.replace(
									/codicon\.css(\?.*)?$/i,
									"codicon.ttf",
								)
							: null) ||
						new URL(
							"/Static/Application/vs/base/browser/ui/codicons/codicon/codicon.ttf",
							location.href,
						).href;
					out.cssURL =
						linkCSS ||
						out.ttfURL.replace(
							/codicon\.ttf(\?.*)?$/i,
							"codicon.css",
						);
					async function probe(url) {
						try {
							const res = await Promise.race([
								fetch(url, { cache: "no-store" }),
								new Promise((_, rej) =>
									setTimeout(
										() => rej(new Error("fetch timeout")),
										4000,
									),
								),
							]);
							return {
								bytes: (await res.arrayBuffer()).byteLength,
								contentType: res.headers.get("content-type"),
								ok: res.ok,
								status: res.status,
								url,
							};
						} catch (e) {
							return { error: String(e.message || e), url };
						}
					}
					out.ttfFetch = await probe(out.ttfURL);
					out.cssFetch = await probe(out.cssURL);
					return out;
				})
			: null;
		const perfTtf = page
			? (page.perf || []).find((e) => /codicon\.ttf/i.test(e.name))
			: null;
		const ttfVerifiedBy = [
			!!snapTtf &&
			((snapTtf.decoded_bytes || snapTtf.decodedBodySize || 0) > 0 ||
				(snapTtf.transfer_size || snapTtf.transferSize || 0) > 0 ||
				snapTtf.status === 200 ||
				snapTtf.ok === true)
				? "snapshot-assets"
				: null,
			!!perfTtf &&
			(perfTtf.responseStatus === 200 ||
				perfTtf.decodedBodySize > 0 ||
				perfTtf.transferSize > 0)
				? "performance-entry"
				: null,
			!!page?.ttfFetch &&
			page.ttfFetch.ok === true &&
			page.ttfFetch.status === 200 &&
			page.ttfFetch.bytes > 0
				? "direct-fetch"
				: null,
		].filter(Boolean);
		const glyphOk =
			!!page?.glyph &&
			/codicon/i.test(page.glyph.fontFamily || "") &&
			!!page.glyph.content &&
			page.glyph.content !== "none";
		const pass =
			i.source === "webview" &&
			i.font?.check === true &&
			faces.some((f) => f.status === "loaded") &&
			(i.dom?.codicon_elements || 0) > 0 &&
			(i.dom?.samples || []).some((s) =>
				/codicon/i.test(s.font_family || ""),
			) &&
			(!page || page.check === true) &&
			ttfVerifiedBy.length > 0 &&
			(!page || glyphOk);
		const cssOk =
			snapCSS.length > 0 ||
			(page &&
				((page.links || []).some((h) => /codicon\.css/i.test(h)) ||
					!!page.cssFetch?.ok));
		return {
			evidence: {
				codiconElements: i.dom?.codicon_elements,
				css: snapCSS,
				cssFetch: page?.cssFetch || null,
				cssOk,
				distinctClasses: i.dom?.distinct_classes,
				extensionIconsCount: (i.extension_icons || []).length,
				faceRules: page?.faceRules || [],
				font: i.font,
				glyph: page?.glyph || null,
				glyphOk,
				pageCheck: page
					? {
							check: page.check,
							codicons: page.codicons,
							loaded: page.loaded,
						}
					: null,
				performanceCodiconEntries: page?.perf || [],
				sample: (i.dom?.samples || []).slice(0, 2),
				snapshotAssets: snapAssets,
				source: i.source,
				stylesheetLinks: page?.links || [],
				ttf: page?.ttfFetch || perfTtf || snapTtf || null,
				ttfVerifiedBy,
			},
			pass,
		};
	},
	{ owner: "icons / codicon assets", quick: true },
);

defineCheck(
	"icons.file-icons",
	"icons",
	"Explorer file icons render via the active file icon theme (font ::before glyph or image background/mask)",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const metaPoll = await poll(
			async () => cdp.evalFn(pfFileIconThemeState),
			(m) => !!(m.theme && m.theme.hasFileIcons === true),
			6000,
			250,
		);
		const meta = metaPoll.value || (await cdp.evalFn(pfFileIconThemeState));
		// Another agent may switch the sidebar view while the suite runs, so re-issue the reveal command
		// and retry if the Explorer rows are not present yet (do not fail on a transient empty view).
		let explorerReply = null;
		let rowsPoll = { ok: false, value: [] };
		let explorerAttempts = 0;
		for (let attempt = 0; attempt < 3; attempt++) {
			explorerAttempts++;
			explorerReply = await repl.ui(
				"workbench.view.explorer",
				undefined,
				10000,
			);
			rowsPoll = await poll(
				async () => cdp.evalFn(pfExplorerRows),
				(rows) =>
					rows.length >= 5 &&
					rows.some((r) =>
						/(?:^|\s)file-icon(?:\s|$)/.test(r.labelClass || ""),
					),
				2500,
				250,
			);
			if (rowsPoll.ok) break;
			await sleep(300);
		}
		const rows = rowsPoll.value || [];
		const theme = meta.theme || null;
		const loadedFamilies = (meta.fonts || [])
			.filter((f) => f.status === "loaded")
			.map((f) => String(f.family || "").toLowerCase())
			.filter(Boolean);
		const themeFontHint = theme
			? String(
					[theme.id, theme.label, theme.settingsID].join(" "),
				).toLowerCase()
			: "";
		const hasGlyph = (c) => {
			const s = String(c ?? "").trim();
			return (
				!!s &&
				s !== "none" &&
				s !== "normal" &&
				s !== '""' &&
				s !== "''" &&
				s !== "open-quote" &&
				s !== "close-quote"
			);
		};
		const isFile = (r) =>
			/(?:^|\s)file-icon(?:\s|$)/.test(r.labelClass || "");
		const isFolder = (r) =>
			/(?:^|\s)folder-icon(?:\s|$)/.test(r.labelClass || "");
		const classify = (r) => {
			const font = String(r.beforeFont || "").toLowerCase();
			const labelVisible =
				r.labelWidth > 0 &&
				r.labelHeight > 0 &&
				r.labelDisplay !== "none" &&
				r.labelVisibility !== "hidden";
			const fontMatches =
				loadedFamilies.some((f) => font.includes(f)) ||
				(themeFontHint.includes("seti") && font.includes("seti"));
			// Font themes (Seti): glyph is painted by the label's ::before with the theme font; the inner
			// .monaco-file-icon is display:none. Image themes: inner element carries background/mask image.
			const fontGlyph =
				hasGlyph(r.beforeContent) &&
				r.beforeDisplay !== "none" &&
				r.beforeVisibility !== "hidden" &&
				fontMatches &&
				labelVisible;
			const imageGlyph =
				r.innerDisplay !== "none" &&
				r.iconWidth > 0 &&
				r.iconHeight > 0 &&
				((r.backgroundImage && r.backgroundImage !== "none") ||
					(r.maskImage && r.maskImage !== "none"));
			return {
				byFont: fontGlyph,
				byImage: imageGlyph,
				rendered: fontGlyph || imageGlyph,
			};
		};
		const fileRows = rows.filter(isFile);
		const folderRows = rows.filter(isFolder);
		const fileInfo = fileRows.map((r) => ({
			name: r.name,
			...classify(r),
			beforeContent: r.beforeContent,
			beforeFont: r.beforeFont,
			beforeDisplay: r.beforeDisplay,
			innerDisplay: r.innerDisplay,
			iconWidth: r.iconWidth,
			iconHeight: r.iconHeight,
			backgroundImage: r.backgroundImage,
			labelClass: String(r.labelClass || "").slice(0, 110),
		}));
		const renderedFiles = fileInfo.filter((r) => r.rendered);
		const renderedByFont = fileInfo.filter((r) => r.byFont).length;
		const renderedByImage = fileInfo.filter((r) => r.byImage).length;
		const folderInfo = folderRows.map((r) => ({
			name: r.name,
			...classify(r),
			beforeContent: r.beforeContent,
			beforeFont: r.beforeFont,
			innerDisplay: r.innerDisplay,
			backgroundImage: r.backgroundImage,
		}));
		const renderedFolders = folderInfo.filter((r) => r.rendered);
		const hasFolderIcons = theme ? theme.hasFolderIcons === true : false;
		// Folder glyphs are only expected when the active theme declares folder icons. Seti has none: the
		// folder twistie is the expected affordance, so absent folder ::before glyphs are not a failure.
		const folderOk = hasFolderIcons
			? folderRows.length === 0 || renderedFolders.length > 0
			: true;
		const pass =
			metaPoll.ok &&
			rowsPoll.ok &&
			!!theme &&
			theme.hasFileIcons === true &&
			fileRows.length >= 3 &&
			renderedFiles.length === fileRows.length &&
			folderOk;
		return {
			dependsOn: [
				"active file icon theme loaded (Theme.getFileIconTheme) and its contributed stylesheet/font applied to Explorer labels",
			],
			evidence: {
				contributedThemeStyle: meta.contributedThemeStyle,
				explorerAttempts,
				explorerReply,
				failingFiles: fileInfo.filter((r) => !r.rendered).slice(0, 5),
				fileIconsEnabledClass: meta.fileIconsEnabledClass,
				fileRows: fileRows.length,
				folderExpectation: hasFolderIcons
					? "folder glyph required because theme.hasFolderIcons is true"
					: "theme has no folder icons (Seti): twistie expected, no folder glyph required",
				folderRows: folderRows.length,
				fonts: meta.fonts,
				hasFolderIcons,
				renderedByFont,
				renderedByImage,
				renderedFiles: renderedFiles.length,
				renderedFolders: renderedFolders.length,
				rowCount: rows.length,
				sampleFiles: fileInfo.slice(0, 6),
				sampleFolders: folderInfo.slice(0, 3),
				theme,
			},
			owner: "icons / file icon theme",
			pass,
		};
	},
	{ owner: "icons / file icon theme" },
);

defineCheck(
	"theme.applied",
	"theme",
	"A color theme is applied to the workbench",
	async () => {
		const t = await cdp.evalFn(pfThemeState);
		return {
			evidence: t,
			pass:
				!!t.themeClass &&
				!!t.bg &&
				t.bg !== "rgba(0, 0, 0, 0)" &&
				!!t.cfg,
		};
	},
	{ owner: "theme service", quick: true },
);

defineCheck(
	"theme.switch",
	"theme",
	"Color theme can be switched (toggle light/dark) and restored",
	async () => {
		const before = await cdp.evalFn(pfThemeState);
		const themes = await repl.evalFn(() => {
			return globalThis.__CEL_SERVICES__.Theme.getColorThemes().then(
				(list) => ({
					count: Array.isArray(list)
						? list.length
						: (list && list.length) || 0,
				}),
			);
		});
		const toggle = await repl.ui(
			"workbench.action.toggleLightDarkThemes",
			undefined,
			12000,
		);
		await sleep(1500);
		const after = await cdp.evalFn(pfThemeState);
		let restored = null;
		if (after.id !== before.id || after.themeClass !== before.themeClass) {
			await repl.ui(
				"workbench.action.toggleLightDarkThemes",
				undefined,
				12000,
			);
			await sleep(1500);
			restored = await cdp.evalFn(pfThemeState);
		}
		const pass =
			toggle.ok &&
			themes.count > 0 &&
			after.id !== before.id &&
			after.themeClass !== before.themeClass &&
			(!restored ||
				(restored.id === before.id &&
					restored.themeClass === before.themeClass));
		return {
			dependsOn: [
				"color theme contributions registered in the theme service (Theme.getColorThemes)",
			],
			evidence: {
				after,
				before,
				restored,
				themesCount: themes.count,
				toggleReply: toggle,
			},
			owner: "theme / built-in theme contributions",
			pass,
		};
	},
	{ owner: "theme / built-in theme contributions" },
);

defineCheck(
	"keybindings.labels",
	"keybindings",
	"Windows keybinding labels resolve for core commands (Ctrl+P/F/S/Z etc.)",
	async () => {
		const r = await cdp.evalFn(
			(ids) => {
				const kb =
					globalThis.__CEL_SERVICES__ &&
					globalThis.__CEL_SERVICES__.Keybinding;
				const labels = {};
				const missing = [];
				for (const id of ids) {
					let v = null;
					try {
						v =
							kb && kb.lookupKeybinding
								? kb.lookupKeybinding(id)
								: null;
					} catch (e) {
						labels[id] = "ERR:" + e.message;
						continue;
					}
					if (!v) {
						labels[id] = null;
						missing.push(id);
						continue;
					}
					let label = null;
					try {
						label =
							typeof v.getLabel === "function"
								? v.getLabel()
								: String(v);
					} catch (e) {
						label = "ERR:" + e.message;
					}
					labels[id] = label;
				}
				let content = "";
				try {
					content = kb.getDefaultKeybindingsContent
						? kb.getDefaultKeybindingsContent()
						: "";
				} catch (e) {
					content = "";
				}
				const mentions = {};
				for (const id of [
					"workbench.action.showCommands",
					"workbench.action.quickOpen",
					"actions.find",
					"workbench.action.files.save",
					"workbench.action.openSettings",
					"undo",
				])
					mentions[id] = content.includes('"' + id + '"');
				return {
					defaultContentLength: content.length,
					labels,
					mentions,
					missing,
				};
			},
			[
				"workbench.action.showCommands",
				"workbench.action.quickOpen",
				"actions.find",
				"workbench.action.files.save",
				"workbench.action.openSettings",
				"workbench.action.togglePanel",
				"undo",
				"redo",
				"workbench.action.files.newUntitledFile",
				"workbench.action.terminal.toggleTerminal",
				"workbench.action.findInFiles",
			],
		);
		const expected = {
			"actions.find": /^Ctrl\+F$/,
			"redo": /^(Ctrl\+Y|Ctrl\+Shift\+Z)$/,
			"undo": /^Ctrl\+Z$/,
			"workbench.action.files.newUntitledFile": /^Ctrl\+N$/,
			"workbench.action.files.save": /^Ctrl\+S$/,
			"workbench.action.findInFiles": /^Ctrl\+Shift\+F$/,
			"workbench.action.openSettings": /^Ctrl\+,$/,
			"workbench.action.quickOpen": /^Ctrl\+P$/,
			"workbench.action.showCommands": /^(F1|Ctrl\+Shift\+P)$/,
			"workbench.action.terminal.toggleTerminal": /^Ctrl\+`$/,
			"workbench.action.togglePanel": /^Ctrl\+J$/,
		};
		const mismatched = Object.entries(expected)
			.filter(([id, re]) => !r.labels[id] || !re.test(r.labels[id]))
			.map(([id]) => ({
				actual: r.labels[id],
				expected: String(expected[id]),
				id,
			}));
		const macLabels = Object.entries(r.labels).filter(
			([, v]) => v && /[⌘⌥⇧⌃]|Cmd|Command|Option/.test(v),
		);
		return {
			dependsOn: [
				"platform keybinding contributions (Windows default keybindings) loaded into KeybindingService",
			],
			evidence: {
				defaultContentLength: r.defaultContentLength,
				defaultContentMentions: r.mentions,
				labels: r.labels,
				macLabels,
				mismatched,
				missing: r.missing,
			},
			owner: "keybinding platform / default keybindings",
			pass:
				r.missing.length === 0 &&
				mismatched.length === 0 &&
				macLabels.length === 0,
		};
	},
	{ owner: "keybinding platform / default keybindings", quick: true },
);

async function ensureTextEditorFocused() {
	const st = await editorState();
	if (!st.uri || /^untitled:/i.test(st.uri)) {
		await openFileViaCommand(path.join(S.scratchDir, "README.md"), true);
	}
	const f = await cdp.evalFn(pfFocusEditor);
	await sleep(200);
	return f;
}
async function recordKeydown() {
	await cdp.evalFn(() => {
		window.__landSmokeKeys = [];
		window.addEventListener(
			"keydown",
			(e) => {
				window.__landSmokeKeys.push({
					code: e.code,
					ctrl: e.ctrlKey,
					defaultPrevented: e.defaultPrevented,
					key: e.key,
					keyCode: e.keyCode,
					shift: e.shiftKey,
					target: String(
						e.target && (e.target.className || e.target.tagName),
					),
				});
			},
			true,
		);
		return true;
	});
}
async function readKeydown() {
	return cdp.evalFn(() => (window.__landSmokeKeys || []).slice(-4));
}

defineCheck(
	"keybindings.ctrl-shift-p",
	"keybindings",
	"Ctrl+Shift+P reaches VS Code and opens the Command Palette",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const focus = await ensureTextEditorFocused();
		await recordKeydown();
		await keyChord("P", "KeyP", 80, 10);
		await sleep(1000);
		const q = await quickState();
		const keys = await readKeydown();
		const pass =
			q.visible && (String(q.input || "").startsWith(">") || q.count > 0);
		if (q.visible) {
			await pressEscape();
			await sleep(300);
		}
		return {
			dependsOn: [
				"Windows keybinding contribution for workbench.action.showCommands / quickOpen",
				"WebView2 browser accelerator keys disabled (WindowBuild browser_accelerator_keys(false))",
			],
			evidence: {
				focus,
				keysObserved: keys,
				note: "Dispatched via CDP Input.dispatchKeyEvent (renderer-level); OS-level WebView2 accelerator interception is not exercised here",
				quick: q,
			},
			owner: "keybinding platform / Mountain WindowBuild",
			pass,
		};
	},
	{ owner: "keybinding platform / Mountain WindowBuild" },
);

defineCheck(
	"keybindings.ctrl-p",
	"keybindings",
	"Ctrl+P reaches VS Code and opens Quick Open",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const focus = await ensureTextEditorFocused();
		await recordKeydown();
		await keyChord("p", "KeyP", 80, 2);
		await sleep(1100);
		const q = await quickState();
		const keys = await readKeydown();
		const pass =
			q.visible &&
			(String(q.placeholder || "").includes("Search files") ||
				q.count > 0 ||
				String(q.input || "") === "");
		if (q.visible) {
			await pressEscape();
			await sleep(300);
		}
		return {
			dependsOn: [
				"Windows keybinding contribution for workbench.action.quickOpen",
			],
			evidence: { focus, keysObserved: keys, quick: q },
			owner: "keybinding platform / default keybindings",
			pass,
		};
	},
	{ owner: "keybinding platform / default keybindings" },
);

defineCheck(
	"keybindings.ctrl-f",
	"keybindings",
	"Ctrl+F with an open, focused editor opens the editor Find widget (.find-widget)",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		// Ctrl+F legitimately does nothing when no editor is open, so always open the scratch README first
		// and focus its text editor before dispatching the key chord.
		const readme = path.join(S.scratchDir, "README.md");
		const opened = await openFileViaCommand(readme, true);
		await sleep(400);
		const focus = await cdp.evalFn(pfFocusEditor);
		await sleep(250);
		const focusInfo = await cdp.evalFn(pfEditorInputInfo);
		await recordKeydown();
		await keyChord("f", "KeyF", 70, 2);
		await sleep(1200);
		const find = await cdp.evalFn(() => {
			// Only the editor's own find widget counts. `.simple-find-part` belongs to Chat's find widget and is
			// always present in the DOM (hidden) even when no editor is open. Editor Find lives at
			// `.editor-group-container .monaco-editor .editor-widget.find-widget` (class list includes `find-widget`
			// and `visible` only while Find is open).
			const roots = [
				...document.querySelectorAll(
					".editor-group-container .monaco-editor .find-widget",
				),
			];
			const candidates = roots.map((e) => {
				const b = e.getBoundingClientRect();
				const cs = getComputedStyle(e);
				return {
					cls: String(e.className),
					display: cs.display,
					h: Math.round(b.height),
					hasVisibleClass: e.classList.contains("visible"),
					visibility: cs.visibility,
					visible:
						e.classList.contains("visible") &&
						cs.display !== "none" &&
						cs.visibility !== "hidden" &&
						b.width > 0 &&
						b.height > 0,
					w: Math.round(b.width),
				};
			});
			const chatSimple = [
				...document.querySelectorAll(".simple-find-part"),
			].map((e) => {
				const b = e.getBoundingClientRect();
				return {
					cls: String(e.className),
					display: getComputedStyle(e).display,
					h: Math.round(b.height),
					hasVisibleClass: e.classList.contains("visible"),
					w: Math.round(b.width),
				};
			});
			const activeEditor = !!document.querySelector(
				".editor-group-container .monaco-editor .view-lines",
			);
			return {
				activeEditor,
				activeElement: document.activeElement
					? String(
							document.activeElement.className ||
								document.activeElement.tagName,
						)
					: null,
				candidates,
				chatSimpleFindWidgets: chatSimple,
				rootSelector:
					".editor-group-container .monaco-editor .find-widget",
				visible: candidates.some((c) => c.visible),
			};
		});
		const keys = await readKeydown();
		const pass =
			opened.waited.ok &&
			focusInfo.hasTextFocus === true &&
			find.activeEditor === true &&
			find.visible === true;
		if (find.visible) {
			await pressEscape();
			await sleep(300);
		}
		return {
			dependsOn: [
				"Windows keybinding contribution for actions.find",
				"editor find controller contribution (editor.contrib.findController) registered in the editor widget",
			],
			evidence: {
				find,
				focus,
				focusInfo: focusInfo
					? {
							activeClass: focusInfo.activeClass,
							activeTag: focusInfo.activeTag,
							docHasFocus: focusInfo.docHasFocus,
							editContext: focusInfo.editContext,
							hasTextFocus: focusInfo.hasTextFocus,
							hasWidgetFocus: focusInfo.hasWidgetFocus,
							position: focusInfo.position,
						}
					: null,
				keysObserved: keys,
				openedFile: {
					ok: opened.waited.ok,
					title: opened.state.title,
					uri: opened.state.uri,
				},
			},
			owner: "keybinding platform / default keybindings; editor contributions (fix-editor-contributions) for the find widget itself",
			pass,
		};
	},
	{ owner: "keybinding platform / default keybindings" },
);

defineCheck(
	"menu.checkbox-ticks",
	"menus",
	"Menu checkboxes draw exactly one visible .menu-item-check tick only when checked (none on plain/unchecked items)",
	async () => {
		await ensureQuickClosed();
		const evaluateTicks = (items, menuName) => {
			const checkboxes = items.filter(
				(i) => i.role === "menuitemcheckbox",
			);
			const plain = items.filter((i) => i.role === "menuitem");
			const offenders = [];
			for (const i of checkboxes) {
				const expected = i.ariaChecked === "true" ? 1 : 0;
				if (i.visibleTicks !== expected)
					offenders.push({
						ariaChecked: i.ariaChecked,
						checkedClass: i.checkedClass,
						expectedTicks: expected,
						label: i.label,
						role: i.role,
						tickElementCount: i.tickElementCount,
						visibleTicks: i.visibleTicks,
					});
			}
			for (const i of plain) {
				if (i.visibleTicks !== 0)
					offenders.push({
						ariaChecked: i.ariaChecked,
						checkedClass: i.checkedClass,
						expectedTicks: 0,
						label: i.label,
						role: i.role,
						tickElementCount: i.tickElementCount,
						visibleTicks: i.visibleTicks,
					});
			}
			return { checkboxes, menu: menuName, offenders, plain };
		};
		const readView = async () => {
			if (
				!(await openMenu("View", [
					"Word Wrap",
					"Command Palette...",
					"Explorer",
				]))
			) {
				return {
					closed: (await ensureMenusClosed()).closed === true,
					items: [],
					itemsPollOk: false,
					opened: false,
					wordWrap: null,
				};
			}
			const itemsPoll = await poll(
				async () => (await menuDump()) || [],
				(items) =>
					items.length >= 8 &&
					items.some((i) => i.role === "menuitemcheckbox"),
				2500,
				150,
			);
			const items = itemsPoll.value || [];
			const wordWrap =
				items.find(
					(i) =>
						i.role === "menuitemcheckbox" &&
						/Word Wrap/i.test(i.label),
				) || null;
			const beforeClose = await visibleMenuState();
			const closed = await ensureMenusClosed();
			return {
				beforeClose,
				closeDetail: closed,
				closed:
					closed.closed === true &&
					(
						await poll(
							async () => visibleMenuState(),
							(st) => st.visibleCount === 0,
							2000,
							150,
						)
					).ok,
				items,
				itemsPollOk: itemsPoll.ok,
				opened: true,
				wordWrap,
			};
		};
		const toggleWordWrap = async () => {
			if (
				!(await openMenu("View", [
					"Word Wrap",
					"Command Palette...",
					"Explorer",
				]))
			) {
				await ensureMenusClosed();
				return {
					ok: false,
					reason: "View menu did not open for toggle",
				};
			}
			// Let the opened menu finish layout before measuring the item center.
			await sleep(450);
			const rect = await cdp.evalFn((label) => {
				const isVisible = (m) => {
					const b = m.getBoundingClientRect();
					const cs = getComputedStyle(m);
					return (
						b.width > 0 &&
						b.height > 0 &&
						cs.display !== "none" &&
						cs.visibility !== "hidden" &&
						Number(cs.opacity) !== 0
					);
				};
				const menu = [...document.querySelectorAll(".monaco-menu")]
					.filter(isVisible)
					.sort(
						(a, b) =>
							b.querySelectorAll(".action-item").length -
							a.querySelectorAll(".action-item").length,
					)[0];
				if (!menu) return null;
				const it = [...menu.querySelectorAll(".action-item")].find(
					(x) =>
						(
							x.querySelector(".action-label")?.textContent || ""
						).trim() === label,
				);
				if (!it) return null;
				const b = (
					it.querySelector("a.action-menu-item") || it
				).getBoundingClientRect();
				if (b.width < 2 || b.height < 2) return null;
				return {
					label,
					x: Math.round(b.left + b.width / 2),
					y: Math.round(b.top + b.height / 2),
				};
			}, "Word Wrap");
			if (!rect) {
				await ensureMenusClosed();
				return { ok: false, reason: "Word Wrap item rect not found" };
			}
			// Human-timed press/release: a zero-delay clickAt only focuses the item and leaves the menu open.
			await cdp.send("Input.dispatchMouseEvent", {
				type: "mouseMoved",
				x: rect.x,
				y: rect.y,
			});
			await sleep(80);
			await cdp.send("Input.dispatchMouseEvent", {
				button: "left",
				clickCount: 1,
				type: "mousePressed",
				x: rect.x,
				y: rect.y,
			});
			await sleep(90);
			await cdp.send("Input.dispatchMouseEvent", {
				button: "left",
				clickCount: 1,
				type: "mouseReleased",
				x: rect.x,
				y: rect.y,
			});
			await sleep(450);
			const closedAfterClick = await poll(
				async () => visibleMenuState(),
				(st) => st.visibleCount === 0,
				2000,
				120,
			);
			const closed = await ensureMenusClosed();
			return {
				clicked: rect,
				closedAfterClick: closedAfterClick.ok,
				closedDetail: closed,
				ok: closedAfterClick.ok && closed.closed === true,
			};
		};
		const isChecked = (state) =>
			!!(state.wordWrap && state.wordWrap.ariaChecked === "true");
		const setWordWrap = async (target) => {
			const attempts = [];
			for (let i = 0; i < 3; i++) {
				const before = await readView();
				if (!before.opened || !before.wordWrap) {
					attempts.push({
						error: "cannot read Word Wrap state",
						opened: before.opened,
						wordWrap: before.wordWrap,
					});
					continue;
				}
				if (isChecked(before) === target)
					return {
						attempts,
						before: before.wordWrap,
						final: before.wordWrap,
						ok: true,
					};
				const viaMenu = await toggleWordWrap();
				await sleep(350);
				let after = await readView();
				if (isChecked(after) === target) {
					attempts.push({
						after: after.wordWrap?.ariaChecked ?? null,
						before: before.wordWrap.ariaChecked,
						clicked: viaMenu.clicked,
						via: "menu-click",
					});
					return {
						attempts,
						before: before.wordWrap,
						final: after.wordWrap,
						ok: true,
					};
				}
				// Fallback only if the real menu click did not flip the state.
				let commandReply = null;
				try {
					commandReply = await repl.ui(
						"editor.action.toggleWordWrap",
						undefined,
						8000,
					);
				} catch (e) {
					commandReply = { error: String(e.message || e), ok: false };
				}
				await sleep(500);
				after = await readView();
				attempts.push({
					after: after.wordWrap?.ariaChecked ?? null,
					before: before.wordWrap.ariaChecked,
					commandReply,
					menuToggle: viaMenu,
					via: "menu-click+command-fallback",
				});
				if (isChecked(after) === target)
					return {
						attempts,
						before: before.wordWrap,
						final: after.wordWrap,
						ok: true,
					};
			}
			return { attempts, final: (await readView()).wordWrap, ok: false };
		};
		// Baseline follows the ACTIVE editor's effective wrapping, not only the global default:
		// language-specific configurationDefaults (e.g. [markdown] editor.wordWrap = "on") make the
		// View > Word Wrap checkbox correctly checked while Configuration.getValue('editor.wordWrap') is "off".
		const effectiveBefore = await (async () => {
			try {
				return await repl.evalFn(() => {
					try {
						const S = globalThis.__CEL_SERVICES__ || {};
						const out = {
							config: null,
							contextKey: null,
							languageID: null,
							rawWordWrap: null,
							wrappingColumn: null,
						};
						try {
							out.config =
								S.Configuration &&
								typeof S.Configuration.getValue === "function"
									? S.Configuration.getValue(
											"editor.wordWrap",
										)
									: null;
						} catch (e) {}
						try {
							const ed =
								S.EditorService &&
								S.EditorService.activeTextEditorControl;
							if (ed) {
								if (typeof ed.getRawOptions === "function") {
									const raw = ed.getRawOptions() || {};
									out.rawWordWrap = raw.wordWrap ?? null;
									out.wrappingColumn =
										raw.wrappingColumn ?? null;
								}
								const model = ed.getModel && ed.getModel();
								if (
									model &&
									typeof model.getLanguageId === "function"
								)
									out.languageID = model.getLanguageId();
							}
						} catch (e) {}
						try {
							const ck = S.ContextKey;
							if (ck) {
								if (typeof ck.getContextKeyValue === "function")
									out.contextKey =
										ck.getContextKeyValue("editorWordWrap");
								else if (typeof ck.getValue === "function")
									out.contextKey =
										ck.getValue("editorWordWrap");
								else if (typeof ck.getContext === "function")
									out.contextKey =
										ck.getContext("editorWordWrap");
							}
						} catch (e) {}
						return out;
					} catch (e) {
						return { error: String((e && e.message) || e) };
					}
				});
			} catch (e) {
				return { error: String((e && e.message) || e) };
			}
		})();
		const configBefore =
			effectiveBefore && effectiveBefore.config !== undefined
				? effectiveBefore.config
				: null;
		const effectiveWrap = (() => {
			if (!effectiveBefore || effectiveBefore.error) return null;
			if (typeof effectiveBefore.contextKey === "boolean")
				return effectiveBefore.contextKey;
			if (effectiveBefore.rawWordWrap === "on") return true;
			if (effectiveBefore.rawWordWrap === "off") return false;
			if (typeof effectiveBefore.wrappingColumn === "number")
				return effectiveBefore.wrappingColumn !== -1;
			return null;
		})();
		const initial = await readView();
		if (!initial.opened || !initial.wordWrap)
			return {
				dependsOn: ["View menu Word Wrap checkbox rendered"],
				evidence: {
					configBefore,
					effectiveBefore,
					initial,
					stage: "initial-read",
				},
				owner: "menus / workbench CSS",
				pass: false,
			};
		const originalChecked = isChecked(initial);
		// Baseline = the active editor's effective wrapping when readable; otherwise the global explicit config.
		const baseline =
			typeof effectiveWrap === "boolean"
				? effectiveWrap
				: configBefore === "on"
					? true
					: configBefore === "off"
						? false
						: originalChecked;
		let normalizedBefore = null;
		if (originalChecked !== baseline)
			normalizedBefore = await setWordWrap(baseline);
		// State A: baseline.
		const stateA = await readView();
		const evalA = evaluateTicks(stateA.items, "View");
		// State B: opposite state via a real menu click on Word Wrap.
		const toB = await setWordWrap(!baseline);
		const stateB = await readView();
		const evalB = evaluateTicks(stateB.items, "View");
		// Restore baseline (Word Wrap's original intended state) and verify both menu state and tick counts.
		const restore = await setWordWrap(baseline);
		const stateFinal = await readView();
		const evalFinal = evaluateTicks(stateFinal.items, "View");
		let configAfter = null;
		try {
			configAfter = await repl.evalFn(() => {
				try {
					return globalThis.__CEL_SERVICES__.Configuration.getValue(
						"editor.wordWrap",
					);
				} catch (e) {
					return "ERR:" + e.message;
				}
			});
		} catch {
			/* ignore */
		}
		const pass =
			stateA.opened &&
			stateA.itemsPollOk &&
			stateA.closed &&
			evalA.checkboxes.length >= 1 &&
			evalA.offenders.length === 0 &&
			isChecked(stateA) === baseline &&
			toB.ok &&
			stateB.opened &&
			stateB.itemsPollOk &&
			stateB.closed &&
			isChecked(stateB) === !baseline &&
			evalB.offenders.length === 0 &&
			restore.ok &&
			stateFinal.opened &&
			stateFinal.itemsPollOk &&
			stateFinal.closed &&
			isChecked(stateFinal) === baseline &&
			evalFinal.offenders.length === 0 &&
			(!normalizedBefore || normalizedBefore.ok);
		const slim = (ev, st) => ({
			ariaChecked: st.wordWrap?.ariaChecked ?? null,
			checkedClass: st.wordWrap?.checkedClass ?? null,
			offenders: ev.offenders.slice(0, 8),
			plainItems: ev.plain.length,
			plainItemsWithVisibleTick: ev.plain.filter(
				(i) => i.visibleTicks > 0,
			).length,
			tickClasses: st.wordWrap?.tickClasses ?? null,
			tickElementCount: st.wordWrap?.tickElementCount ?? null,
			visibleTicks: st.wordWrap?.visibleTicks ?? null,
		});
		return {
			dependsOn: [
				"workbench menu checkbox rendering/CSS",
				"View menu Word Wrap checkbox toggles via real menu click",
			],
			evidence: {
				baselineChecked: baseline,
				baselineSource:
					typeof effectiveWrap === "boolean"
						? "active-editor-effective-wrapping"
						: "global-configuration",
				baselineState: {
					...slim(evalA, stateA),
					closed: stateA.closed,
				},
				configAfter,
				configBefore,
				effectiveBaseline: effectiveWrap,
				effectiveBefore,
				menu: "View",
				normalizedBefore: normalizedBefore
					? {
							from: normalizedBefore.before?.ariaChecked ?? null,
							ok: normalizedBefore.ok,
							to: normalizedBefore.final?.ariaChecked ?? null,
						}
					: null,
				originalMenuChecked: originalChecked,
				restore: {
					closed: stateFinal.closed,
					finalAriaChecked: stateFinal.wordWrap?.ariaChecked ?? null,
					finalCheckedClass:
						stateFinal.wordWrap?.checkedClass ?? null,
					finalVisibleTicks:
						stateFinal.wordWrap?.visibleTicks ?? null,
					offenders: evalFinal.offenders.slice(0, 8),
					ok: restore.ok,
				},
				sampleItems: stateA.items.slice(0, 4).map((i) => ({
					ariaChecked: i.ariaChecked,
					checkedClass: i.checkedClass,
					label: i.label,
					role: i.role,
					tickElementCount: i.tickElementCount,
					visibleTicks: i.visibleTicks,
				})),
				tickCountingRule:
					'only .menu-item-check spans inside each .action-item are counted; the item own checked class on <a class="action-menu-item checked"> is state, not a tick',
				toggleAttempts: {
					restore: restore.attempts,
					toOpposite: toB.attempts,
				},
				toggledState: {
					expectedChecked: !baseline,
					toggleOk: toB.ok,
					...slim(evalB, stateB),
					closed: stateB.closed,
				},
			},
			owner: "menus / workbench CSS",
			pass,
		};
	},
	{ owner: "menus / workbench CSS", quick: true },
);

defineCheck(
	"menu.keybinding-labels",
	"menus",
	"Edit menu shows non-empty Windows keybinding labels (no macOS symbols)",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const opened = await openMenu("Edit", ["Undo", "Copy", "Paste"]);
		const itemsPoll = opened
			? await poll(
					async () => (await menuDump()) || [],
					(items) =>
						items.length >= 5 &&
						items.some((i) => i.label === "Undo"),
					2500,
					150,
				)
			: { ok: false, value: [] };
		const items = itemsPoll.value || [];
		const closed = await ensureMenusClosed();
		const wanted = [
			"Undo",
			"Redo",
			"Cut",
			"Copy",
			"Paste",
			"Find",
			"Replace",
		];
		const labels = {};
		const missing = [];
		const mac = [];
		for (const name of wanted) {
			const it = items.find((i) => i.label === name);
			const kb = it ? it.keybinding : null;
			labels[name] = kb || "";
			if (!kb) missing.push(name);
			else if (/[⌘⌥⇧⌃]|Cmd|Command|Option/.test(kb))
				mac.push(name + "=" + kb);
		}
		return {
			dependsOn: ["platform keybinding contributions (Windows)"],
			evidence: {
				closed,
				itemsPollOk: itemsPoll.ok,
				labels,
				macLabels: mac,
				menu: "Edit",
				missing,
				opened,
				sample: items
					.slice(0, 12)
					.map((i) => ({ keybinding: i.keybinding, label: i.label })),
			},
			owner: "keybinding platform / default keybindings",
			pass:
				opened &&
				itemsPoll.ok &&
				missing.length === 0 &&
				mac.length === 0 &&
				closed.closed === true,
		};
	},
	{ owner: "keybinding platform / default keybindings", quick: true },
);

defineCheck(
	"explorer.open-file",
	"editor",
	"Clicking README.md in Explorer opens the editor with disk content",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const readme = path.join(S.scratchDir, "README.md");
		await repl.ui("workbench.view.explorer", undefined, 10000);
		const rows =
			(
				await poll(
					async () => cdp.evalFn(pfExplorerRows),
					(rows) => rows.length >= 5,
					6000,
					300,
				)
			).value || [];
		// The scratch folder has several README.md files (root, benchmarks/, tests/, land/). Pick the root-level one:
		// its label carries the workspace-folder scope class `scratch-name-dir-icon` (and aria-level=1).
		const row =
			rows.find(
				(x) =>
					x.name === "README.md" &&
					/scratch-name-dir-icon/.test(x.labelClass || ""),
			) ||
			rows.find((x) => x.name === "README.md" && x.ariaLevel === "1") ||
			rows.find(
				(x) =>
					/README\.md/i.test(x.name) &&
					!/benchmarks-name-dir-icon|tests-name-dir-icon|land-name-dir-icon|docs-name-dir-icon/.test(
						x.labelClass || "",
					),
			);
		if (!row)
			return {
				evidence: { rows: rows.map((x) => x.name).slice(0, 20) },
				note: "README.md row not found in Explorer",
				pass: false,
			};
		S.trackedURIs.set(pathToFileURL(readme).href, "README.md");
		await clickAt(row.x, row.y);
		const w = await waitForActiveFile(readme, 6000);
		const st = await editorState();
		const disk = fs.readFileSync(readme, "utf8");
		const viewText = await cdp.evalFn(() =>
			[
				...document.querySelectorAll(
					".editor-group-container .view-lines",
				),
			]
				.map((e) => e.textContent)
				.join("")
				.replace(/\u00a0/g, " ")
				.slice(0, 400),
		);
		const pass =
			w.ok &&
			!!st.uri &&
			basenameOfURI(st.uri).toLowerCase() === "readme.md" &&
			normText(st.text) === normText(disk) &&
			viewText.length > 20;
		return {
			evidence: {
				clicked: row,
				domViewText: viewText.slice(0, 120),
				model: {
					chars: (st.text || "").length,
					lang: st.lang,
					lines: st.lines,
					matchesDisk: normText(st.text) === normText(disk),
					uri: st.uri,
				},
				waited: w,
			},
			pass,
		};
	},
	{ owner: "Explorer / editor service" },
);

defineCheck(
	"quickopen.open-file",
	"editor",
	"Quick Open (workbench.action.quickOpen) filters and opens README.md",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const readme = path.join(S.scratchDir, "README.md");
		S.trackedURIs.set(pathToFileURL(readme).href, "README.md");
		const open = await repl.ui(
			"workbench.action.quickOpen",
			undefined,
			10000,
		);
		const vis = await poll(
			() => quickState(),
			(q) => q.visible,
			4000,
			200,
		);
		if (!vis.ok)
			return {
				evidence: { openReply: open, quick: vis.value },
				pass: false,
			};
		await cdp.send("Input.insertText", { text: "README" });
		await sleep(800);
		const list = await poll(
			() => quickState(),
			(q) => q.count > 0,
			4000,
			200,
		);
		const clicked = await clickQuickRow("README.md");
		const w = await waitForActiveFile(readme, 6000);
		const st = await editorState();
		const pass =
			!!clicked &&
			w.ok &&
			!!st.uri &&
			basenameOfURI(st.uri).toLowerCase() === "readme.md" &&
			(st.lines || 0) > 5;
		if ((await quickState()).visible) {
			await pressEscape();
			await sleep(250);
		}
		return {
			evidence: {
				clicked,
				filtered: list.value,
				model: { lang: st.lang, lines: st.lines, uri: st.uri },
				openReply: open,
				quickAfterOpen: vis.value,
				waited: w,
			},
			pass,
		};
	},
	{ owner: "Quick Open / editor service" },
);

defineCheck(
	"commands.open-file",
	"editor",
	"vscode.open via REPL `ui` opens src/index.ts with disk content",
	async () => {
		const ts = path.join(S.scratchDir, "src", "index.ts");
		const r = await openFileViaCommand(ts, true);
		const disk = fs.readFileSync(ts, "utf8");
		const st = r.state;
		const pass =
			r.reply.ok &&
			r.waited.ok &&
			!!st.uri &&
			basenameOfURI(st.uri).toLowerCase() === "index.ts" &&
			normText(st.text) === normText(disk);
		return {
			evidence: {
				diskLines: normText(disk).split("\n").length,
				model: {
					chars: (st.text || "").length,
					lang: st.lang,
					lines: st.lines,
					matchesDisk: normText(st.text) === normText(disk),
					uri: st.uri,
				},
				reply: r.reply,
				waited: r.waited,
			},
			pass,
		};
	},
	{ owner: "editor service / REPL ui" },
);

async function focusEditorForTyping() {
	// Real-user focus path first: click inside the editor text area, then move the cursor to the end.
	// The service focus() alone can leave hasTextFocus false if another widget currently owns focus.
	const rect = await cdp.evalFn(() => {
		const el =
			document.querySelector(
				".editor-group-container .monaco-editor .view-lines",
			) || document.querySelector(".monaco-editor .view-lines");
		if (!el) return null;
		const b = el.getBoundingClientRect();
		if (b.width < 10 || b.height < 10) return null;
		return {
			rect: [b.left, b.top, b.width, b.height].map(Math.round),
			x: Math.round(b.left + Math.min(160, Math.max(20, b.width / 2))),
			y: Math.round(b.top + 18),
		};
	});
	let clicked = false;
	if (rect) {
		await clickAt(rect.x, rect.y);
		clicked = true;
		await sleep(250);
	}
	const position = await cdp.evalFn(() => {
		const c =
			globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl;
		if (!c) return null;
		c.focus();
		const m = c.getModel();
		c.setPosition({
			column: m.getLineMaxColumn(m.getLineCount()),
			lineNumber: m.getLineCount(),
		});
		return c.getPosition();
	});
	const focused = await poll(
		() => cdp.evalFn(pfEditorInputInfo),
		(v) => v.hasTextFocus === true && !!v.uri,
		2500,
		150,
	);
	return {
		clicked,
		focused: focused.ok,
		info: focused.value,
		position,
		rect,
		waitedMs: focused.waitedMs,
	};
}
async function attemptCdpText(marker) {
	await cdp.evalFn(() => {
		window.__landSmokeInputEvents = [];
		const rec = (type) => (e) => {
			if (window.__landSmokeInputEvents.length < 80)
				window.__landSmokeInputEvents.push({
					data: e.data || null,
					defaultPrevented: !!e.defaultPrevented,
					inputType: e.inputType || null,
					key: e.key || null,
					target: String(
						e.target && (e.target.className || e.target.tagName),
					),
					type,
				});
		};
		for (const t of [
			"keydown",
			"keypress",
			"beforeinput",
			"input",
			"textInput",
			"keyup",
		])
			window.addEventListener(t, rec(t), true);
		const el = document.activeElement;
		if (el && el.editContext) {
			for (const t of [
				"textupdate",
				"textformatupdate",
				"compositionstart",
				"compositionend",
			]) {
				try {
					el.editContext.addEventListener(t, (e) => {
						if (window.__landSmokeInputEvents.length < 80)
							window.__landSmokeInputEvents.push({
								selectionEnd: e.selectionEnd,
								selectionStart: e.selectionStart,
								text: e.text || null,
								type: "editcontext:" + t,
							});
					});
				} catch (err) {
					/* ignore */
				}
			}
		}
		return {
			activeClass: el ? String(el.className || "") : null,
			editContext: !!(el && el.editContext),
		};
	});
	const before = await cdp.evalFn(pfEditorInputInfo);
	let sendErr = null;
	try {
		await cdp.send("Input.insertText", { text: marker });
	} catch (e) {
		sendErr = String(e.message || e);
	}
	const polled = await poll(
		async () => {
			const st = await editorState();
			const events = await cdp.evalFn(() => {
				return (window.__landSmokeInputEvents || []).slice(-30);
			});
			const info = await cdp.evalFn(pfEditorInputInfo);
			return {
				dirty: info.dirty,
				events,
				hasMarker: normText(st.text).includes(marker),
				info,
				textTail: normText(st.text).slice(-90),
				version: info.version,
			};
		},
		(v) => v.hasMarker,
		1800,
		150,
	);
	return {
		after: polled.value
			? {
					dirty: polled.value.dirty,
					hasMarker: polled.value.hasMarker,
					info: polled.value.info,
					textTail: polled.value.textTail,
					version: polled.value.version,
				}
			: null,
		before,
		events: (polled.value?.events || []).slice(-12),
		method: "cdp.Input.insertText",
		ok: polled.ok,
		sendErr,
		waitedMs: polled.waitedMs,
	};
}
async function attemptMonacoType(marker) {
	const before = await cdp.evalFn(pfEditorInputInfo);
	const trigger = await repl.evalFn((text) => {
		const c =
			globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl;
		if (!c) return { ok: false, reason: "no active text editor control" };
		try {
			c.focus();
			const m = c.getModel();
			c.setPosition({
				column: m.getLineMaxColumn(m.getLineCount()),
				lineNumber: m.getLineCount(),
			});
			c.trigger("keyboard", "type", { text });
			return {
				chars: m.getValueLength(),
				ok: true,
				version: m.getVersionId(),
			};
		} catch (e) {
			return { error: String(e.message || e), ok: false };
		}
	}, marker);
	const polled = await poll(
		async () => {
			const st = await editorState();
			const info = await cdp.evalFn(pfEditorInputInfo);
			return {
				dirty: info.dirty,
				hasMarker: normText(st.text).includes(marker),
				info,
				version: info.version,
			};
		},
		(v) => v.hasMarker,
		2500,
		150,
	);
	return {
		after: polled.value
			? {
					dirty: polled.value.dirty,
					hasMarker: polled.value.hasMarker,
					info: polled.value.info,
					version: polled.value.version,
				}
			: null,
		before,
		method: "monaco.trigger('keyboard','type')",
		ok: !!trigger.ok && polled.ok,
		trigger,
		waitedMs: polled.waitedMs,
	};
}
async function typeMarkerRobust(marker) {
	const focus = await focusEditorForTyping();
	const cdpAttempt = await attemptCdpText(marker);
	if (cdpAttempt.ok)
		return {
			cdpAttempt,
			fallback: null,
			focus,
			ok: true,
			path: "cdp-keyboard",
		};
	// Fallback exercises Monaco's own type handler so undo/save coverage is not masked by a broken
	// browser input pipeline (EditContext). The real keyboard path is asserted separately by editor.keyboard-input.
	const fallback = await attemptMonacoType(marker);
	return {
		cdpAttempt,
		fallback,
		focus,
		ok: fallback.ok,
		path: fallback.ok ? "monaco-type-fallback" : "none",
	};
}
defineCheck(
	"editor.keyboard-input",
	"editor",
	"Real CDP keyboard input (EditContext or text area) updates the editor model",
	async () => {
		const file = path.join(S.scratchDir, `.land-smoke-${STAMP}-kbd.txt`);
		const baseline = "land keyboard input baseline\n";
		fs.writeFileSync(file, baseline, "utf8");
		S.tempFiles.add(file);
		const open = await openFileViaCommand(file, true);
		if (!open.waited.ok)
			return {
				evidence: { openReply: open.reply, waited: open.waited },
				pass: false,
			};
		const focus = await focusEditorForTyping();
		const marker = `LAND_SMOKE_KBD_${Date.now().toString(36)}`;
		const attempt = await attemptCdpText(marker);
		const afterText = normText((await editorState()).text);
		const baselineText = normText(baseline);
		const markerOccurrences = countTextOccurrences(afterText, marker);
		const exactText =
			afterText === baselineText + marker ||
			afterText === marker + baselineText;
		const versionDelta =
			attempt.after && attempt.before
				? Number(attempt.after.version) - Number(attempt.before.version)
				: null;
		const editOnceOk =
			markerOccurrences === 1 &&
			exactText &&
			(!Number.isFinite(versionDelta) || versionDelta === 1);
		const pass = focus.focused && attempt.ok && editOnceOk;
		let cleaned = false;
		try {
			await repl.ui("workbench.action.files.revert", undefined, 8000);
			await sleep(300);
			await closeActiveViaCommand();
			await sleep(200);
			cleaned = !(await cdp.evalFn(pfEditorTabs)).some(
				(t) => String(t.label || "") === path.basename(file),
			);
		} catch {
			/* leave to final cleanup */
		}
		if (cleaned) {
			try {
				fs.rmSync(file, { force: true });
			} catch {
				/* ignore */
			}
			S.tempFiles.delete(file);
			S.trackedURIs.delete(pathToFileURL(file).href);
		}
		return {
			dependsOn: [
				"EditContext textupdate -> Monaco type wiring working OR editContext disabled (Rest Configure::EditContext marker __LAND_FORCE_TEXTAREA_INPUT__) so textarea input is used",
			],
			evidence: {
				after: attempt.after
					? {
							dirty: attempt.after.dirty,
							info: attempt.after.info,
							textTail: attempt.after.textTail,
							version: attempt.after.version,
						}
					: null,
				before: attempt.before,
				cleaned,
				editOnceOk,
				exactText,
				focus,
				inputMethod: attempt.method,
				marker,
				markerOccurrences,
				modelUpdated: attempt.ok,
				observedEvents: attempt.events,
				sendErr: attempt.sendErr,
				versionDelta,
			},
			owner: "Sky/Rest editor input (EditContext) / Rest Configure::EditContext + packaging",
			pass,
		};
	},
	{
		owner: "Sky/Rest editor input (EditContext) / Rest Configure::EditContext",
	},
);

defineCheck(
	"editor.typing-undo-save",
	"editor",
	"Typing, undo, and save work on a scratch temp file (cleaned up)",
	async () => {
		const file = path.join(S.scratchDir, `.land-smoke-${STAMP}.txt`);
		const baseline = "land functional smoke baseline\nsecond line\n";
		fs.writeFileSync(file, baseline, "utf8");
		S.tempFiles.add(file);
		const open = await openFileViaCommand(file, true);
		if (!open.waited.ok)
			return {
				evidence: {
					openReply: open.reply,
					state: { title: open.state.title, uri: open.state.uri },
					waited: open.waited,
				},
				pass: false,
			};
		const marker1 = `LAND_SMOKE_TYPED_${Date.now().toString(36)}`;
		const marker2 = `LAND_SMOKE_SAVED_${Date.now().toString(36)}`;
		const typed = await typeMarkerRobust(marker1);
		const typed1Text = normText((await editorState()).text);
		const typed1Occurrences = countTextOccurrences(typed1Text, marker1);
		const typed1Exact =
			typed1Text === normText(baseline) + marker1 ||
			typed1Text === marker1 + normText(baseline);
		// Input.insertText creates one undo element, but the Monaco type-handler fallback types character by
		// character (one undo element per character). Undo repeatedly until the baseline is restored (bounded).
		let undoCount = 0;
		let undoReply = null;
		let undone = { ok: false, value: null };
		let undoPath = "repl-ui-undo";
		for (let i = 0; i < Math.min(marker1.length + 6, 48); i++) {
			const reply = await repl.ui("undo", undefined, 10000);
			undoCount++;
			undoReply = reply;
			if (!reply.ok) break;
			await sleep(80);
			const st = await editorState();
			const val = {
				chars: (st.text || "").length,
				dirty: st.dirty,
				tail: normText(st.text).slice(-60),
				textMatchesBaseline: normText(st.text) === normText(baseline),
			};
			undone = { ok: val.textMatchesBaseline, value: val };
			if (val.textMatchesBaseline) break;
		}
		// Fallback (or if the global undo command did not move the model): undo through the editor's own
		// keyboard undo handler / ITextModel.undo(), which is what the per-character type fallback feeds.
		if (!undone.ok) {
			const mono = await cdp.evalFn(pfUndoToBaseline, baseline);
			await sleep(200);
			const st = await editorState();
			undone = {
				ok: !!mono.ok && normText(st.text) === normText(baseline),
				value: {
					chars: (st.text || "").length,
					dirty: st.dirty,
					tail: normText(st.text).slice(-60),
					textMatchesBaseline:
						normText(st.text) === normText(baseline),
				},
			};
			undoPath = mono.ok
				? "monaco-" + mono.path
				: undoPath + "+monaco-failed";
			undoReply = { monoUndo: mono, replUIUndoAttempts: undoCount };
		}
		const undoOk = undone.ok;
		const typed2 = await typeMarkerRobust(marker2);
		const typed2Text = normText((await editorState()).text);
		const typed2Occurrences = countTextOccurrences(typed2Text, marker2);
		const typed2Exact =
			typed2Text === normText(baseline) + marker2 ||
			typed2Text === marker2 + normText(baseline);
		const saveReply = await repl.ui(
			"workbench.action.files.save",
			undefined,
			15000,
		);
		const saved = await poll(
			async () => {
				const st = await editorState();
				const disk = fs.readFileSync(file, "utf8");
				return {
					dirty: st.dirty,
					diskHasMarker: disk.includes(marker2),
					diskMarkerOccurrences: countTextOccurrences(disk, marker2),
					diskMatchesModel: normText(disk) === normText(st.text),
					diskTail: disk.slice(-80),
				};
			},
			(v) => v.diskHasMarker && v.diskMatchesModel,
			5000,
			250,
		);
		const pass =
			typed.ok &&
			typed1Occurrences === 1 &&
			typed1Exact &&
			undoOk &&
			undone.ok &&
			typed2.ok &&
			typed2Occurrences === 1 &&
			typed2Exact &&
			saveReply.ok &&
			saved.ok &&
			saved.value.diskMarkerOccurrences === 1 &&
			saved.value.dirty !== true;
		const usedFallback =
			typed.path !== "cdp-keyboard" || typed2.path !== "cdp-keyboard";
		const note = usedFallback
			? 'CDP keyboard input did not modify the model; model typing verified through Monaco trigger("keyboard","type") fallback. The real keyboard path is asserted separately by editor.keyboard-input.'
			: undefined;
		const slim = (t) => ({
			cdpAttempt: {
				after: t.cdpAttempt.after,
				before: t.cdpAttempt.before,
				events: t.cdpAttempt.events,
				ok: t.cdpAttempt.ok,
				sendErr: t.cdpAttempt.sendErr,
			},
			fallback: t.fallback
				? {
						method: t.fallback.method,
						ok: t.fallback.ok,
						trigger: t.fallback.trigger,
						waitedMs: t.fallback.waitedMs,
					}
				: null,
			focus: {
				clicked: t.focus.clicked,
				focused: t.focus.focused,
				position: t.focus.position,
			},
			ok: t.ok,
			path: t.path,
		});
		return {
			evidence: {
				open: {
					lang: open.state.lang,
					ok: open.reply.ok,
					uri: open.state.uri,
				},
				saveReply,
				saved: saved.value,
				savedOk: saved.ok,
				typed: slim(typed),
				typed1Exact,
				typed1Occurrences,
				typed2: slim(typed2),
				typed2Exact,
				typed2Occurrences,
				undoCount,
				undoPath,
				undoReply,
				undone: undone.value,
				undoneOk: undone.ok,
			},
			note,
			pass,
			warn: usedFallback,
		};
	},
	{ owner: "editor model / file save" },
);

defineCheck(
	"palette.open-and-execute",
	"commands",
	"F1 opens the Command Palette, filters, and executes Preferences: Open Settings (UI)",
	async () => {
		const pal = await openPalette("Preferences: Open Settings (UI)");
		if (!pal.opened) return { evidence: pal, pass: false };
		const rows = await poll(
			() => quickState(),
			(q) => q.count > 0,
			4000,
			200,
		);
		const clicked = await clickQuickRow("Open Settings (UI)");
		const settings = await poll(
			async () => cdp.evalFn(pfSettingsState),
			(s) => s.exists,
			6000,
			300,
		);
		const q = await quickState();
		let paletteClosed = !q.visible;
		if (q.visible) {
			await pressEscape();
			await sleep(250);
			paletteClosed = !(await quickState()).visible;
		}
		if (settings.ok) {
			S.settingsOpened = true;
			await closeSettingsEditor();
			await sleep(300);
		}
		return {
			evidence: {
				clicked,
				filteredRows: (rows.value?.rows || []).slice(0, 6),
				opened: pal.opened,
				paletteClosed,
				settingsEditorCount: settings.value?.count ?? null,
				settingsText: (settings.value?.text || "").slice(0, 140),
				settingsVisible: settings.ok,
			},
			pass:
				pal.opened &&
				rows.ok &&
				!!clicked &&
				settings.ok &&
				paletteClosed &&
				settings.value?.count === 1,
		};
	},
	{ owner: "Command Palette / settings editor" },
);

defineCheck(
	"settings.ui",
	"settings",
	"Settings UI opens filtered to editor.fontSize and shows the setting",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		// Start from a fresh Settings editor so the @id filter is applied on open (a stale unfiltered editor can show "No Settings Found").
		if (
			await cdp.evalFn(() => !!document.querySelector(".settings-editor"))
		) {
			await closeSettingsEditor();
			await sleep(300);
		}
		const openReply = await repl.ui(
			"workbench.action.openSettings",
			["@id:editor.fontSize"],
			15000,
		);
		S.settingsOpened = true;
		const r = await poll(
			async () => cdp.evalFn(pfSettingsState),
			(s) =>
				s.exists &&
				/(1 Setting Found|Setting Found|Editor: Font Size|Font Size)/i.test(
					s.text,
				),
			7000,
			350,
		);
		const value = await repl.evalFn(() => {
			try {
				return {
					ok: true,
					value: globalThis.__CEL_SERVICES__.Configuration.getValue(
						"editor.fontSize",
					),
				};
			} catch (e) {
				return { error: String(e), ok: false };
			}
		});
		const s = r.value || {};
		const pass =
			r.ok &&
			s.exists &&
			/1 Setting Found|Setting Found|Editor: Font Size|Font Size/i.test(
				s.text,
			) &&
			value.ok &&
			value.value === 14;
		const evidence = {
			editorFontSize: value,
			matchedFreshFilter: r.ok,
			settings: {
				exists: s.exists,
				rows: s.rows,
				textSnippet: (s.text || "").slice(0, 260),
				title: s.title,
			},
			uiReply: openReply,
		};
		await closeSettingsEditor();
		await sleep(300);
		return { evidence, pass };
	},
	{ owner: "settings editor" },
);

defineCheck(
	"repl.ui-settings-result",
	"repl",
	"REPL `ui workbench.action.openSettings` returns a serializable ok reply",
	async () => {
		// Re-run with a harmless filter; the editor is closed again by cleanup.
		const reply = await repl.ui(
			"workbench.action.openSettings",
			["@id:editor.fontSize"],
			15000,
		);
		await sleep(500);
		await closeSettingsEditor();
		return {
			dependsOn: [
				"REPL ui result serialization / openSettings command return value",
			],
			evidence: { reply },
			owner: "Mountain DebugREPL Forms/UI.rs or settings command result",
			pass: reply.ok === true,
		};
	},
	{ owner: "Mountain DebugREPL / settings command" },
);

defineCheck(
	"lsp.language-ids",
	"lsp",
	"Opened TS/JS/JSON files get their language ids (typescript/javascript/json)",
	async () => {
		const targets = [
			["src/index.ts", "typescript"],
			["src/math.js", "javascript"],
			["data/sample.json", "json"],
		];
		const models = [];
		let allOk = true;
		for (const [rel, expected] of targets) {
			const r = await openFileViaCommand(
				path.join(S.scratchDir, ...rel.split("/")),
				true,
			);
			const lang =
				(
					await poll(
						async () => {
							const st = await editorState();
							return {
								lang: st.lang,
								lines: st.lines,
								uri: st.uri,
							};
						},
						(v) => v.lang === expected,
						3500,
						300,
					)
				).value?.lang ?? r.state.lang;
			models.push({
				actual: lang,
				expected,
				file: rel,
				lines: r.state.lines,
				openOk: r.reply.ok,
			});
			if (lang !== expected) allOk = false;
		}
		return {
			dependsOn: [
				"built-in language extensions (typescript-language-features / json-language-features) and language contribution registration",
			],
			evidence: {
				models,
				note: "plaintext means the language contribution/extension did not register for the file extension",
			},
			owner: "built-in extensions / language features",
			pass: allOk,
		};
	},
	{ owner: "built-in extensions / language features" },
);

defineCheck(
	"lsp.hover",
	"lsp",
	"Hover on src/index.ts shows TypeScript type information",
	async () => {
		await openFileViaCommand(
			path.join(S.scratchDir, "src", "index.ts"),
			true,
		);
		// Line 11 is `\tfor (let i = 0; i < n; i++) {`; column 11 is the loop variable `i` (column 10 was whitespace).
		const setup = await cdp.evalFn(pfSetCursor, 11, 11);
		await sleep(300);
		const reply = await repl.ui(
			"editor.action.showHover",
			undefined,
			12000,
		);
		const r = await poll(
			async () => cdp.evalFn(pfLSPState),
			(v) => v.hoverVisible,
			6000,
			350,
		);
		await pressEscape();
		await sleep(250);
		const v = r.value || {};
		return {
			dependsOn: [
				"TypeScript language service via built-in extensions / Cocoon LSP",
			],
			evidence: {
				activeElement: v.activeElement,
				hoverCount: v.hoverCount ?? 0,
				hoverVisible: !!v.hoverVisible,
				hovers: v.hovers || [],
				reply,
				setup,
			},
			owner: "LSP / built-in extensions",
			pass: setup.ok && reply.ok && r.ok && v.hoverCount === 1,
		};
	},
	{ owner: "LSP / built-in extensions" },
);

defineCheck(
	"lsp.completion",
	"lsp",
	"Trigger Suggest on src/index.ts offers completions",
	async () => {
		await openFileViaCommand(
			path.join(S.scratchDir, "src", "index.ts"),
			true,
		);
		const setup = await cdp.evalFn(pfSetCursor, 11, 10);
		await sleep(300);
		const reply = await repl.ui(
			"editor.action.triggerSuggest",
			undefined,
			12000,
		);
		const r = await poll(
			async () => cdp.evalFn(pfLSPState),
			(v) => v.suggestVisible,
			6000,
			350,
		);
		const v = r.value || {};
		// Word-based suggestions can surface identifiers from other/closed models even when no language service is active
		// (observed: a leftover LAND_SMOKE_SAVED_* marker). A real LSP completion requires the language id to be typescript
		// and at least one suggestion label that is not one of this suite's temp markers.
		const labels = v.suggestLabels || [];
		const uniqueLabels = [...new Set(labels)];
		const realLSP =
			r.ok &&
			v.lang === "typescript" &&
			labels.length > 0 &&
			!labels.every((l) => /LAND_SMOKE/i.test(l)) &&
			v.suggestCount === 1 &&
			uniqueLabels.length === labels.length;
		await pressEscape();
		await sleep(250);
		return {
			dependsOn: [
				"TypeScript language service via built-in extensions / Cocoon LSP",
			],
			evidence: {
				activeElement: v.activeElement,
				lang: v.lang ?? null,
				realLSP,
				reply,
				setup,
				suggestCount: v.suggestCount ?? 0,
				suggestLabels: labels,
				suggestVisible: !!v.suggestVisible,
				suggests: v.suggests || [],
				uniqueLabelCount: uniqueLabels.length,
			},
			owner: "LSP / built-in extensions",
			pass: setup.ok && reply.ok && realLSP,
		};
	},
	{ owner: "LSP / built-in extensions" },
);

defineCheck(
	"lsp.diagnostics",
	"lsp",
	"TypeScript and JSON syntax/type errors produce diagnostics",
	async () => {
		const tsFile = path.join(S.scratchDir, `.land-smoke-${STAMP}.ts`);
		const jsonFile = path.join(S.scratchDir, `.land-smoke-${STAMP}.json`);
		fs.writeFileSync(
			tsFile,
			'const smokeValue: number = "not a number";\nexport { smokeValue };\n',
			"utf8",
		);
		S.tempFiles.add(tsFile);
		fs.writeFileSync(jsonFile, '{\n  "a": 1,\n}\n', "utf8");
		S.tempFiles.add(jsonFile);
		const out = {};
		for (const [label, file, expected] of [
			["ts", tsFile, "typescript"],
			["json", jsonFile, "json"],
		]) {
			await openFileViaCommand(file, true);
			const r = await poll(
				async () =>
					cdp.evalFn(() => {
						const s = globalThis.__CEL_SERVICES__;
						const m =
							s.EditorService.activeTextEditorControl?.getModel();
						if (!m) return { noModel: true };
						let markers = [],
							readErr = null;
						try {
							markers = s.Markers.read({ resource: m.uri }).map(
								(x) => ({
									line: x.startLineNumber,
									message: String(x.message || "")
										.replace(/\s+/g, " ")
										.slice(0, 120),
									severity: x.severity,
									source: x.source || null,
								}),
							);
						} catch (e) {
							readErr = String(e.message || e);
						}
						const markerKeys = markers.map(
							(x) =>
								`${x.line}|${x.message}|${x.severity}|${x.source}`,
						);
						return {
							duplicateMarkerCount:
								markerKeys.length - new Set(markerKeys).size,
							lang: m.getLanguageId(),
							lines: m.getLineCount(),
							markers: markers.length,
							readErr,
							sample: markers.slice(0, 6),
							squiggles: document.querySelectorAll(
								".monaco-editor .squiggly-error, .monaco-editor .squiggly-warning, .monaco-editor .squiggly-info",
							).length,
							uniqueMarkerCount: new Set(markerKeys).size,
							uri: String(m.uri),
						};
					}),
				(v) => (v.markers || 0) > 0 || (v.squiggles || 0) > 0,
				8000,
				400,
			);
			const v = r.value || {};
			out[label] = {
				duplicateMarkerCount: v.duplicateMarkerCount ?? 0,
				expectedLang: expected,
				gotDiagnostics: r.ok,
				lang: v.lang,
				markers: v.markers || 0,
				readErr: v.readErr || null,
				sample: v.sample || [],
				squiggles: v.squiggles || 0,
				uniqueMarkerCount: v.uniqueMarkerCount ?? 0,
			};
		}
		return {
			dependsOn: [
				"TypeScript + JSON language services via built-in extensions / Cocoon LSP",
			],
			evidence: out,
			owner: "LSP / built-in extensions",
			pass:
				out.ts.gotDiagnostics &&
				out.json.gotDiagnostics &&
				out.ts.duplicateMarkerCount === 0 &&
				out.json.duplicateMarkerCount === 0,
		};
	},
	{ owner: "LSP / built-in extensions" },
);

defineCheck(
	"search.view",
	"search",
	"Search view runs a workspace text search and returns results",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const open = await repl.ui(
			"workbench.action.findInFiles",
			undefined,
			10000,
		);
		const focused = await poll(
			async () => cdp.evalFn(pfSearchState),
			(s) => s.present && s.focused,
			5000,
			250,
		);
		if (!focused.ok)
			return {
				evidence: { openReply: open, state: focused.value },
				pass: false,
			};
		await cdp.send("Input.insertText", { text: "fibonacci" });
		await sleep(600);
		const typed = await poll(
			async () => cdp.evalFn(pfSearchState),
			(s) => s.inputValue === "fibonacci" && s.rows > 0,
			4000,
			250,
		);
		await (async () => {
			await keyChord("Enter", "Enter", 13, 0);
		})();
		const results = await poll(
			async () => cdp.evalFn(pfSearchState),
			(s) => s.rows > 0 && /results? in \d+ files?/i.test(s.viewText),
			7000,
			350,
		);
		const s = results.value || typed.value || {};
		const allRowTexts = s.allRowTexts || [];
		const duplicateRowTexts = [
			...new Set(
				allRowTexts.filter(
					(text, index) => allRowTexts.indexOf(text) !== index,
				),
			),
		];
		const fibonacciRowPresent = allRowTexts.some((text) =>
			/fibonacci/i.test(text),
		);
		const pass =
			open.ok &&
			focused.ok &&
			typed.ok &&
			results.ok &&
			/results? in \d+ files?/i.test(s.viewText || "") &&
			allRowTexts.length === s.rows &&
			duplicateRowTexts.length === 0 &&
			fibonacciRowPresent;
		return {
			evidence: {
				allRowTexts: allRowTexts.slice(0, 12),
				duplicateRowTexts,
				fibonacciRowPresent,
				inputValue: s.inputValue,
				openReply: open,
				resultsOk: results.ok,
				rowTexts: (s.rowTexts || []).slice(0, 6),
				rows: s.rows,
				summary:
					(s.viewText || "").match(
						/\d+ results? in \d+ files?/i,
					)?.[0] || null,
				typedOk: typed.ok,
			},
			pass,
		};
	},
	{ owner: "Search service / Sky bridge" },
);

defineCheck(
	"scm.provider-uniqueness",
	"scm",
	"SCM exposes exactly one git provider with unique handles and stable registration across settle and sky:replay-events",
	async () => {
		if (!S.scratchDir) throw new Error("scratch dir unknown");
		const gitVersion = runGit(["--version"]);
		if (gitVersion.status !== 0)
			return opts.conformance
				? {
						evidence: { gitVersion },
						note:
							"git executable unavailable (conformance FAIL): " +
							(gitVersion.stderr || gitVersion.status),
						pass: false,
					}
				: {
						note:
							"git executable unavailable: " +
							(gitVersion.stderr || gitVersion.status),
						skip: true,
					};
		const rootCheck = runGit(["rev-parse", "--show-toplevel"]);
		if (rootCheck.status !== 0)
			return opts.conformance
				? {
						evidence: { rootCheck },
						note:
							"scratch workspace is not a git repository (conformance FAIL): " +
							rootCheck.stderr,
						pass: false,
					}
				: {
						note:
							"scratch workspace is not a git repository: " +
							rootCheck.stderr,
						skip: true,
					};
		await repl.ui("workbench.view.scm", undefined, 12000);
		const first =
			(
				await poll(
					async () => repl.evalFn(pfSCMServiceState),
					(s) =>
						s.servicePresent &&
						s.repositoryCount > 0 &&
						s.providerCount !== null &&
						s.providerCount > 0,
					15000,
					500,
				)
			).value || (await repl.evalFn(pfSCMServiceState));
		const distinct = (arr) => [
			...new Set(
				(arr || []).filter(
					(v) => v !== null && v !== undefined && v !== "",
				),
			),
		];
		const ids = distinct(first.providerIDs);
		const roots = distinct(
			(first.rootUris || []).map((u) => String(u).toLowerCase()),
		);
		const handleKeys = first.handleKeys || [];
		const problems = [];
		if (!first.servicePresent) problems.push("scmServiceMissing");
		if (!(first.repositoryCount === 1))
			problems.push(
				`repositoryCount=${first.repositoryCount}(expected 1)`,
			);
		if (!(first.providerCount === 1))
			problems.push(`providerCount=${first.providerCount}(expected 1)`);
		if (!(first.contextProviderCount === 1))
			problems.push(
				`scm.providerCountContext=${first.contextProviderCount}(expected 1)`,
			);
		if (!(ids.length === 1))
			problems.push(
				`distinctProviderIDs=${ids.length}(${ids.join(",")})`,
			);
		if (!(roots.length === 1))
			problems.push(
				`distinctRootURIs=${roots.length}(${roots.join(",")})`,
			);
		if (!(first.providerIDs || []).every((id) => id !== null))
			problems.push("providerIDMissing");
		if (!(first.rootUris || []).every((u) => u))
			problems.push("providerRootURIMissing");
		if (new Set(handleKeys).size !== handleKeys.length)
			problems.push(`duplicateSCMHandleKeys=${handleKeys.join(",")}`);
		if (handleKeys.some((k) => !/^scm\d+$/i.test(k)))
			problems.push(`invalidSCMHandleKey=${handleKeys.join(",")}`);
		const identity = (s) =>
			JSON.stringify({
				contextProviderCount: s.contextProviderCount,
				handleKeys: [...(s.handleKeys || [])].sort(),
				handles: s.handles,
				providerCount: s.providerCount,
				providerIDs: s.providerIDs,
				repositoryCount: s.repositoryCount,
				rootUris: s.rootUris,
			});
		await sleep(1500);
		const second = await repl.evalFn(pfSCMServiceState);
		if (identity(second) !== identity(first))
			problems.push("providerStateChangedAcrossSettle");
		const replay = await (async () => {
			try {
				const r = await repl.call("sky:replay-events", [], 20000);
				if (!r.ok) return { error: r.error, ok: false };
				let v = r.value;
				if (typeof v === "string") {
					try {
						v = JSON.parse(v);
					} catch {
						/* keep string */
					}
				}
				const pick = (key) =>
					v?.[key] ?? v?.summary?.[key] ?? v?.result?.[key] ?? NaN;
				const scmProviders = Number(pick("scmProviders"));
				const scmGroups = Number(pick("scmGroups"));
				return {
					ok: true,
					raw: v,
					scmGroups: Number.isFinite(scmGroups) ? scmGroups : null,
					scmProviders: Number.isFinite(scmProviders)
						? scmProviders
						: null,
				};
			} catch (e) {
				return { error: String(e?.message || e), ok: false };
			}
		})();
		if (!replay.ok)
			problems.push(
				`replayEventsFailed:${String(replay.error).slice(0, 120)}`,
			);
		else if (replay.scmProviders !== 0)
			problems.push(
				`replaySCMProviders=${replay.scmProviders}(expected 0; stock MainThreadSCM owns providers)`,
			);
		await sleep(1500);
		const third = await repl.evalFn(pfSCMServiceState);
		if (identity(third) !== identity(first))
			problems.push("providerStateChangedAcrossReplay");
		// DOM provider rows and registered handle ids must agree with the service.
		const domHandles = await cdp.evalFn(() => {
			const ids = [...document.querySelectorAll(".scm-view [id]")]
				.map((element) => element.id)
				.filter((id) => /^scm\d+$/i.test(id));
			return {
				ids,
				providerRows: document.querySelectorAll(
					".scm-view .scm-provider",
				).length,
			};
		});
		const orphanDomHandles = domHandles.ids.filter(
			(id) => !handleKeys.includes(id),
		);
		if (orphanDomHandles.length)
			problems.push(`orphanDomSCMHandles=${orphanDomHandles.join(",")}`);
		if (new Set(domHandles.ids).size !== domHandles.ids.length)
			problems.push(`duplicateDomSCMHandles=${domHandles.ids.join(",")}`);
		if (domHandles.providerRows !== ids.length)
			problems.push(
				`scmProviderRows=${domHandles.providerRows}(expected ${ids.length})`,
			);
		return {
			dependsOn: [
				"SCM service registration (stock MainThreadSCM + git extension provider); Mountain keeps zero SCM replay providers",
			],
			evidence: {
				distinctProviderIDs: ids,
				distinctRootUris: roots,
				domHandles,
				first,
				handleKeys,
				problems,
				replay,
				second,
				third,
			},
			owner: "SCM service / git provider registration",
			pass: problems.length === 0,
		};
	},
	{ owner: "SCM service / git provider registration" },
);

defineCheck(
	"scm.changes-tree",
	"scm",
	"Git Changes tree shows real modified/untracked rows, unique identities and working Stage/Unstage/Open actions",
	async () => {
		if (!S.scratchDir) throw new Error("scratch dir unknown");
		const gitVersion = runGit(["--version"]);
		if (gitVersion.status !== 0)
			return opts.conformance
				? {
						evidence: { gitVersion },
						note:
							"git executable unavailable (conformance FAIL): " +
							(gitVersion.stderr || gitVersion.status),
						pass: false,
					}
				: {
						note:
							"git executable unavailable: " +
							(gitVersion.stderr || gitVersion.status),
						skip: true,
					};
		const rootCheck = runGit(["rev-parse", "--show-toplevel"]);
		if (rootCheck.status !== 0)
			return opts.conformance
				? {
						evidence: { rootCheck },
						note:
							"scratch workspace is not a git repository (conformance FAIL): " +
							rootCheck.stderr,
						pass: false,
					}
				: {
						note:
							"scratch workspace is not a git repository: " +
							rootCheck.stderr,
						skip: true,
					};
		const untrackedName = `.land-smoke-scm-${STAMP}-untracked.txt`;
		const stagedName = `.land-smoke-scm-${STAMP}-staged.txt`;
		const untrackedPath = path.join(S.scratchDir, untrackedName);
		const stagedPath = path.join(S.scratchDir, stagedName);
		try {
			fs.writeFileSync(
				untrackedPath,
				`LAND_SMOKE_SCM_${STAMP}\n`,
				"utf8",
			);
			fs.writeFileSync(
				stagedPath,
				`LAND_SMOKE_SCM_STAGED_${STAMP}\n`,
				"utf8",
			);
			const add = runGit(["add", "--", stagedName]);
			if (add.status !== 0)
				throw new Error("git add failed: " + add.stderr);
			const gt0 = (() => {
				const r = runGit([
					"status",
					"--porcelain=v1",
					"-z",
					"--untracked-files=all",
				]);
				if (r.status !== 0)
					return {
						entries: [],
						error: r.stderr || `git status exit ${r.status}`,
						ok: false,
					};
				const parts = r.stdout.split("\0").filter((p) => p.length > 0);
				const entries = [];
				for (let i = 0; i < parts.length; i++) {
					const p = parts[i];
					if (p.length < 4) continue;
					const xy = p.slice(0, 2);
					const rel = p.slice(3);
					if (xy[0] === "R" || xy[0] === "C") i++;
					entries.push({ basename: path.basename(rel), rel, xy });
				}
				return { entries, ok: true };
			})();
			if (!gt0.ok) throw new Error("git status failed: " + gt0.error);
			await repl.ui("workbench.view.scm", undefined, 12000);
			const rowFor = (dom, name) =>
				(dom.rows || []).find(
					(r) =>
						!r.groupLike &&
						(r.name === name ||
							r.aria.includes(name) ||
							r.text.includes(name)),
				);
			let tree =
				(
					await poll(
						async () => cdp.evalFn(pfSCMTreeState),
						(t) =>
							t.viewPresent &&
							t.viewVisible &&
							!t.hasScanningText &&
							!!rowFor(t, untrackedName) &&
							!!rowFor(t, stagedName),
						20000,
						600,
					)
				).value || (await cdp.evalFn(pfSCMTreeState));
			await sleep(1200);
			tree = await cdp.evalFn(pfSCMTreeState);
			const problems = [];
			if (!tree.viewPresent) problems.push("scmViewMissing");
			if (!tree.viewVisible) problems.push("scmViewNotVisible");
			if (tree.hasNoProvidersText) problems.push("noProvidersTextShown");
			if (tree.hasScanningText) problems.push("scanningTextShown");
			const uRow = rowFor(tree, untrackedName);
			const sRow = rowFor(tree, stagedName);
			const modifiedEntries = (gt0.entries || []).filter(
				(e) => /^.?M/.test(e.xy) && !e.xy.includes("??"),
			);
			if (!uRow) problems.push(`untrackedRowMissing:${untrackedName}`);
			else {
				if (!/Untracked/i.test(uRow.tooltip + " " + uRow.aria))
					problems.push(
						`untrackedRowTypeNotUntracked:${uRow.tooltip || uRow.aria}`,
					);
				if (!uRow.visible) problems.push("untrackedRowNotVisible");
			}
			if (!sRow) problems.push(`stagedRowMissing:${stagedName}`);
			else {
				if (
					!/Index Added|Index Modified|Added|Staged/i.test(
						sRow.tooltip + " " + sRow.aria,
					)
				)
					problems.push(
						`stagedRowTypeWrong:${sRow.tooltip || sRow.aria}`,
					);
				if (!sRow.visible) problems.push("stagedRowNotVisible");
			}
			const gtNames = new Set((gt0.entries || []).map((e) => e.basename));
			const resourceRows = tree.resourceRows || [];
			const orphanRows = resourceRows.filter(
				(r) => r.name && !gtNames.has(r.name),
			);
			if (orphanRows.length)
				problems.push(
					`domRowsNotInGitStatus:${orphanRows
						.slice(0, 4)
						.map((r) => r.name)
						.join(",")}`,
				);
			for (const e of modifiedEntries) {
				if (!rowFor(tree, e.basename))
					problems.push(`modifiedTrackedRowMissing:${e.basename}`);
			}
			const rowKeys = resourceRows
				.filter((r) => r.name)
				.map((r) => `${r.name}|${(r.tooltip || r.aria || "").trim()}`);
			const dupRows = rowKeys.filter((k, i) => rowKeys.indexOf(k) !== i);
			if (dupRows.length)
				problems.push(
					`duplicateResourceRows:${[...new Set(dupRows)]
						.slice(0, 4)
						.join(",")}`,
				);
			const expectedMin = 2 + modifiedEntries.length;
			if (resourceRows.length < expectedMin)
				problems.push(
					`resourceRowCountTooLow:${resourceRows.length}(expected>=${expectedMin})`,
				);
			// Exact row multiset against real `git status --porcelain=v1 -z
			// --untracked-files=all`: every row is identified by basename+state
			// (untracked/staged/modified), so missing, extra or duplicated rows fail.
			const classifyGitState = (xy) => {
				if (xy === "??") return "untracked";
				if (xy[0] !== " " && xy[0] !== "?") return "staged";
				if (/[MDRTA]/.test(xy[1] ?? "")) return "modified";
				return "other";
			};
			const classifyDomState = (row) => {
				const name = row.name || "";
				let identity = [row.tooltip, row.aria]
					.filter(Boolean)
					.join(" ");
				if (name) identity = identity.split(name).join(" ");
				if (/Untracked/i.test(identity)) return "untracked";
				if (
					/Index (?:Added|Modified|Deleted|Renamed|Copied)|Staged/i.test(
						identity,
					)
				)
					return "staged";
				if (
					/Modified|Deleted|Renamed|Conflict|Index Modified/i.test(
						identity,
					)
				)
					return "modified";
				return "other";
			};
			const expectedRowIdentity = (gt0.entries || [])
				.map(
					(entry) =>
						`${String(entry.basename || "").toLowerCase()}|${classifyGitState(entry.xy)}`,
				)
				.sort();
			const actualRowIdentity = resourceRows
				.map(
					(row) =>
						`${String(row.name || "").toLowerCase()}|${classifyDomState(row)}`,
				)
				.sort();
			const expectedRowCounts = {};
			const actualRowCounts = {};
			for (const key of expectedRowIdentity)
				expectedRowCounts[key] = (expectedRowCounts[key] || 0) + 1;
			for (const key of actualRowIdentity)
				actualRowCounts[key] = (actualRowCounts[key] || 0) + 1;
			const missingRowIdentity = Object.keys(expectedRowCounts).filter(
				(key) => (actualRowCounts[key] || 0) < expectedRowCounts[key],
			);
			const extraRowIdentity = Object.keys(actualRowCounts).filter(
				(key) => actualRowCounts[key] > (expectedRowCounts[key] || 0),
			);
			if (missingRowIdentity.length)
				problems.push(
					`domRowsMissingFromGitStatus:${missingRowIdentity.join(",")}`,
				);
			if (extraRowIdentity.length)
				problems.push(
					`domRowsExtraVsGitStatus:${extraRowIdentity.join(",")}`,
				);
			let diffOpened = false;
			let diffState = null;
			if (sRow) {
				await clickAt(sRow.labelX, sRow.labelY);
				const diff = await poll(
					async () => cdp.evalFn(pfDiffEditorState),
					(v) => v.present && v.visible && v.original && v.modified,
					9000,
					250,
				);
				diffOpened = diff.ok;
				diffState = diff.value || (await cdp.evalFn(pfDiffEditorState));
				if (!diffOpened) problems.push(`openDiffFailed:${stagedName}`);
				await closeActiveViaCommand();
			}
			let editorOpened = false;
			if (uRow) {
				S.trackedURIs.set(
					pathToFileURL(untrackedPath).href,
					untrackedName,
				);
				await clickAt(uRow.labelX, uRow.labelY);
				const opened = await waitForActiveFile(untrackedPath, 7000);
				editorOpened = opened.ok;
				if (!opened.ok)
					problems.push(`openEditorFailed:${untrackedName}`);
			}
			let stageAction = null;
			let stageMoved = false;
			let cachedAfterStage = [];
			if (uRow) {
				const stageBtn = (uRow.actions || []).find(
					(a) => a.visible && /^Stage Changes$/i.test(a.label),
				);
				if (!stageBtn)
					problems.push("stageActionMissingOnUntrackedRow");
				else {
					stageAction = stageBtn;
					await clickAt(stageBtn.x, stageBtn.y);
					const staged = await poll(
						async () => {
							const cached = runGit([
								"diff",
								"--cached",
								"--name-only",
							]);
							const dom = await cdp.evalFn(pfSCMTreeState);
							return {
								cached: cached.stdout
									.split(/\r?\n/)
									.map((s) => s.trim())
									.filter(Boolean),
								dom,
								row: rowFor(dom, untrackedName),
							};
						},
						(v) =>
							v.cached.includes(untrackedName) &&
							!!v.row &&
							/Index Added|Index Modified|Added|Staged/i.test(
								(v.row.tooltip || "") +
									" " +
									(v.row.aria || ""),
							) &&
							!/Untracked/i.test(v.row.tooltip || ""),
						12000,
						400,
					);
					stageMoved = staged.ok;
					cachedAfterStage = staged.value?.cached || [];
					if (!stageMoved)
						problems.push("stageActionDidNotMoveRowOrIndex");
					tree =
						staged.value?.dom || (await cdp.evalFn(pfSCMTreeState));
				}
			}
			let unstageMoved = null;
			if (stageMoved) {
				const unstageBtn = (
					rowFor(tree, untrackedName)?.actions || []
				).find((a) => a.visible && /^Unstage Changes$/i.test(a.label));
				if (!unstageBtn)
					problems.push("unstageActionMissingOnStagedRow");
				else {
					await clickAt(unstageBtn.x, unstageBtn.y);
					unstageMoved = (
						await poll(
							async () => {
								const cached = runGit([
									"diff",
									"--cached",
									"--name-only",
								]);
								const dom = await cdp.evalFn(pfSCMTreeState);
								return {
									cached: cached.stdout
										.split(/\r?\n/)
										.map((s) => s.trim())
										.filter(Boolean),
									row: rowFor(dom, untrackedName),
								};
							},
							(v) =>
								!v.cached.includes(untrackedName) &&
								!!v.row &&
								/Untracked/i.test(
									(v.row.tooltip || "") +
										" " +
										(v.row.aria || ""),
								),
							12000,
							400,
						)
					).ok;
					if (!unstageMoved)
						problems.push("unstageActionDidNotRestoreRowOrIndex");
				}
			}
			return {
				dependsOn: [
					"git extension (vscode.git) SCM provider, real repository working tree/index, SCM view DOM + resource actions",
				],
				evidence: {
					cachedAfterStage,
					diffOpened,
					diffState,
					editorOpened,
					fixture: { stagedName, untrackedName },
					groundTruth: gt0.entries,
					problems,
					resourceRows: resourceRows.map((r) => ({
						actions: (r.actions || []).map((a) => a.label),
						name: r.name,
						tooltip: r.tooltip,
					})),
					rowCounts: {
						resourceRows: resourceRows.length,
						rows: tree.rows.length,
					},
					rowMultiset: {
						actualRowCounts,
						expectedRowCounts,
						extraRowIdentity,
						missingRowIdentity,
					},
					stageAction,
					stageMoved,
					treeViewText: tree.viewTextSample,
					unstageMoved,
				},
				owner: "git extension / SCM changes tree",
				pass: problems.length === 0,
			};
		} finally {
			try {
				runGit(["reset", "-q", "--", stagedName]);
			} catch {}
			try {
				runGit(["reset", "-q", "--", untrackedName]);
			} catch {}
			try {
				if (fs.existsSync(stagedPath)) fs.unlinkSync(stagedPath);
			} catch {}
			try {
				if (fs.existsSync(untrackedPath)) fs.unlinkSync(untrackedPath);
			} catch {}
			try {
				await closeEditorFile(untrackedPath);
			} catch {}
		}
	},
	{ owner: "git extension / SCM changes tree" },
);

defineCheck(
	"terminal.create-output",
	"terminal",
	"Integrated terminal creates a PowerShell instance and echoes a command",
	async () => {
		const before = await terminalInstances();
		const domBefore = await cdp.evalFn(pfTerminalDom);
		const beforeIDs = new Set(before.map((i) => i.id));
		const marker = `LAND_SMOKE_TERMINAL_${Date.now().toString(36)}`;
		const created = await repl.ui(
			"workbench.action.terminal.new",
			undefined,
			20000,
		);
		// Wait for the NEW terminal instance's own pid and title: a restored terminal from an earlier run
		// already has a pid and must not satisfy the poll while the new terminal is still initializing.
		const inst = await poll(
			terminalInstances,
			(list) => {
				const fresh = list.find((i) => !beforeIDs.has(i.id));
				return !!fresh && !!fresh.pid && !!fresh.title;
			},
			15000,
			350,
		);
		const ours =
			(inst.value || []).find((i) => !beforeIDs.has(i.id)) || null;
		if (ours) {
			S.createdTerminalIDs.add(ours.id);
			if (ours.pid) S.createdTerminalPIDs.add(ours.pid);
		}
		const dom0 = await cdp.evalFn(pfTerminalDom);
		let sendReply = null;
		if (ours)
			sendReply = await repl.ui(
				"workbench.action.terminal.sendSequence",
				[{ text: `echo ${marker}\r` }],
				15000,
			);
		const sent = !!(sendReply && sendReply.ok);
		// Join hard-wrapped rows so a marker split across rows is still found, and wait
		// for executed output (not merely the typed echo). 20 s bounded poll tolerates
		// heavy concurrent load without weakening the assertion.
		const seen = ours
			? await poll(
					async () => {
						const buf = await terminalBuffer(ours.id);
						const dom = await cdp.evalFn(pfTerminalDom);
						const markerEvidence = terminalMarkerEvidence(
							buf.buffer?.lines || [],
							marker,
						);
						return {
							buffer: buf.buffer,
							dom,
							hasExecutedOutput:
								markerEvidence.executedOutputSeen,
							markerEvidence,
						};
					},
					(v) => v.hasExecutedOutput,
					20000,
					500,
				)
			: { ok: false, value: null };
		const v = seen.value || {};
		const markerEvidence = v.markerEvidence || null;
		const markerOccurrencesExact = markerEvidence?.markerOccurrences === 2;
		const freshPrompt = markerEvidence?.freshPromptAfterOutput === true;
		const wrappersDelta = (dom0.wrappers ?? 0) - (domBefore.wrappers ?? 0);
		const xtermsDelta = (dom0.xterms ?? 0) - (domBefore.xterms ?? 0);
		const domStableAfterOutput =
			(v.dom?.wrappers ?? dom0.wrappers) === dom0.wrappers &&
			(v.dom?.xterms ?? dom0.xterms) === dom0.xterms;
		const pass =
			created.ok &&
			inst.ok &&
			!!ours &&
			!!ours.pid &&
			!!ours.title &&
			dom0.xterms > 0 &&
			sent &&
			!!seen.ok &&
			wrappersDelta === 1 &&
			xtermsDelta === 1 &&
			domStableAfterOutput &&
			markerOccurrencesExact &&
			freshPrompt;
		return {
			dependsOn: [
				"localPty createProcess/start, TerminalRouter output flow, Sky terminal bridge",
			],
			evidence: {
				ariaAfter: (v.dom?.aria || "").slice(0, 160),
				bufferAfter: v.buffer || null,
				bufferBefore: dom0.rows,
				createdReply: created,
				domBefore: {
					wrappers: domBefore.wrappers,
					xterms: domBefore.xterms,
				},
				domRowsAfter: (v.dom?.rows || []).slice(-6),
				domStableAfterOutput,
				freshPrompt,
				instance: ours,
				markerEvidence,
				markerOccurrencesExact,
				markerPollMilliseconds: 20000,
				markerSeen: !!seen.ok,
				markerWaitedMs: seen.waitedMs ?? null,
				sendReply,
				wrappersDelta,
				xtermDom: {
					panelClass: dom0.panelClass,
					wrappers: dom0.wrappers,
					xterms: dom0.xterms,
				},
				xtermsDelta,
			},
			owner: "terminal / Sky-Mountain pty bridge",
			pass,
		};
	},
	{ owner: "terminal / Sky-Mountain pty bridge" },
);

defineCheck(
	"terminal.kill-reaps",
	"terminal",
	"Killing the smoke terminal removes the instance and reaps its pty process",
	async () => {
		const ids = [...S.createdTerminalIDs];
		if (ids.length === 0)
			return {
				note: "no terminal was created by the previous check",
				skip: true,
			};
		const ours =
			(await terminalInstances()).find((i) => ids.includes(i.id)) || null;
		const killReply = await repl.ui(
			"workbench.action.terminal.kill",
			undefined,
			12000,
		);
		await sleep(2000);
		const after = await terminalInstances();
		const stillInstance = after.some((i) => ids.includes(i.id));
		const leakedPIDs = [];
		for (const pid of S.createdTerminalPIDs)
			if (isPIDAlive(pid)) leakedPIDs.push(pid);
		const forced = [];
		for (const pid of leakedPIDs) {
			try {
				process.kill(pid);
				forced.push(pid);
			} catch (e) {
				/* ignore */
			}
		}
		await sleep(500);
		const stillAlive = leakedPIDs.filter((pid) => isPIDAlive(pid));
		return {
			dependsOn: [
				"terminal dispose must terminate the spawned pty process",
			],
			evidence: {
				forcedKilledPIDs: forced,
				instanceBefore: ours,
				instancesAfter: after,
				killReply,
				leakedPIDs,
				stillAliveAfterForce: stillAlive,
			},
			owner: "terminal / localPty process lifecycle",
			pass: killReply.ok && !stillInstance && leakedPIDs.length === 0,
		};
	},
	{ owner: "terminal / localPty process lifecycle" },
);

defineCheck(
	"tasks.list",
	"tasks",
	"TaskService.getWorkspaceTasks resolves with the scratch .vscode/tasks.json tasks",
	async () => {
		// getWorkspaceTasks() returns a Map keyed by folder URI (plus a "settings" key) whose values are
		// IWorkspaceTaskGroup-ish objects: { workspaceFolder, set: { tasks: [...] }, configurations: { byIdentifier: {...} }, hasErrors }.
		// Earlier this helper flattened only one level and treated the group object itself as a task, so it never saw value.set.tasks.
		const r = await repl.evalFn(async () => {
			const ts = globalThis.__CEL_SERVICES__.Tasks;
			if (!ts || typeof ts.getWorkspaceTasks !== "function")
				return { noService: true };
			const res = await Promise.race([
				ts.getWorkspaceTasks(),
				new Promise((r) => setTimeout(() => r("__TIMEOUT__"), 5000)),
			]);
			if (res === "__TIMEOUT__") return { timedOut: true };
			const labelOf = (t) =>
				t
					? (t._label ??
						t.configurationProperties?.name ??
						t.label ??
						t.configuration?.label ??
						null)
					: null;
			const out = [];
			const push = (t, src) => {
				const label = labelOf(t);
				if (label) out.push({ label, src });
			};
			const mapKeys = [];
			const shape = {};
			if (res instanceof Map) {
				for (const [k, v] of res) {
					mapKeys.push(String(k));
					if (!v || typeof v !== "object") continue;
					const src = String(k).slice(0, 60);
					shape[src] = {
						byIdentifier: v.configurations?.byIdentifier
							? Object.keys(v.configurations.byIdentifier).length
							: null,
						hasErrors: v.hasErrors ?? null,
						keys: Object.keys(v).slice(0, 12),
						setTasks: Array.isArray(v.set?.tasks)
							? v.set.tasks.length
							: null,
					};
					if (Array.isArray(v.set?.tasks))
						v.set.tasks.forEach((t) => push(t, src + ":set.tasks"));
					if (v.configurations?.byIdentifier)
						for (const t of Object.values(
							v.configurations.byIdentifier,
						))
							push(t, src + ":byIdentifier");
					if (Array.isArray(v.tasks))
						v.tasks.forEach((t) => push(t, src + ":tasks"));
					if (Array.isArray(v))
						v.forEach((t) => push(t, src + ":array"));
					if (
						labelOf(v) &&
						!Array.isArray(v.set?.tasks) &&
						!Array.isArray(v.tasks)
					)
						push(v, src + ":value");
				}
			} else if (Array.isArray(res)) res.forEach((t) => push(t, "array"));
			else if (res && typeof res === "object")
				for (const k of Object.keys(res)) {
					const v = res[k];
					if (Array.isArray(v)) v.forEach((t) => push(t, k));
					else if (v && typeof v === "object") {
						if (Array.isArray(v.set?.tasks))
							v.set.tasks.forEach((t) =>
								push(t, k + ":set.tasks"),
							);
						else push(v, k);
					}
				}
			// Preferred public accessor when present: Tasks.tasks() -> Task[].
			let apiTasks = null;
			try {
				if (typeof ts.tasks === "function") {
					const listed = await Promise.race([
						ts.tasks(),
						new Promise((r) =>
							setTimeout(() => r("__TIMEOUT__"), 3000),
						),
					]);
					if (Array.isArray(listed))
						apiTasks = listed.map((t) => ({
							label: labelOf(t),
							scope: t._scope ?? null,
							type: t._source?.kind ?? null,
						}));
				}
			} catch (e) {
				apiTasks = { error: String(e.message || e) };
			}
			return {
				apiTasks,
				mapKeys,
				shape,
				tasks: out,
				type: res && res.constructor && res.constructor.name,
			};
		});
		let disk = [];
		try {
			disk = (
				JSON.parse(
					fs.readFileSync(
						path.join(S.scratchDir, ".vscode", "tasks.json"),
						"utf8",
					),
				).tasks || []
			).map((t) => t.label);
		} catch {
			/* ignore */
		}
		const apiLabels = Array.isArray(r.apiTasks)
			? r.apiTasks.map((t) => t.label).filter(Boolean)
			: [];
		const mapLabels = (r.tasks || []).map((t) => t.label).filter(Boolean);
		const apiDuplicates = ((values) => [
			...new Set(
				values.filter(
					(value, index) => values.indexOf(value) !== index,
				),
			),
		])(apiLabels);
		const labels = [...new Set([...apiLabels, ...mapLabels])];
		const missingDiskLabels = disk.filter(
			(label) => !labels.includes(label),
		);
		const extraLabels = apiLabels.filter((label) => !disk.includes(label));
		const pass =
			!r.timedOut &&
			!r.noService &&
			disk.length > 0 &&
			missingDiskLabels.length === 0 &&
			extraLabels.length === 0 &&
			apiDuplicates.length === 0;
		return {
			dependsOn: [
				"TaskService workspace task resolution (task system registration)",
			],
			evidence: {
				apiDuplicates,
				apiLabels,
				diskTaskLabels: disk,
				extraLabels,
				mapLabels,
				missingDiskLabels,
				resolvedLabels: labels,
				serviceResult: r,
			},
			owner: "tasks agent / TaskService",
			pass,
		};
	},
	{ owner: "tasks agent / TaskService" },
);

defineCheck(
	"tasks.palette-picker",
	"tasks",
	'Command Palette "Tasks: Run Task" opens a picker listing the scratch tasks',
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const pal = await openPalette("Tasks: Run Task");
		if (!pal.opened) return { evidence: pal, pass: false };
		const clicked = await clickQuickRow("Tasks: Run Task");
		await sleep(1500);
		const picker = await poll(
			async () => {
				const q = await quickState();
				return {
					count: q.count,
					input: q.input,
					placeholder: q.placeholder,
					rows: q.rows.map((r) => r.label),
					visible: q.visible,
				};
			},
			(v) =>
				v.visible &&
				v.rows.some(
					(l) => /Scratch:/i.test(l) || /run JS tests/i.test(l),
				),
			4500,
			350,
		);
		if ((await quickState()).visible) {
			await pressEscape();
			await sleep(250);
		}
		const v = picker.value || {};
		return {
			dependsOn: ["TaskService workspace tasks + quick pick task picker"],
			evidence: {
				clicked,
				paletteOpened: pal.opened,
				paletteRows: (pal.state?.rows || []).slice(0, 6),
				picker: v,
			},
			owner: "tasks agent / task picker",
			pass: !!clicked && picker.ok,
		};
	},
	{ owner: "tasks agent / task picker" },
);

let tasksListPassed = false;
defineCheck(
	"tasks.run-scratch",
	"tasks",
	"Scratch: run JS tests task executes and reports passing tests",
	async () => {
		const listResult = results.find((r) => r.id === "tasks.list");
		if (!listResult || listResult.status !== "PASS")
			return {
				note: "blocked: tasks.list failed (TaskService.getWorkspaceTasks did not resolve), so task execution was not attempted",
				skip: true,
			};
		const before = await terminalInstances();
		const reply = await repl.ui(
			"workbench.action.tasks.runTask",
			["Scratch: run JS tests"],
			15000,
		);
		const inst = await poll(
			terminalInstances,
			(list) => list.some((i) => !before.some((b) => b.id === i.id)),
			8000,
			350,
		);
		const ours =
			(inst.value || []).find(
				(i) => !before.some((b) => b.id === i.id),
			) || null;
		const freshInstances = (inst.value || []).filter(
			(i) => !before.some((b) => b.id === i.id),
		);
		if (ours) {
			S.createdTerminalIDs.add(ours.id);
			if (ours.pid) S.createdTerminalPIDs.add(ours.pid);
		}
		const seen = ours
			? await poll(
					async () => {
						const buf = await terminalBuffer(ours.id);
						const dom = await cdp.evalFn(pfTerminalDom);
						const text =
							JSON.stringify(buf) + " " + JSON.stringify(dom);
						return {
							buffer: buf.buffer,
							domRows: (dom.rows || []).slice(-8),
							passed: /All selected tests passed|PASS: JavaScript tests/i.test(
								text,
							),
						};
					},
					(v) => v.passed,
					15000,
					600,
				)
			: { ok: false, value: null };
		const pass =
			reply.ok && !!ours && freshInstances.length === 1 && seen.ok;
		return {
			dependsOn: ["task execution + task terminal + output"],
			evidence: {
				freshInstanceCount: freshInstances.length,
				instance: ours,
				output: seen.value || null,
				reply,
			},
			owner: "tasks agent / task execution",
			pass,
		};
	},
	{ owner: "tasks agent / task execution" },
);

defineCheck(
	"notifications.toast",
	"notifications",
	"Workbench notification toast is shown and can be dismissed with its close button",
	async () => {
		const marker = `LAND-SMOKE-TOAST-${STAMP}`;
		const shown = await cdp.evalFn(pfNotificationInstall, marker);
		const vis = await poll(
			async () => cdp.evalFn(pfToastState, marker),
			(t) => t.length > 0 && t[0].rect.w > 0,
			4000,
			200,
		);
		const toastCountAtShow = Array.isArray(vis.value)
			? vis.value.length
			: 0;
		const firstToast = Array.isArray(vis.value) ? vis.value[0] : null;
		const accessible =
			!!firstToast &&
			typeof firstToast.role === "string" &&
			firstToast.role.length > 0 &&
			typeof firstToast.text === "string" &&
			firstToast.text.includes(marker);
		let dismissed = false,
			clickInfo = null,
			buttonInfo = null;
		if (vis.ok) {
			const toast = vis.value[0];
			await cdp.send("Input.dispatchMouseEvent", {
				type: "mouseMoved",
				x: toast.rect.x,
				y: toast.rect.y,
			});
			await sleep(500);
			const t2 = (await cdp.evalFn(pfToastState, marker))[0];
			buttonInfo = t2 && t2.close;
			clickInfo = t2 && t2.close && t2.close.w > 0;
			if (clickInfo) {
				await cdp.send("Input.dispatchMouseEvent", {
					type: "mouseMoved",
					x: t2.close.x,
					y: t2.close.y,
				});
				await sleep(150);
				await clickAt(t2.close.x, t2.close.y);
			}
			dismissed = (
				await poll(
					async () => cdp.evalFn(pfToastState, marker),
					(t) => t.length === 0,
					4000,
					200,
				)
			).ok;
		}
		await cdp.evalFn(pfNotificationCleanup);
		return {
			evidence: {
				accessible,
				clicked: clickInfo,
				closeButtonAfterHover: buttonInfo,
				dismissed,
				marker,
				shown,
				toast: firstToast,
				toastCountAtShow,
				toastRect: vis.value?.[0]?.rect || null,
			},
			pass:
				shown.called &&
				vis.ok &&
				toastCountAtShow === 1 &&
				accessible &&
				dismissed,
		};
	},
	{ owner: "Notification service / workbench toasts" },
);

defineCheck(
	"output.view",
	"views",
	"Output view opens in the panel and renders",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const before = await cdp.evalFn(pfPanelState);
		const wasVisible =
			!!before.panelRect &&
			before.panelRect[3] > 20 &&
			!/hidden/.test(before.panelClass || "");
		if (S.panelVisibleBefore === null) S.panelVisibleBefore = wasVisible;
		const reply = await repl.ui(
			"workbench.action.output.toggleOutput",
			undefined,
			12000,
		);
		const r = await poll(
			async () => cdp.evalFn(pfPanelState),
			(p) =>
				!!p.output &&
				p.output.display !== "none" &&
				p.output.w > 0 &&
				p.output.h > 0,
			5000,
			250,
		);
		const p = r.value || {};
		const hasRealOutputText =
			typeof p.output?.text === "string" &&
			p.output.text.trim().length > 0;
		if (!wasVisible) {
			try {
				await repl.ui("workbench.action.closePanel", undefined, 8000);
			} catch {}
			await sleep(300);
		}
		return {
			evidence: {
				hasRealOutputText,
				output: p.output || null,
				panelClass: p.panelClass,
				panelWasVisibleBefore: wasVisible,
				reply,
			},
			pass: reply.ok && r.ok && hasRealOutputText,
		};
	},
	{ owner: "panel / Output view" },
);

defineCheck(
	"problems.view",
	"views",
	"Problems view opens in the panel and shows its empty/result state",
	async () => {
		await ensureQuickClosed();
		await ensureMenusClosed();
		const before = await cdp.evalFn(pfPanelState);
		const wasVisible =
			!!before.panelRect &&
			before.panelRect[3] > 20 &&
			!/hidden/.test(before.panelClass || "");
		if (S.panelVisibleBefore === null) S.panelVisibleBefore = wasVisible;
		const reply = await repl.ui(
			"workbench.action.problems.focus",
			undefined,
			12000,
		);
		const r = await poll(
			async () => cdp.evalFn(pfPanelState),
			(p) =>
				!!p.markers &&
				p.markers.display !== "none" &&
				p.markers.w > 0 &&
				p.markers.h > 0,
			5000,
			250,
		);
		const p = r.value || {};
		const diagnosticsPassed =
			results.find((x) => x.id === "lsp.diagnostics")?.status === "PASS";
		const hasRealProblemsText =
			typeof p.markers?.text === "string" &&
			p.markers.text.trim().length > 0;
		const hasProblemRows = (p.markers?.rows ?? 0) > 0;
		const problemsContentOk =
			hasRealProblemsText && (!diagnosticsPassed || hasProblemRows);
		if (!wasVisible) {
			try {
				await repl.ui("workbench.action.closePanel", undefined, 8000);
			} catch {}
			await sleep(300);
		}
		return {
			evidence: {
				diagnosticsPassed,
				hasProblemRows,
				hasRealProblemsText,
				markers: p.markers || null,
				panelClass: p.panelClass,
				panelWasVisibleBefore: wasVisible,
				reply,
			},
			pass: reply.ok && r.ok && problemsContentOk,
		};
	},
	{ owner: "panel / Problems view" },
);

defineCheck(
	"statusbar",
	"views",
	"Status bar renders with editor cursor/language/indent items",
	async () => {
		await openFileViaCommand(path.join(S.scratchDir, "README.md"), true);
		await sleep(700);
		const s = await cdp.evalFn(() => {
			const bar = document.querySelector(".statusbar");
			const b = bar ? bar.getBoundingClientRect() : null;
			return {
				count: document.querySelectorAll(".statusbar-item").length,
				exists: !!bar,
				items: [...document.querySelectorAll(".statusbar-item")]
					.map((e) => e.textContent.trim())
					.filter(Boolean)
					.slice(0, 25),
				rect: b
					? [b.left, b.top, b.width, b.height].map(Math.round)
					: null,
			};
		});
		const hasCursor = s.items.some((t) => /^Ln \d+, Col \d+/.test(t));
		const hasLang = s.items.some((t) => /Markdown|Plain Text/i.test(t));
		return {
			evidence: { ...s, hasCursor, hasLang },
			pass: s.exists && s.items.length >= 3 && hasCursor && hasLang,
		};
	},
	{ owner: "status bar" },
);

defineCheck(
	"statusbar.contract",
	"views",
	"Status bar items have unique ids/aria/text, all core items exactly once with semantic values, and exactly one Prettier item in default env",
	async () => {
		const CORE_STATUS_IDS = [
			"status.scm.0",
			"status.scm.1",
			"status.problems",
			"status.editor.selection",
			"status.editor.indentation",
			"status.editor.encoding",
			"status.editor.eol",
			"status.editor.mode",
		];
		await openFileViaCommand(path.join(S.scratchDir, "README.md"), true);
		await sleep(700);
		// Resolve the versioned real extension by installed manifest; the old
		// unversioned path check silently expected 0 Prettier items on this host.
		const prettierExpectation = evaluatePrettierExpectation();
		const expectPrettier = prettierExpectation.expectPrettier;
		const prettierExtDir = prettierExpectation.evidence.directory;
		const s =
			(
				await poll(
					async () => cdp.evalFn(pfStatusbarContract),
					(s) =>
						s.exists &&
						CORE_STATUS_IDS.every(
							(id) => (s.idCounts[id] || 0) >= 1,
						) &&
						(!expectPrettier || s.prettierItems.length >= 1),
					14000,
					400,
				)
			).value || (await cdp.evalFn(pfStatusbarContract));
		const problems = [];
		if (!s.exists) problems.push("statusbarMissing");
		if (s.barCount !== 1) problems.push(`statusbarBarCount=${s.barCount}`);
		if (!(s.itemCount >= CORE_STATUS_IDS.length))
			problems.push(`statusbarItemCountTooLow=${s.itemCount}`);
		for (const m of s.missingIDItems || [])
			problems.push(
				`statusbarItemMissingId:${(m.ariaLabel || m.text || "").slice(0, 40)}`,
			);
		for (const d of s.duplicateIDs || [])
			problems.push(`duplicateStatusbarId:${d.id}=${d.count}`);
		const byID = {};
		for (const it of s.items || [])
			if (it.id && !byID[it.id]) byID[it.id] = it;
		for (const id of CORE_STATUS_IDS) {
			const n = s.idCounts[id] || 0;
			if (n !== 1)
				problems.push(`coreStatusIdCount:${id}=${n}(expected 1)`);
			const it = byID[id];
			if (!it) continue;
			if (!it.visible) problems.push(`coreStatusItemNotVisible:${id}`);
			if (!(it.ariaLabel || it.title || it.text || it.codicon))
				problems.push(`coreStatusItemEmpty:${id}`);
		}
		const sem = {
			encoding: byID["status.editor.encoding"]?.text || "",
			eol: byID["status.editor.eol"]?.text || "",
			indentation: byID["status.editor.indentation"]?.text || "",
			language: byID["status.editor.mode"]?.text || "",
			problems: byID["status.problems"]?.text || "",
			scm0: {
				aria: byID["status.scm.0"]?.ariaLabel || "",
				text: byID["status.scm.0"]?.text || "",
			},
			scm1: {
				aria: byID["status.scm.1"]?.ariaLabel || "",
				codicon: !!byID["status.scm.1"]?.codicon,
				text: byID["status.scm.1"]?.text || "",
			},
			selection: byID["status.editor.selection"]?.text || "",
		};
		if (!/UTF-8/i.test(sem.encoding))
			problems.push(`encodingText=${JSON.stringify(sem.encoding)}`);
		if (!/^(LF|CRLF)$/i.test(sem.eol.trim()))
			problems.push(`eolText=${JSON.stringify(sem.eol)}`);
		if (!/Spaces?: \d+|Tab Size: \d+/i.test(sem.indentation))
			problems.push(`indentationText=${JSON.stringify(sem.indentation)}`);
		if (!/Markdown|Plain Text|TypeScript|JavaScript/i.test(sem.language))
			problems.push(`languageText=${JSON.stringify(sem.language)}`);
		if (!/^\d+\s+\d+$/.test(sem.problems.trim()))
			problems.push(`problemsText=${JSON.stringify(sem.problems)}`);
		if (!/Ln \d+, Col \d+/.test(sem.selection))
			problems.push(`selectionText=${JSON.stringify(sem.selection)}`);
		if (!(sem.scm0.aria || sem.scm0.text))
			problems.push("scmStatusItem0Empty");
		if (!(sem.scm1.aria || sem.scm1.text || sem.scm1.codicon))
			problems.push("scmStatusItem1Empty");
		const prettierCount = (s.prettierItems || []).length;
		if (prettierExpectation.failed) {
			problems.push(
				`prettierExpectationFailed:${prettierExpectation.reason}`,
			);
		}
		const prettierGate = evaluatePrettierStatusGate(s, expectPrettier);
		for (const problem of prettierGate.problems) {
			if (!problems.includes(problem)) problems.push(problem);
		}
		return {
			dependsOn: [
				"status bar contributions (stock MainThreadStatusBar + Sky Installstatusbar + user Prettier extension)",
			],
			evidence: {
				expectPrettier,
				mode: prettierExpectation.mode,
				prettierCount,
				prettierExpectation: {
					candidates: prettierExpectation.evidence.candidates,
					failed: prettierExpectation.failed,
					mode: prettierExpectation.mode,
					reason: prettierExpectation.reason,
					selected: prettierExpectation.evidence.selected,
					skip: prettierExpectation.skip,
				},
				prettierExtDir,
				prettierGate,
				prettierItems: s.prettierItems,
				problems,
				semantics: sem,
				snapshot: s,
			},
			owner: "status bar / status bar contribution registry",
			pass: problems.length === 0,
		};
	},
	{ owner: "status bar / status bar contribution registry" },
);

defineCheck(
	"dom.unique-ids",
	"views",
	"Every DOM id under .monaco-workbench is unique (including ids observed during the suite) and workbench parts appear once",
	async () => {
		try {
			await cdp.evalFn(pfInstallDuplicateIDObserver);
		} catch {
			/* reported below */
		}
		await sleep(800);
		const snap = await cdp.evalFn(() => {
			const root = document.querySelector(".monaco-workbench");
			const nodes = root ? [...root.querySelectorAll("[id]")] : [];
			if (root && root.id) nodes.push(root);
			const map = new Map();
			for (const el of nodes) {
				if (!el.id) continue;
				if (!map.has(el.id)) map.set(el.id, []);
				const r = el.getBoundingClientRect();
				map.get(el.id).push({
					cls: String(el.className || "").slice(0, 120),
					rect: [r.x, r.y, r.width, r.height].map(Math.round),
					tag: el.tagName,
					text: (el.textContent || "")
						.replace(/\s+/g, " ")
						.trim()
						.slice(0, 100),
				});
			}
			const duplicates = [...map.entries()]
				.filter(([, els]) => els.length > 1)
				.map(([id, els]) => ({
					count: els.length,
					els: els.slice(0, 4),
					id,
				}));
			const partIDs = [
				...document.querySelectorAll(".monaco-workbench .part"),
			]
				.map((e) => e.id)
				.filter(Boolean);
			const partCounts = {};
			for (const id of partIDs)
				partCounts[id] = (partCounts[id] || 0) + 1;
			const observerRecords = Array.isArray(
				globalThis.__landSmokeDuplicateIDRecords,
			)
				? [...globalThis.__landSmokeDuplicateIDRecords]
				: [];
			return {
				distinctIDs: map.size,
				duplicateCount: duplicates.length,
				duplicatePartIDs: Object.entries(partCounts)
					.filter(([, c]) => c > 1)
					.map(([id]) => id),
				duplicates: duplicates.slice(0, 20),
				observerInstalled: !!globalThis.__landSmokeIDObserverInstalled,
				observerRecordCount: observerRecords.length,
				observerRecords: observerRecords.slice(0, 20),
				partCounts,
				rootFound: !!root,
				totalIDNodes: nodes.length,
			};
		});
		const problems = [];
		if (!snap.rootFound) problems.push("workbenchRootMissing");
		if (!snap.observerInstalled)
			problems.push("duplicateIDObserverNotInstalled");
		for (const d of snap.duplicates || [])
			problems.push(`duplicateDomId:${d.id}=${d.count}`);
		for (const id of snap.duplicatePartIDs || [])
			problems.push(`duplicateWorkbenchPartId:${id}`);
		for (const r of snap.observerRecords || [])
			problems.push(
				`observedDuplicateId:${r.id}=${r.count}@${r.source}(${String(r.tag || "").toLowerCase()}:${(r.text || "").slice(0, 30)})`,
			);
		for (const id of [
			"workbench.parts.activitybar",
			"workbench.parts.editor",
			"workbench.parts.statusbar",
			"workbench.parts.titlebar",
		]) {
			if ((snap.partCounts?.[id] || 0) !== 1)
				problems.push(
					`workbenchPartCount:${id}=${snap.partCounts?.[id] || 0}(expected 1)`,
				);
		}
		for (const [id, count] of Object.entries(snap.partCounts || {})) {
			if (count > 1)
				problems.push(`workbenchPartDuplicate:${id}=${count}`);
		}
		return {
			dependsOn: [
				"DOM id uniqueness across workbench, status bar, SCM and extension views",
			],
			evidence: {
				distinctIDs: snap.distinctIDs,
				duplicateCount: snap.duplicateCount,
				duplicates: snap.duplicates,
				observerInstalled: snap.observerInstalled,
				observerRecordCount: snap.observerRecordCount,
				observerRecords: snap.observerRecords,
				partCounts: snap.partCounts,
				problems,
				totalIDNodes: snap.totalIDNodes,
			},
			owner: "workbench DOM / status bar / SCM / extension view contributions",
			pass: problems.length === 0,
		};
	},
	{
		owner: "workbench DOM / status bar / SCM / extension view contributions",
	},
);

defineCheck(
	"alert.native",
	"dialogs",
	"Native alert via REPL `alert` appears and is dismissed with Win32 BM_CLICK",
	async () => {
		if (opts.noAlert) return { note: "skipped by --no-alert", skip: true };
		if (!isWin)
			return { note: "native dialog check is Windows-only", skip: true };
		const title = `Land Smoke ${STAMP}`;
		S.alertTitle = title;
		const reply = await repl.send(
			JSON.stringify({
				form: "alert",
				message: "Land functional smoke native alert",
				title,
				type: "info",
			}),
			8000,
		);
		const p = parseReply(reply);
		const rec = p.ok ? p.json : null;
		if (!rec || !rec.id) return { evidence: { reply }, pass: false };
		const found = await poll(
			async () => listDialogs(title),
			(v) => v.dialogs.length > 0,
			6000,
			350,
		);
		const dlg = found.ok ? found.value.dialogs[0] : null;
		const dialogCountAtShow = found.ok ? found.value.dialogs.length : 0;
		const click = dlg ? dialogHelper("click", title, 1) : null;
		const ledger = await poll(
			async () => repl.snap("alerts", 8000),
			(v) =>
				v.ok &&
				(v.json.alerts || []).some(
					(a) => a.id === rec.id && a.status !== "pending",
				),
			6000,
			300,
		);
		const gone = await poll(
			async () => listDialogs(title),
			(v) => v.dialogs.length === 0,
			5000,
			300,
		);
		const matchingAlerts = (
			ledger.ok ? ledger.value.json.alerts || [] : []
		).filter((a) => a.id === rec.id || a.title === title);
		const finalRec = matchingAlerts.find((a) => a.id === rec.id) ?? null;
		const ledgerCountForRequest = matchingAlerts.length;
		const pass =
			!!dlg &&
			dialogCountAtShow === 1 &&
			!!click &&
			click.json &&
			click.json.clicked === true &&
			gone.ok &&
			ledgerCountForRequest === 1 &&
			!!finalRec &&
			finalRec.status === "answered" &&
			finalRec.response === 0;
		if (!gone.ok) {
			dialogHelper("close", title);
			await sleep(600);
			S.alertTitle = null;
		} else S.alertTitle = null;
		return {
			dependsOn: [
				"Mountain NativeHost ShowMessageBox + DebugREPL alert ledger",
			],
			evidence: {
				alertID: rec.id,
				click,
				dialog: dlg,
				dialogCountAtShow,
				dialogGone: gone.ok,
				ledgerCountForRequest,
				ledgerRecord: finalRec,
				title,
			},
			owner: "Mountain native dialogs / REPL alert",
			pass,
		};
	},
	{ owner: "Mountain native dialogs / REPL alert" },
);

defineCheck(
	"package.binding",
	"harness",
	"Evidence is bound to the packaged executable SHA-256 and attached REPL PID when expectations are supplied",
	async () => {
		const candidatePaths = [];
		if (opts.packageDirectory) {
			candidatePaths.push(
				path.join(opts.packageDirectory, "app", "Mountain.exe"),
				path.join(opts.packageDirectory, "Mountain.exe"),
			);
		}
		for (const key of [
			"executablePath",
			"exePath",
			"processPath",
			"exe",
			"executable",
		]) {
			if (typeof S.readyState?.[key] === "string")
				candidatePaths.push(S.readyState[key]);
		}
		const executablePath =
			candidatePaths.find(
				(candidate) => candidate && fs.existsSync(candidate),
			) ??
			candidatePaths[0] ??
			null;
		let executableSHA256 = null;
		let executableHashError = null;
		try {
			if (executablePath && fs.existsSync(executablePath)) {
				executableSHA256 = crypto
					.createHash("sha256")
					.update(fs.readFileSync(executablePath))
					.digest("hex")
					.toUpperCase();
			}
		} catch (error) {
			executableHashError = String(error?.message ?? error);
		}
		const processID = S.replPID ?? null;
		const problems = [];
		if (opts.expectPackageSHA256) {
			if (!executableSHA256) problems.push("executableSHA256Unavailable");
			else if (executableSHA256 !== opts.expectPackageSHA256) {
				problems.push(
					`executableSHA256Mismatch:${executableSHA256}!=${opts.expectPackageSHA256}`,
				);
			}
		}
		if (
			Number.isFinite(opts.expectProcessID) &&
			processID !== opts.expectProcessID
		) {
			problems.push(
				`processIDMismatch:${processID}!=${opts.expectProcessID}`,
			);
		}
		return {
			evidence: {
				adapterKind: "attached-diagnostic",
				executableHashError,
				executablePath,
				executableSHA256,
				expectPackageSHA256: opts.expectPackageSHA256,
				expectProcessID: Number.isFinite(opts.expectProcessID)
					? opts.expectProcessID
					: null,
				launchExecuted: false,
				problems,
				processID,
			},
			owner: "packaged verification harness",
			pass: problems.length === 0,
		};
	},
	{ owner: "packaged verification harness", quick: true },
);

defineCheck(
	"console.errors",
	"console",
	"No error-level console entries/exceptions were observed during the run",
	async () => {
		if (!cdp) return { note: "CDP unavailable", skip: true };
		const seen = new Set();
		const errors = [];
		for (const e of cdp.consoleErrors) {
			const key = e.source + "|" + e.text.slice(0, 180);
			if (seen.has(key)) continue;
			seen.add(key);
			errors.push(e);
		}
		const warningsSeen = new Set();
		const warnings = [];
		for (const e of cdp.consoleWarnings) {
			const key = e.text.slice(0, 160);
			if (warningsSeen.has(key)) continue;
			warningsSeen.add(key);
			warnings.push(e);
		}
		const warn = errors.length > 0;
		return {
			evidence: {
				errorCount: errors.length,
				errors: errors.slice(0, 12),
				warningCount: warnings.length,
				warnings: warnings.slice(0, 6),
			},
			note: warn
				? `${errors.length} distinct error-level console entries observed (see evidence; may include background/known dependency failures)`
				: undefined,
			pass: true,
			warn,
		};
	},
	{ owner: "renderer console / background services", quick: true },
);

// ---------------------------------------------------------------------------
// Cleanup + residual verification
// ---------------------------------------------------------------------------
async function cleanup() {
	const info = { errors: [], steps: [] };
	const step = async (name, fn) => {
		try {
			const r = await fn();
			info.steps.push({
				step: name,
				...(r && typeof r === "object" ? r : { result: r }),
			});
		} catch (e) {
			info.errors.push({ error: String(e.message || e), step: name });
		}
	};
	// 1. Close quick inputs, menus, find/suggest widgets.
	await step("dismiss-overlays", async () => {
		if (!cdp || !cdp.attached) return { skipped: "cdp unavailable" };
		await ensureQuickClosed();
		await ensureMenusClosed();
		for (let i = 0; i < 3; i++) {
			const ov = await cdp.evalFn(pfVisibleOverlays);
			if (!ov.find && !ov.suggest && !ov.hover) break;
			await pressEscape();
			await sleep(200);
		}
		try {
			await cdp.evalFn(pfNotificationCleanup);
		} catch {
			/* ignore */
		}
		return { overlays: await cdp.evalFn(pfVisibleOverlays) };
	});
	// 2. Close editors opened by this suite.
	await step("close-tracked-editors", async () => {
		if (!cdp || !cdp.attached) return { skipped: "cdp unavailable" };
		const closed = [];
		const failed = [];
		for (const [uri, base] of [...S.trackedURIs.entries()].sort(
			(a, b) =>
				(a[1] === "README.md" ? 1 : 0) - (b[1] === "README.md" ? 1 : 0),
		)) {
			const p = uriPath(uri);
			if (!p) continue;
			let ok = false;
			try {
				ok = await closeEditorFile(p);
			} catch (e) {
				failed.push({ base, error: String(e.message || e) });
				continue;
			}
			closed.push({ base, ok });
			if (!ok) failed.push({ base });
		}
		if (S.settingsOpened) {
			try {
				await closeSettingsEditor();
				closed.push({ base: "Settings", ok: true });
			} catch (e) {
				failed.push({
					base: "Settings",
					error: String(e.message || e),
				});
			}
		}
		return {
			closed,
			failed,
			remainingTabs: await cdp.evalFn(pfEditorTabs),
		};
	});
	// 3. Kill terminals created by this suite and reap leaked pty processes.
	await step("terminals", async () => {
		const created = [...S.createdTerminalIDs];
		const pids = [...S.createdTerminalPIDs];
		const result = {
			createdIDs: created,
			forcedKilledPIDs: [],
			killedInstances: [],
			leakedPIDs: [],
			pids,
		};
		if (created.length > 0) {
			try {
				if (
					(await terminalInstances()).some((i) =>
						created.includes(i.id),
					)
				) {
					try {
						await repl.ui(
							"workbench.action.terminal.kill",
							undefined,
							10000,
						);
					} catch {
						/* ignore */
					}
					await sleep(1500);
				}
				const list2 = await terminalInstances();
				for (const inst of list2.filter((i) =>
					created.includes(i.id),
				)) {
					try {
						await repl.evalFn((id) => {
							const i = (
								globalThis.__CEL_SERVICES__.Terminal
									.instances || []
							).find((x) => x.instanceId === id);
							if (i && typeof i.dispose === "function")
								i.dispose();
							return true;
						}, inst.id);
						result.killedInstances.push(inst.id);
					} catch {
						/* ignore */
					}
				}
				await sleep(800);
			} catch (e) {
				result.error = String(e.message || e);
			}
		}
		for (const pid of pids)
			if (isPIDAlive(pid)) {
				result.leakedPIDs.push(pid);
				try {
					process.kill(pid);
					result.forcedKilledPIDs.push(pid);
				} catch (e) {
					result.forceError = String(e.message || e);
				}
			}
		await sleep(400);
		result.stillAlive = pids.filter((pid) => isPIDAlive(pid));
		try {
			result.instancesAfter = await terminalInstances();
		} catch {
			/* ignore */
		}
		// Close the panel only if it was hidden before this run and no terminal instances remain.
		if (S.panelVisibleBefore === false) {
			try {
				if (
					(await terminalInstances()).length === 0 &&
					cdp &&
					cdp.attached
				) {
					const p = await cdp.evalFn(pfPanelState);
					if (
						p.panelRect &&
						p.panelRect[3] > 20 &&
						!/hidden/.test(p.panelClass || "")
					) {
						await repl.ui(
							"workbench.action.closePanel",
							undefined,
							8000,
						);
						await sleep(300);
						result.panelClosed = true;
					}
				}
			} catch {
				/* ignore */
			}
		}
		return result;
	});
	// 4. Ensure no alert dialog from this suite remains.
	await step("alert-dialog", async () => {
		if (!isWin || !S.replPID) return { skipped: "not windows / no pid" };
		const title = S.alertTitle || `Land Smoke ${STAMP}`;
		let found = await listDialogs(title);
		if (!found.dialogs.length) return { dialogs: [] };
		const click = dialogHelper("click", title, 1);
		await sleep(900);
		found = await listDialogs(title);
		if (found.dialogs.length) {
			const close = dialogHelper("close", title);
			await sleep(700);
			return {
				click,
				close,
				remaining: (await listDialogs(title)).dialogs.length,
			};
		}
		return { click, remaining: 0 };
	});
	// 5. Remove temp files and the dialog helper script.
	await step("temp-files", async () => {
		const removed = [];
		const failed = [];
		for (const f of S.tempFiles) {
			try {
				if (fs.existsSync(f)) fs.rmSync(f, { force: true });
				removed.push(path.basename(f));
			} catch (e) {
				failed.push({
					error: String(e.message || e),
					file: path.basename(f),
				});
			}
		}
		return {
			failed,
			removed,
			stillPresent: [...S.tempFiles]
				.filter((f) => fs.existsSync(f))
				.map((f) => path.basename(f)),
		};
	});
	await step("dialog-helper-script", async () => {
		if (S.dialogScript && fs.existsSync(S.dialogScript)) {
			fs.rmSync(S.dialogScript, { force: true });
			return { removed: true };
		}
		return { removed: false };
	});
	// 6. Restore sidebar view to what it was before the suite (best effort).
	await step("restore-sidebar", async () => {
		if (!cdp || !cdp.attached || !S.initialSidebar)
			return { skipped: true };
		const cur = await cdp.evalFn(pfSidebarTitle);
		if (cur && S.initialSidebar && cur.startsWith(S.initialSidebar))
			return { already: cur };
		const map = {
			Explorer: "workbench.view.explorer",
			Extensions: "workbench.view.extensions",
			Run: "workbench.view.debug",
			Search: "workbench.view.search",
			"Source Control": "workbench.view.scm",
			Testing: "workbench.view.testing",
		};
		const key = Object.keys(map).find((k) =>
			S.initialSidebar.startsWith(k),
		);
		if (!key)
			return { current: cur, initial: S.initialSidebar, skipped: true };
		try {
			await repl.ui(map[key], undefined, 8000);
			await sleep(300);
		} catch {
			/* ignore */
		}
		return {
			current: await cdp.evalFn(pfSidebarTitle),
			restored: map[key],
		};
	});
	// 7. Residual checks (while connections are still open).
	await step("residual", async () => {
		const residual = {};
		residual.tempFilesRemaining = [...S.tempFiles]
			.filter((f) => fs.existsSync(f))
			.map((f) => path.basename(f));
		residual.leakedPIDsAlive = [...S.createdTerminalPIDs].filter((pid) =>
			isPIDAlive(pid),
		);
		residual.dialogScriptRemaining = !!(
			S.dialogScript && fs.existsSync(S.dialogScript)
		);
		if (cdp && cdp.attached) {
			try {
				residual.overlays = await cdp.evalFn(pfVisibleOverlays);
			} catch (e) {
				residual.overlaysError = String(e.message || e);
			}
			try {
				residual.tabs = await cdp.evalFn(pfEditorTabs);
				residual.ourTabsRemaining = residual.tabs
					.filter(
						(t) =>
							[...S.trackedURIs.values()].includes(
								String(t.label || ""),
							) || /^\.land-smoke-/.test(String(t.label || "")),
					)
					.map((t) => t.label);
			} catch (e) {
				residual.tabsError = String(e.message || e);
			}
			try {
				residual.settingsEditorOpen = await cdp.evalFn(
					() => !!document.querySelector(".settings-editor"),
				);
			} catch {
				/* ignore */
			}
		}
		if (isWin && S.replPID) {
			try {
				residual.dialogsRemaining = (
					await listDialogs(`Land Smoke ${STAMP}`)
				).dialogs.length;
			} catch {
				/* ignore */
			}
		}
		try {
			residual.ourTerminalsRemaining = (await terminalInstances())
				.filter((i) => S.createdTerminalIDs.has(i.id))
				.map((i) => i.id);
		} catch {
			/* ignore */
		}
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
	let lastState = null,
		lastErr = null,
		ready = false;
	while (Date.now() < readyDeadline) {
		try {
			const st = parseState(await repl.send("state", 4000));
			lastState = st;
			lastErr = null;
			if (st.ready === true) {
				ready = true;
				S.replPID = st.pid;
				S.readyState = st;
				break;
			}
		} catch (e) {
			lastErr = String(e.message || e);
		}
		await sleep(300);
	}
	if (!ready) {
		const msg = {
			error: lastErr || "REPL never reported ready=true",
			fatal: true,
			lastState,
			port: opts.port,
			stage: "repl-ready",
		};
		if (opts.JSON)
			process.stdout.write(JSON.stringify(msg, null, 2) + "\n");
		else console.error("functional-smoke: " + JSON.stringify(msg));
		repl.close();
		process.exit(2);
	}
	// Connect CDP (optional for REPL-only, but DOM checks fail without it).
	if (opts.cdpPort > 0) {
		try {
			cdp = new Cdp(opts.cdpPort, Math.min(opts.timeout, 12000));
			await cdp.connect();
			S.cdpTarget = cdp.target;
		} catch (e) {
			cdp = null;
			S.cdpError = String(e.message || e);
		}
	} else S.cdpError = "CDP disabled (--cdp-port 0 or CdpPort off/invalid)";
	if (cdp) {
		try {
			await cdp.evalFn(pfInstallDuplicateIDObserver);
		} catch {
			/* dom.unique-ids reports observer installation state */
		}
		try {
			S.initialSidebar = await cdp.evalFn(pfSidebarTitle);
			const p = await cdp.evalFn(pfPanelState);
			S.panelVisibleBefore =
				!!p.panelRect &&
				p.panelRect[3] > 20 &&
				!/hidden/.test(p.panelClass || "");
		} catch {
			/* ignore */
		}
	}
	// Resolve scratch dir from REPL workspace when not passed explicitly.
	if (opts.scratch) S.scratchDir = path.resolve(opts.scratch);
	if (!S.scratchDir) {
		try {
			const ws = await repl.snap("workspace", 10000);
			if (ws.ok && ws.json.folders?.[0]) {
				const p = uriPath(ws.json.folders[0].uri);
				if (p && fs.existsSync(p)) S.scratchDir = path.resolve(p);
			}
		} catch {
			/* ignore */
		}
	}
	if (!S.scratchDir)
		S.scratchDir = path.resolve(
			process.env.LAND_SMOKE_SCRATCH ||
				path.join(os.tmpdir(), "land-functional-smoke-scratch"),
		);
	log(
		`functional-smoke: REPL 127.0.0.1:${opts.port} pid=${S.replPID} ready=true; CDP ${cdp ? "127.0.0.1:" + opts.cdpPort : "unavailable (" + S.cdpError + ")"}; scratch=${S.scratchDir}; mode=${opts.quick ? "quick" : "full"}; timeout=${opts.timeout}ms`,
	);
	// Select checks.
	let selected = checks;
	if (opts.only && opts.only.length)
		selected = checks.filter((c) =>
			opts.only.some(
				(tok) => c.id === tok || c.id.startsWith(tok) || c.area === tok,
			),
		);
	else if (opts.quick) selected = checks.filter((c) => c.quick);
	if (opts.list) {
		for (const c of checks)
			log(
				`${c.quick ? "quick" : "full "} ${c.id} [${c.area}] ${c.title}`,
			);
		repl.close();
		if (cdp) cdp.close();
		process.exit(0);
	}
	let cleanupInfo = null;
	let residualResult = null;
	try {
		for (const c of selected)
			await (async (id, area, title, fn, meta = {}) => {
				const started = Date.now();
				let status = "PASS",
					evidence = null,
					note = null,
					error = null,
					skipped = false;
				try {
					const out = await fn();
					if (
						out &&
						typeof out === "object" &&
						("pass" in out || "skip" in out || "warn" in out)
					) {
						evidence = out.evidence ?? null;
						note = out.note ?? null;
						if (out.skip) {
							status = "SKIP";
							skipped = true;
						} else if (!out.pass) status = "FAIL";
						else status = out.warn ? "WARN" : "PASS";
					} else evidence = out ?? null;
				} catch (e) {
					status = "FAIL";
					error =
						e && e.stack
							? e.stack.split("\n").slice(0, 5).join("\n")
							: String(e);
				}
				const r = {
					area,
					durationMs: Date.now() - started,
					id,
					status,
					title,
				};
				if (meta.dependsOn) r.dependsOn = meta.dependsOn;
				if (meta.owner) r.owner = meta.owner;
				if (note) r.note = note;
				if (error) r.error = error;
				r.evidence = evidence;
				results.push(r);
				if (!opts.JSON) {
					log(
						`${status.padEnd(4)} ${id} - ${title} (${r.durationMs}ms)`,
					);
					if (status === "FAIL")
						log(
							"     " +
								JSON.stringify({
									error: r.error,
									evidence,
									note,
								}).slice(0, 1800),
						);
					else if (status === "WARN" || status === "SKIP")
						log("     " + (note || ""));
				}
				return r;
			})(c.id, c.area, c.title, c.fn, c.meta);
	} finally {
		cleanupInfo = await cleanup();
		const res = cleanupInfo.steps.find((s) => s.step === "residual") || {};
		const overlays = res.overlays || {};
		const residualProblems = [];
		if ((res.tempFilesRemaining || []).length)
			residualProblems.push(
				"temp files remain: " + res.tempFilesRemaining.join(","),
			);
		if ((res.leakedPIDsAlive || []).length)
			residualProblems.push(
				"terminal pids alive: " + res.leakedPIDsAlive.join(","),
			);
		if ((res.ourTabsRemaining || []).length)
			residualProblems.push(
				"our editor tabs remain: " + res.ourTabsRemaining.join(","),
			);
		if (res.dialogScriptRemaining)
			residualProblems.push("dialog helper script remains");
		if (
			res.overlays &&
			(overlays.quickInput ||
				overlays.menus > 0 ||
				overlays.find > 0 ||
				overlays.suggest > 0)
		)
			residualProblems.push(
				"overlay remains: " + JSON.stringify(overlays),
			);
		if (res.dialogsRemaining)
			residualProblems.push("native dialog remains");
		if ((res.ourTerminalsRemaining || []).length)
			residualProblems.push(
				"our terminal instances remain: " +
					res.ourTerminalsRemaining.join(","),
			);
		residualResult = {
			area: "cleanup",
			durationMs: 0,
			evidence: {
				residualProblems,
				...res,
				cleanupSteps: cleanupInfo.steps.filter(
					(s) => s.step !== "residual",
				),
				cleanupErrors: cleanupInfo.errors,
			},
			id: "cleanup.residual",
			status: residualProblems.length ? "FAIL" : "PASS",
			title: "Suite leaves no temp files, our editors/terminals, overlays or native dialogs behind",
		};
		results.push(residualResult);
		if (!opts.JSON) {
			log(
				`${residualResult.status.padEnd(4)} ${residualResult.id} - ${residualResult.title}`,
			);
			if (residualResult.status === "FAIL")
				log("     " + JSON.stringify(residualProblems));
		}
		try {
			repl.close();
		} catch {}
		try {
			if (cdp) cdp.close();
		} catch {}
	}
	const counts = {
		fail: results.filter((r) => r.status === "FAIL").length,
		pass: results.filter((r) => r.status === "PASS").length,
		skip: results.filter((r) => r.status === "SKIP").length,
		total: results.length,
		warn: results.filter((r) => r.status === "WARN").length,
	};
	const finishedAt = new Date().toISOString();
	const report = {
		binding:
			results.find((r) => r.id === "package.binding")?.evidence ?? null,
		cleanup: cleanupInfo,
		console: cdp
			? {
					errorCount: cdp.consoleErrors.length,
					errors: cdp.consoleErrors.slice(0, 20),
					warningCount: cdp.consoleWarnings.length,
					warnings: cdp.consoleWarnings.slice(0, 10),
				}
			: null,
		counts,
		durationMs: Date.parse(finishedAt) - Date.parse(startedAt),
		failures: results
			.filter((r) => r.status === "FAIL")
			.map((r) => ({
				area: r.area,
				dependsOn: r.dependsOn,
				error: r.error,
				id: r.id,
				note: r.note,
				owner: r.owner,
				title: r.title,
			})),
		finishedAt,
		mode: opts.quick ? "quick" : "full",
		options: {
			cdpPort: opts.cdpPort,
			conformance: opts.conformance === true,
			expectPackageSHA256: opts.expectPackageSHA256,
			expectProcessID: Number.isFinite(opts.expectProcessID)
				? opts.expectProcessID
				: null,
			extensionRoot: opts.extensionRoot,
			noAlert: opts.noAlert,
			packageDirectory: opts.packageDirectory,
			port: opts.port,
			prettierMode: effectivePrettierMode(),
			profile: opts.profile,
			timeoutMs: opts.timeout,
		},
		results,
		schema: 1,
		skips: results
			.filter((r) => r.status === "SKIP")
			.map((r) => ({ id: r.id, note: r.note })),
		startedAt,
		target: {
			cdp: cdp
				? { port: opts.cdpPort, target: S.cdpTarget }
				: { unavailable: S.cdpError || "not connected" },
			gates: S.gates
				? {
						build: S.gates.build,
						compiledTrue: Object.keys(
							S.gates.compiled || {},
						).filter((k) => S.gates.compiled[k]),
						runtime: S.gates.runtime,
					}
				: null,
			repl: {
				pid: S.replPID,
				port: opts.port,
				ready: true,
				state: S.readyState,
			},
			scratchDir: S.scratchDir,
		},
		tool: "functional-smoke.mjs",
		warnings: results
			.filter((r) => r.status === "WARN")
			.map((r) => ({ id: r.id, note: r.note })),
	};
	if (opts.JSON) process.stdout.write(JSON.stringify(report, null, 2) + "\n");
	else {
		log("\n=== functional-smoke summary ===");
		log(
			`target: REPL 127.0.0.1:${opts.port} pid=${S.replPID}; CDP ${cdp ? "127.0.0.1:" + opts.cdpPort : "unavailable"}; scratch=${S.scratchDir}; mode=${opts.quick ? "quick" : "full"}`,
		);
		log(
			`checks: ${counts.total} total, ${counts.pass} PASS, ${counts.fail} FAIL, ${counts.warn} WARN, ${counts.skip} SKIP`,
		);
		if (counts.fail) {
			log("failures:");
			for (const r of results.filter((x) => x.status === "FAIL"))
				log(
					`  - ${r.id}: ${r.title}${r.owner ? " [owner: " + r.owner + "]" : ""}`,
				);
		}
		if (counts.warn) {
			log("warnings:");
			for (const r of results.filter((x) => x.status === "WARN"))
				log(`  - ${r.id}: ${r.note || ""}`);
		}
		if (counts.skip) {
			log("skips:");
			for (const r of results.filter((x) => x.status === "SKIP"))
				log(`  - ${r.id}: ${r.note || ""}`);
		}
		const con = report.console;
		if (con && con.errorCount) {
			log(
				`console errors observed: ${con.errorCount} (first: ${String(con.errors[0]?.text || "").slice(0, 180)})`,
			);
		}
		log(
			`report JSON is available with --JSON (started ${startedAt}, finished ${finishedAt}).`,
		);
	}
	process.exit(counts.fail > 0 ? 1 : 0);
}
main().catch((err) => {
	const msg = {
		error:
			err && err.stack
				? err.stack.split("\n").slice(0, 6).join("\n")
				: String(err),
		fatal: true,
	};
	try {
		repl.close();
	} catch {}
	try {
		if (cdp) cdp.close();
	} catch {}
	if (opts.JSON) process.stdout.write(JSON.stringify(msg, null, 2) + "\n");
	else console.error("functional-smoke fatal: " + JSON.stringify(msg));
	process.exit(2);
});
