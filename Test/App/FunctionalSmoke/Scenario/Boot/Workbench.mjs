/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Boot/Workbench.mjs: Scenario body for boot.workbench: Workbench DOM mounted and document complete.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Boot/Workbench
 */

import cdp from "../../Connection/CdpState.mjs";

export default async () => {
	if (!cdp) throw new Error("CDP unavailable");
	const d = await cdp.evalFn(() => ({
		href: location.href,
		parts: [...document.querySelectorAll(".monaco-workbench .part")].map(
			(e) => e.id,
		),
		readyState: document.readyState,
		title: document.title,
		workbench: !!document.querySelector(".monaco-workbench"),
		workbenchClasses: String(
			document.querySelector(".monaco-workbench")?.className || "",
		)
			.split(/\s+/)
			.slice(0, 14),
	}));
	return {
		evidence: d,
		pass:
			d.readyState === "complete" &&
			d.workbench &&
			d.parts.includes("workbench.parts.editor") &&
			d.parts.includes("workbench.parts.statusbar"),
	};
};
