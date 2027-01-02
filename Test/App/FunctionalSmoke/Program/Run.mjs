/**
 * # Mountain/Test/App/FunctionalSmoke/Program/Run.mjs: Registers scenario checks and launches the main program.
 *
 * @module Test/App/FunctionalSmoke/Program/Run
 */

import cdp from "../Connection/CdpState.mjs";
import repl from "../Connection/ReplInstance.mjs";
import opts from "../Value/Options.mjs";
import main from "./Main.mjs";
import Register from "./Register.mjs";

export default () => {
	Register();
	return main().catch((err) => {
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
		if (opts.JSON)
			process.stdout.write(JSON.stringify(msg, null, 2) + "\n");
		else console.error("functional-smoke fatal: " + JSON.stringify(msg));
		process.exit(2);
	});
};
