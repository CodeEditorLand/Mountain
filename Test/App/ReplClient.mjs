#!/usr/bin/env node
// Element/Mountain/Test/App/ReplClient.mjs — send one or many line-based requests to Mountain's
// in-process DebugREPL over loopback TCP and print the replies.
//
// DebugREPL is Mountain's opt-in research-preview control plane: compiled only
// with the `DebugREPL` Cargo feature and listening only when the app is
// launched with `DebugREPL=1` (or on/true/yes), on 127.0.0.1:<DebugREPLPort>.
// Wire contract: one non-empty request line -> exactly one reply line; blank
// lines produce no reply. Legacy replies are plain `ok ...`; structured forms
// reply `ok <json>` or `err <json>`; unknown forms reply `refused: ...`.
// This client never launches or stops Mountain and needs no CDP.
//
// Usage:
//   node Element/Mountain/Test/App/ReplClient.mjs [options] [command ...]
//
//   --port <n>         loopback port (default: LAND_REPL_PORT, else 5051)
//   --timeout <ms>     per-reply read timeout (default 5000)
//   --JSON             print one JSON array of {index, command, ok, reply}
//   --quiet            print nothing; exit code only
//   --allow-refused    exit 0 even when a reply is `refused:`/`err`
//   --file <path>      read requests from a UTF-8 file, one per line
//                      (blank lines and lines starting with # are skipped)
//   --help             show this help
//
// With no commands, no --file and piped stdin, requests are read from stdin.
// With none of those, `ping` and `state` are sent.
//
// Exit codes: 0 all replies ok (or refused with --allow-refused);
//             2 nothing listening on the loopback port;
//             3 at least one reply was not `ok`; 4 timeout/EOF/write failure.
//
// Examples:
//   node repl-client.mjs ping state
//   node repl-client.mjs --JSON --allow-refused extensions gates
//   node repl-client.mjs --timeout 120000 'eval __LAND_TEST__.run("vs/base/test/common/strings.test")'

import net from "node:net";
import fs from "node:fs";

const argv = process.argv.slice(2);
const opts = {
	JSON: false,
	allowRefused: false,
	file: null,
	port: 0,
	quiet: false,
	timeout: 5000,
};
const commands = [];

function usage() {
	const text = fs.readFileSync(new URL(import.meta.url), "utf8");
	const lines = text.split("\n").filter((line) => line.startsWith("//"));
	process.stdout.write(
		lines.map((line) => line.replace(/^\/\/ ?/, "")).join("\n") + "\n",
	);
}

for (let i = 0; i < argv.length; i++) {
	const arg = argv[i];
	const next = () => {
		if (i + 1 >= argv.length) {
			process.stderr.write(`repl-client: ${arg} needs a value\n`);
			process.exit(2);
		}
		return argv[++i];
	};
	if (arg === "--help" || arg === "-h") {
		usage();
		process.exit(0);
	} else if (arg === "--port" || arg === "-Port" || arg === "-p")
		opts.port = Number(next());
	else if (arg === "--timeout" || arg === "-TimeoutMs" || arg === "-t")
		opts.timeout = Number(next());
	else if (
		arg === "--JSON" ||
		arg === "-JSON" ||
		arg === "--json" ||
		arg === "-Json"
	)
		opts.JSON = true;
	else if (arg === "--quiet" || arg === "-Quiet") opts.quiet = true;
	else if (arg === "--allow-refused" || arg === "-AllowRefused")
		opts.allowRefused = true;
	else if (arg === "--file" || arg === "-CommandFile" || arg === "-f")
		opts.file = next();
	else if (arg === "--")
		(commands.push(...argv.slice(i + 1)), (i = argv.length));
	else commands.push(arg);
}

const envPort = Number.parseInt(process.env.LAND_REPL_PORT ?? "", 10);
const port =
	Number.isInteger(opts.port) && opts.port > 0
		? opts.port
		: Number.isInteger(envPort) && envPort > 0 && envPort < 65536
			? envPort
			: 5051;
