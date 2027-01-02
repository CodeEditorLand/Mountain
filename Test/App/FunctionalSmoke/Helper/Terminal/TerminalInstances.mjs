/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Terminal/TerminalInstances.mjs: Reads terminal instances from the page terminal service.
 *
 * @module Test/App/FunctionalSmoke/Helper/Terminal/TerminalInstances
 */

import repl from "../../Connection/ReplInstance.mjs";

export default () => {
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
};
