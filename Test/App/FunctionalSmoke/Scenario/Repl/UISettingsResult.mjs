/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Repl/UISettingsResult.mjs: Scenario body for repl.ui-settings-result: REPL `ui workbench.action.openSettings` returns a serializable ok reply.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Repl/UISettingsResult
 */

import repl from "../../Connection/ReplInstance.mjs";
import closeSettingsEditor from "../../Helper/Editor/CloseSettingsEditor.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";

export default async () => {
	// Re-run with a harmless filter; the editor is closed again by cleanup.
	const reply = await repl.ui(
		"workbench.action.openSettings",
		["@id:editor.fontSize"],
		15000,
	);
	await sleep(500);
	await closeSettingsEditor();
	return {
		dependsOn: [
			"REPL ui result serialization / openSettings command return value",
		],
		evidence: { reply },
		owner: "Mountain DebugREPL Forms/UI.rs or settings command result",
		pass: reply.ok === true,
	};
};
