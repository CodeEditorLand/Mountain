/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/View/Output.mjs: Scenario body for output.view: Output view opens in the panel and renders.
 *
 * @module Test/App/FunctionalSmoke/Scenario/View/Output
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfPanelState from "../../Page/Workbench/PanelState.mjs";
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
		"workbench.action.output.toggleOutput",
		undefined,
		12000,
	);
	const r = await poll(
		async () => cdp.evalFn(pfPanelState),
		(p) =>
			!!p.output &&
			p.output.display !== "none" &&
			p.output.w > 0 &&
			p.output.h > 0,
		5000,
		250,
	);
	const p = r.value || {};
	const hasRealOutputText =
		typeof p.output?.text === "string" &&
		p.output.text.trim().length > 0;
	if (!wasVisible) {
		try {
			await repl.ui("workbench.action.closePanel", undefined, 8000);
		} catch {}
		await sleep(300);
	}
	return {
		evidence: {
			hasRealOutputText,
			output: p.output || null,
			panelClass: p.panelClass,
			panelWasVisibleBefore: wasVisible,
			reply,
		},
		pass: reply.ok && r.ok && hasRealOutputText,
	};
};
