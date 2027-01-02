/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Task/RunScratch.mjs: Scenario body for tasks.run-scratch: Scratch: run JS tests task executes and reports passing tests.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Task/RunScratch
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import terminalBuffer from "../../Helper/Terminal/TerminalBuffer.mjs";
import terminalInstances from "../../Helper/Terminal/TerminalInstances.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import pfTerminalDom from "../../Page/Terminal/TerminalDOM.mjs";
import results from "../../State/Results.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	const listResult = results.find((r) => r.id === "tasks.list");
	if (!listResult || listResult.status !== "PASS")
		return {
			note: "blocked: tasks.list failed (TaskService.getWorkspaceTasks did not resolve), so task execution was not attempted",
			skip: true,
		};
	const before = await terminalInstances();
	const reply = await repl.ui(
		"workbench.action.tasks.runTask",
		["Scratch: run JS tests"],
		15000,
	);
	const inst = await poll(
		terminalInstances,
		(list) => list.some((i) => !before.some((b) => b.id === i.id)),
		8000,
		350,
	);
	const ours =
		(inst.value || []).find(
			(i) => !before.some((b) => b.id === i.id),
		) || null;
	const freshInstances = (inst.value || []).filter(
		(i) => !before.some((b) => b.id === i.id),
	);
	if (ours) {
		S.createdTerminalIDs.add(ours.id);
		if (ours.pid) S.createdTerminalPIDs.add(ours.pid);
	}
	const seen = ours
		? await poll(
				async () => {
					const buf = await terminalBuffer(ours.id);
					const dom = await cdp.evalFn(pfTerminalDom);
					const text =
						JSON.stringify(buf) + " " + JSON.stringify(dom);
					return {
						buffer: buf.buffer,
						domRows: (dom.rows || []).slice(-8),
						passed: /All selected tests passed|PASS: JavaScript tests/i.test(
							text,
						),
					};
				},
				(v) => v.passed,
				15000,
				600,
			)
		: { ok: false, value: null };
	const pass =
		reply.ok && !!ours && freshInstances.length === 1 && seen.ok;
	return {
		dependsOn: ["task execution + task terminal + output"],
		evidence: {
			freshInstanceCount: freshInstances.length,
			instance: ours,
			output: seen.value || null,
			reply,
		},
		owner: "tasks agent / task execution",
		pass,
	};
};
