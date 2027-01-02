/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Setting/UI.mjs: Scenario body for settings.ui: Settings UI opens filtered to editor.fontSize and shows the setting.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Setting/UI
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import closeSettingsEditor from "../../Helper/Editor/CloseSettingsEditor.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfSettingsState from "../../Page/Workbench/SettingsState.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	// Start from a fresh Settings editor so the @id filter is applied on open (a stale unfiltered editor can show "No Settings Found").
	if (
		await cdp.evalFn(() => !!document.querySelector(".settings-editor"))
	) {
		await closeSettingsEditor();
		await sleep(300);
	}
	const openReply = await repl.ui(
		"workbench.action.openSettings",
		["@id:editor.fontSize"],
		15000,
	);
	S.settingsOpened = true;
	const r = await poll(
		async () => cdp.evalFn(pfSettingsState),
		(s) =>
			s.exists &&
			/(1 Setting Found|Setting Found|Editor: Font Size|Font Size)/i.test(
				s.text,
			),
		7000,
		350,
	);
	const value = await repl.evalFn(() => {
		try {
			return {
				ok: true,
				value: globalThis.__CEL_SERVICES__.Configuration.getValue(
					"editor.fontSize",
				),
			};
		} catch (e) {
			return { error: String(e), ok: false };
		}
	});
	const s = r.value || {};
	const pass =
		r.ok &&
		s.exists &&
		/1 Setting Found|Setting Found|Editor: Font Size|Font Size/i.test(
			s.text,
		) &&
		value.ok &&
		value.value === 14;
	const evidence = {
		editorFontSize: value,
		matchedFreshFilter: r.ok,
		settings: {
			exists: s.exists,
			rows: s.rows,
			textSnippet: (s.text || "").slice(0, 260),
			title: s.title,
		},
		uiReply: openReply,
	};
	await closeSettingsEditor();
	await sleep(300);
	return { evidence, pass };
};
