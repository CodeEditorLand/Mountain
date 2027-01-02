/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Boot/Repl.mjs: Scenario body for boot.repl: Rust REPL ping/state: ready=true and expected PID.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Boot/Repl
 */

import parseState from "../../Connection/ParseState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import S from "../../State/Session.mjs";

export default async () => {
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
};
