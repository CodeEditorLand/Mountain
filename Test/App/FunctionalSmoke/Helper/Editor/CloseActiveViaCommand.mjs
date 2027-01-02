/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Editor/CloseActiveViaCommand.mjs: Closes the active editor through the workbench command.
 *
 * @module Test/App/FunctionalSmoke/Helper/Editor/CloseActiveViaCommand
 */

import repl from "../../Connection/ReplInstance.mjs";
import sleep from "../Timing/Sleep.mjs";

export default async () => {
	try {
		await repl.ui("workbench.action.closeActiveEditor", undefined, 8000);
	} catch {
		/* ignore */
	}
	await sleep(350);
};
