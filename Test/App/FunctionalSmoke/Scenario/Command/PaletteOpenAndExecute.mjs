/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Command/PaletteOpenAndExecute.mjs: Scenario body for palette.open-and-execute: F1 opens the Command Palette, filters, and executes Preferences: Open Settings (UI).
 *
 * @module Test/App/FunctionalSmoke/Scenario/Command/PaletteOpenAndExecute
 */

import cdp from "../../Connection/CdpState.mjs";
import closeSettingsEditor from "../../Helper/Editor/CloseSettingsEditor.mjs";
import clickQuickRow from "../../Helper/Input/ClickQuickRow.mjs";
import openPalette from "../../Helper/Input/OpenPalette.mjs";
import pressEscape from "../../Helper/Input/PressEscape.mjs";
import quickState from "../../Helper/Input/QuickState.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfSettingsState from "../../Page/Workbench/SettingsState.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	const pal = await openPalette("Preferences: Open Settings (UI)");
	if (!pal.opened) return { evidence: pal, pass: false };
	const rows = await poll(
		() => quickState(),
		(q) => q.count > 0,
		4000,
		200,
	);
	const clicked = await clickQuickRow("Open Settings (UI)");
	const settings = await poll(
		async () => cdp.evalFn(pfSettingsState),
		(s) => s.exists,
		6000,
		300,
	);
	const q = await quickState();
	let paletteClosed = !q.visible;
	if (q.visible) {
		await pressEscape();
		await sleep(250);
		paletteClosed = !(await quickState()).visible;
	}
	if (settings.ok) {
		S.settingsOpened = true;
		await closeSettingsEditor();
		await sleep(300);
	}
	return {
		evidence: {
			clicked,
			filteredRows: (rows.value?.rows || []).slice(0, 6),
			opened: pal.opened,
			paletteClosed,
			settingsEditorCount: settings.value?.count ?? null,
			settingsText: (settings.value?.text || "").slice(0, 140),
			settingsVisible: settings.ok,
		},
		pass:
			pal.opened &&
			rows.ok &&
			!!clicked &&
			settings.ok &&
			paletteClosed &&
			settings.value?.count === 1,
	};
};
