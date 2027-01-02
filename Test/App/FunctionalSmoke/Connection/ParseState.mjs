/**
 * # Mountain/Test/App/FunctionalSmoke/Connection/ParseState.mjs: Parses one DebugREPL state reply into typed ready, pid and uptime fields.
 *
 * @module Test/App/FunctionalSmoke/Connection/ParseState
 */

export default (reply) => {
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
};
