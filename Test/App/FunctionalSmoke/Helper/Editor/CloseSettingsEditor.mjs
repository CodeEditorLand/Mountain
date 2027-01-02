/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Editor/CloseSettingsEditor.mjs: Closes the settings editor when it is open.
 *
 * @module Test/App/FunctionalSmoke/Helper/Editor/CloseSettingsEditor
 */

import cdp from "../../Connection/CdpState.mjs";
import closeActiveViaCommand from "./CloseActiveViaCommand.mjs";

export default async () => {
	if (!cdp) return;
	if (await cdp.evalFn(() => !!document.querySelector(".settings-editor"))) {
		await closeActiveViaCommand();
	}
};
