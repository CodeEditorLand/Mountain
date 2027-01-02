/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Task/PalettePicker.mjs: Scenario body for tasks.palette-picker: Command Palette "Tasks: Run Task" opens a picker listing the scratch tasks.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Task/PalettePicker
 */

import clickQuickRow from "../../Helper/Input/ClickQuickRow.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import openPalette from "../../Helper/Input/OpenPalette.mjs";
import pressEscape from "../../Helper/Input/PressEscape.mjs";
import quickState from "../../Helper/Input/QuickState.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	const pal = await openPalette("Tasks: Run Task");
	if (!pal.opened) return { evidence: pal, pass: false };
	const clicked = await clickQuickRow("Tasks: Run Task");
	await sleep(1500);
	const picker = await poll(
		async () => {
			const q = await quickState();
			return {
				count: q.count,
				input: q.input,
				placeholder: q.placeholder,
				rows: q.rows.map((r) => r.label),
				visible: q.visible,
			};
		},
		(v) =>
			v.visible &&
			v.rows.some(
				(l) => /Scratch:/i.test(l) || /run JS tests/i.test(l),
			),
		4500,
		350,
	);
	if ((await quickState()).visible) {
		await pressEscape();
		await sleep(250);
	}
	const v = picker.value || {};
	return {
		dependsOn: ["TaskService workspace tasks + quick pick task picker"],
		evidence: {
			clicked,
			paletteOpened: pal.opened,
			paletteRows: (pal.state?.rows || []).slice(0, 6),
			picker: v,
		},
		owner: "tasks agent / task picker",
		pass: !!clicked && picker.ok,
	};
};
