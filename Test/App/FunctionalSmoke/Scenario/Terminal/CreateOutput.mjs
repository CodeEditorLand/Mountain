/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Terminal/CreateOutput.mjs: Scenario body for terminal.create-output: Integrated terminal creates a PowerShell instance and echoes a command.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Terminal/CreateOutput
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import terminalBuffer from "../../Helper/Terminal/TerminalBuffer.mjs";
import terminalInstances from "../../Helper/Terminal/TerminalInstances.mjs";
import terminalMarkerEvidence from "../../Helper/Terminal/TerminalMarkerEvidence.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import pfTerminalDom from "../../Page/Terminal/TerminalDOM.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	const before = await terminalInstances();
	const domBefore = await cdp.evalFn(pfTerminalDom);
	const beforeIDs = new Set(before.map((i) => i.id));
	const marker = `LAND_SMOKE_TERMINAL_${Date.now().toString(36)}`;
	const created = await repl.ui(
		"workbench.action.terminal.new",
		undefined,
		20000,
	);
	// Wait for the NEW terminal instance's own pid and title: a restored terminal from an earlier run
	// already has a pid and must not satisfy the poll while the new terminal is still initializing.
	const inst = await poll(
		terminalInstances,
		(list) => {
			const fresh = list.find((i) => !beforeIDs.has(i.id));
			return !!fresh && !!fresh.pid && !!fresh.title;
		},
		15000,
		350,
	);
	const ours =
		(inst.value || []).find((i) => !beforeIDs.has(i.id)) || null;
	if (ours) {
		S.createdTerminalIDs.add(ours.id);
		if (ours.pid) S.createdTerminalPIDs.add(ours.pid);
	}
	const dom0 = await cdp.evalFn(pfTerminalDom);
	let sendReply = null;
	if (ours)
		sendReply = await repl.ui(
			"workbench.action.terminal.sendSequence",
			[{ text: `echo ${marker}\r` }],
			15000,
		);
	const sent = !!(sendReply && sendReply.ok);
	// Join hard-wrapped rows so a marker split across rows is still found, and wait
	// for executed output (not merely the typed echo). 20 s bounded poll tolerates
	// heavy concurrent load without weakening the assertion.
	const seen = ours
		? await poll(
				async () => {
					const buf = await terminalBuffer(ours.id);
					const dom = await cdp.evalFn(pfTerminalDom);
					const markerEvidence = terminalMarkerEvidence(
						buf.buffer?.lines || [],
						marker,
					);
					return {
						buffer: buf.buffer,
						dom,
						hasExecutedOutput:
							markerEvidence.executedOutputSeen,
						markerEvidence,
					};
				},
				(v) => v.hasExecutedOutput,
				20000,
				500,
			)
		: { ok: false, value: null };
	const v = seen.value || {};
	const markerEvidence = v.markerEvidence || null;
	const markerOccurrencesExact = markerEvidence?.markerOccurrences === 2;
	const freshPrompt = markerEvidence?.freshPromptAfterOutput === true;
	const wrappersDelta = (dom0.wrappers ?? 0) - (domBefore.wrappers ?? 0);
	const xtermsDelta = (dom0.xterms ?? 0) - (domBefore.xterms ?? 0);
	const domStableAfterOutput =
		(v.dom?.wrappers ?? dom0.wrappers) === dom0.wrappers &&
		(v.dom?.xterms ?? dom0.xterms) === dom0.xterms;
	const pass =
		created.ok &&
		inst.ok &&
		!!ours &&
		!!ours.pid &&
		!!ours.title &&
		dom0.xterms > 0 &&
		sent &&
		!!seen.ok &&
		wrappersDelta === 1 &&
		xtermsDelta === 1 &&
		domStableAfterOutput &&
		markerOccurrencesExact &&
		freshPrompt;
	return {
		dependsOn: [
			"localPty createProcess/start, TerminalRouter output flow, Sky terminal bridge",
		],
		evidence: {
			ariaAfter: (v.dom?.aria || "").slice(0, 160),
			bufferAfter: v.buffer || null,
			bufferBefore: dom0.rows,
			createdReply: created,
			domBefore: {
				wrappers: domBefore.wrappers,
				xterms: domBefore.xterms,
			},
			domRowsAfter: (v.dom?.rows || []).slice(-6),
			domStableAfterOutput,
			freshPrompt,
			instance: ours,
			markerEvidence,
			markerOccurrencesExact,
			markerPollMilliseconds: 20000,
			markerSeen: !!seen.ok,
			markerWaitedMs: seen.waitedMs ?? null,
			sendReply,
			wrappersDelta,
			xtermDom: {
				panelClass: dom0.panelClass,
				wrappers: dom0.wrappers,
				xterms: dom0.xterms,
			},
			xtermsDelta,
		},
		owner: "terminal / Sky-Mountain pty bridge",
		pass,
	};
};