const timeoutMs =
	Number.isFinite(opts.timeout) && opts.timeout > 0 ? opts.timeout : 5000;

const requests = [];
for (const command of commands) requests.push(command);
if (opts.file) {
	let text;
	try {
		text = fs.readFileSync(opts.file, "utf8");
	} catch (error) {
		process.stderr.write(
			`repl-client: cannot read ${opts.file}: ${error.message}\n`,
		);
		process.exit(2);
	}
	for (const line of text.split(/\r?\n/)) {
		const trimmed = line.trim();
		if (trimmed && !trimmed.startsWith("#")) requests.push(trimmed);
	}
}
if (requests.length === 0 && !process.stdin.isTTY) {
	const stdin = fs.readFileSync(0, "utf8");
	for (const line of stdin.split(/\r?\n/)) {
		const trimmed = line.trim();
		if (trimmed && !trimmed.startsWith("#")) requests.push(trimmed);
	}
}
if (requests.length === 0) requests.push("ping", "state");

const socket = net.connect({ host: "127.0.0.1", port });
let connected = false;
let buffer = "";
let pending = null; // { resolve, reject, timer, request }
const results = [];
let index = 0;

function finish(code) {
	try {
		socket.destroy();
	} catch {
		/* already closed */
	}
	if (opts.JSON && !opts.quiet && results.length > 0) {
		process.stdout.write(JSON.stringify(results, null, 2) + "\n");
	}
	process.exit(code);
}

function fail(code, message) {
	if (pending) {
		clearTimeout(pending.timer);
		pending = null;
	}
	process.stderr.write(message + "\n");
	finish(code);
}

socket.setEncoding("utf8");
socket.setNoDelay(true);

socket.on("connect", async () => {
	connected = true;
	for (; index < requests.length; index++) {
		const request = requests[index];
		if (!request.trim()) continue;
		let reply;
		try {
			reply = await new Promise((resolve, reject) => {
				const timer = setTimeout(() => {
					reject(
						new Error(
							`timed out after ${timeoutMs}ms waiting for a reply to request #${index} (${request})`,
						),
					);
				}, timeoutMs);
				pending = { reject, request, resolve, timer };
				socket.write(request + "\n");
			});
		} catch (error) {
			fail(4, `repl-client: ${error.message}`);
			return;
		}
		pending = null;
		const ok = reply === "ok" || reply.startsWith("ok ");
		results.push({ command: request, index, ok, reply });
		if (!ok && !opts.allowRefused) {
			if (!opts.quiet && !opts.JSON) process.stdout.write(reply + "\n");
			fail(3, "");
			return;
		}
		if (!opts.quiet && !opts.JSON) process.stdout.write(reply + "\n");
	}
	finish(0);
});

socket.on("data", (chunk) => {
	buffer += chunk;
	let newline;
	while ((newline = buffer.indexOf("\n")) >= 0) {
		const line = buffer.slice(0, newline).replace(/\r$/, "");
		buffer = buffer.slice(newline + 1);
		if (pending) {
			const { resolve, timer } = pending;
			pending = null;
			clearTimeout(timer);
			resolve(line);
		}
	}
});

socket.on("error", (error) => {
	if (!connected) {
		fail(
			2,
			`repl-client: no DebugREPL listening on 127.0.0.1:${port} (${error.code ?? error.message}). Launch a Mountain build compiled with the DebugREPL feature and DebugREPL=1 (optionally DebugREPLPort=<port>), then pass --port or set LAND_REPL_PORT.`,
		);
	} else {
		fail(4, `repl-client: connection error: ${error.message}`);
	}
});

socket.on("close", () => {
	if (connected && pending) {
		fail(
			4,
			`repl-client: DebugREPL closed the connection before replying to request #${index} (${pending.request}).`,
		);
	}
});
