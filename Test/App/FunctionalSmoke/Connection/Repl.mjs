/**
 * # Mountain/Test/App/FunctionalSmoke/Connection/Repl.mjs: Rust DebugREPL TCP client (one request line -> one reply line).
 *
 * @module Test/App/FunctionalSmoke/Connection/Repl
 */

import net from "node:net";

import opts from "../Value/Options.mjs";
import parseReply from "./ParseReply.mjs";

export default class Repl {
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
