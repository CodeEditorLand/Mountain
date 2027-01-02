/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Command/Catalog.mjs: Scenario body for commands.catalog: Workbench command registry exposes the expected command ids.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Command/Catalog
 */

import cdp from "../../Connection/CdpState.mjs";

export default async () => {
	const r = await cdp.evalFn(
		(expected) => {
			const reg =
				globalThis.__CEL_SERVICES__ &&
				globalThis.__CEL_SERVICES__.CommandRegistry;
			if (!reg || typeof reg.getCommands !== "function")
				return {
					count: 0,
					isMap: false,
					missing: expected,
					present: {},
				};
			const cmds = reg.getCommands();
			const ids =
				cmds instanceof Map
					? [...cmds.keys()]
					: Array.isArray(cmds)
						? cmds.map((c) => c.id)
						: [];
			const set = new Set(ids);
			const present = {};
			const missing = [];
			for (const id of expected) {
				present[id] = set.has(id);
				if (!set.has(id)) missing.push(id);
			}
			return {
				count: ids.length,
				duplicateIDs: ids.length - set.size,
				isMap: cmds instanceof Map,
				missing,
				present,
				sample: ids.slice(0, 5),
			};
		},
		[
			"workbench.action.showCommands",
			"workbench.action.quickOpen",
			"actions.find",
			"workbench.action.files.save",
			"workbench.action.openSettings",
			"workbench.action.terminal.new",
			"workbench.action.tasks.runTask",
			"workbench.action.findInFiles",
			"workbench.extensions.search",
			"workbench.extensions.action.installVSIX",
			"workbench.view.extensions",
			"undo",
			"redo",
		],
	);
	return {
		evidence: r,
		pass:
			r.isMap &&
			r.count > 500 &&
			r.missing.length === 0 &&
			r.duplicateIDs === 0,
	};
};
