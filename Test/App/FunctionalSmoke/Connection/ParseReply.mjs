/**
 * # Mountain/Test/App/FunctionalSmoke/Connection/ParseReply.mjs: Parses one DebugREPL reply line into ok, json, text or error fields.
 *
 * @module Test/App/FunctionalSmoke/Connection/ParseReply
 */

export default (reply) => {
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
};
