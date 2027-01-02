/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Menu/KeybindingLabels.mjs: Scenario body for menu.keybinding-labels: Edit menu shows non-empty Windows keybinding labels (no macOS symbols).
 *
 * @module Test/App/FunctionalSmoke/Scenario/Menu/KeybindingLabels
 */

import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import menuDump from "../../Helper/Input/MenuDump.mjs";
import openMenu from "../../Helper/Input/OpenMenu.mjs";
import poll from "../../Helper/Timing/Poll.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	const opened = await openMenu("Edit", ["Undo", "Copy", "Paste"]);
	const itemsPoll = opened
		? await poll(
				async () => (await menuDump()) || [],
				(items) =>
					items.length >= 5 &&
					items.some((i) => i.label === "Undo"),
				2500,
				150,
			)
		: { ok: false, value: [] };
	const items = itemsPoll.value || [];
	const closed = await ensureMenusClosed();
	const wanted = [
		"Undo",
		"Redo",
		"Cut",
		"Copy",
		"Paste",
		"Find",
		"Replace",
	];
	const labels = {};
	const missing = [];
	const mac = [];
	for (const name of wanted) {
		const it = items.find((i) => i.label === name);
		const kb = it ? it.keybinding : null;
		labels[name] = kb || "";
		if (!kb) missing.push(name);
		else if (/[⌘⌥⇧⌃]|Cmd|Command|Option/.test(kb))
			mac.push(name + "=" + kb);
	}
	return {
		dependsOn: ["platform keybinding contributions (Windows)"],
		evidence: {
			closed,
			itemsPollOk: itemsPoll.ok,
			labels,
			macLabels: mac,
			menu: "Edit",
			missing,
			opened,
			sample: items
				.slice(0, 12)
				.map((i) => ({ keybinding: i.keybinding, label: i.label })),
		},
		owner: "keybinding platform / default keybindings",
		pass:
			opened &&
			itemsPoll.ok &&
			missing.length === 0 &&
			mac.length === 0 &&
			closed.closed === true,
	};
};
