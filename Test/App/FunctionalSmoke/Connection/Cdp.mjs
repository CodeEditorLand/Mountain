/**
 * # Mountain/Test/App/FunctionalSmoke/Connection/Cdp.mjs: CDP client over Node 24 global WebSocket and fetch.
 *
 * @module Test/App/FunctionalSmoke/Connection/Cdp
 */

export default class Cdp {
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
