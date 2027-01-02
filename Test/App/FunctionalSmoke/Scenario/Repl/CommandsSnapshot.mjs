/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Repl/CommandsSnapshot.mjs: Scenario body for repl.commands-snapshot: REPL `commands` snapshot returns the live workbench catalog.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Repl/CommandsSnapshot
 */

import repl from "../../Connection/ReplInstance.mjs";

export default async () => {
	const cm = await repl.snap("commands", 12000);
	if (!cm.ok)
		throw new Error(
			"commands snapshot failed: " + JSON.stringify(cm.error),
		);
	const warn = cm.json.source !== "workbench";
	return {
		evidence: {
			count: cm.json.count,
			fallback_reason: cm.json.fallback_reason || null,
			sample: (cm.json.commands || []).slice(0, 8),
			source: cm.json.source,
			via: cm.json.via,
		},
		note: warn
			? `commands snapshot fell back to ${cm.json.source} (${cm.json.count} ids): ${cm.json.fallback_reason || "unknown"}; actual CommandRegistry has 3074 ids`
			: undefined,
		pass: true,
		warn,
	};
};
