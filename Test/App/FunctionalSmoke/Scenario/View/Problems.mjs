/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/View/Problems.mjs: Scenario body for problems.view: Problems view opens in the panel and shows its empty/result state.
 *
 * @module Test/App/FunctionalSmoke/Scenario/View/Problems
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfPanelState from "../../Page/Workbench/PanelState.mjs";
import results from "../../State/Results.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	const before = await cdp.evalFn(pfPanelState);
	const wasVisible =
		!!before.panelRect &&
		before.panelRect[3] > 20 &&
		!/hidden/.test(before.panelClass || "");
	if (S.panelVisibleBefore === null) S.panelVisibleBefore = wasVisible;
	const reply = await repl.ui(
		"workbench.action.problems.focus",
		undefined,
		12000,
	);
	const r = await poll(
		async () => cdp.evalFn(pfPanelState),
		(p) =>
			!!p.markers &&
			p.markers.display !== "none" &&
			p.markers.w > 0 &&
			p.markers.h > 0,
		5000,
		250,
	);
	const p = r.value || {};
	const diagnosticsPassed =
		results.find((x) => x.id === "lsp.diagnostics")?.status === "PASS";
	const hasRealProblemsText =
		typeof p.markers?.text === "string" &&
		p.markers.text.trim().length > 0;
	const hasProblemRows = (p.markers?.rows ?? 0) > 0;
	const problemsContentOk =
		hasRealProblemsText && (!diagnosticsPassed || hasProblemRows);
	if (!wasVisible) {
		try {
			await repl.ui("workbench.action.closePanel", undefined, 8000);
		} catch {}
		await sleep(300);
	}
	return {
		evidence: {
			diagnosticsPassed,
			hasProblemRows,
			hasRealProblemsText,
			markers: p.markers || null,
			panelClass: p.panelClass,
			panelWasVisibleBefore: wasVisible,
			reply,
		},
		pass: reply.ok && r.ok && problemsContentOk,
	};
};
