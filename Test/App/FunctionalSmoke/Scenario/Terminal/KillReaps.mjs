/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Terminal/KillReaps.mjs: Scenario body for terminal.kill-reaps: Killing the smoke terminal removes the instance and reaps its pty process.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Terminal/KillReaps
 */

import repl from "../../Connection/ReplInstance.mjs";
import isPIDAlive from "../../Helper/Process/IsPIDAlive.mjs";
import terminalInstances from "../../Helper/Terminal/TerminalInstances.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	const ids = [...S.createdTerminalIDs];
	if (ids.length === 0)
		return {
			note: "no terminal was created by the previous check",
			skip: true,
		};
	const ours =
		(await terminalInstances()).find((i) => ids.includes(i.id)) || null;
	const killReply = await repl.ui(
		"workbench.action.terminal.kill",
		undefined,
		12000,
	);
	await sleep(2000);
	const after = await terminalInstances();
	const stillInstance = after.some((i) => ids.includes(i.id));
	const leakedPIDs = [];
	for (const pid of S.createdTerminalPIDs)
		if (isPIDAlive(pid)) leakedPIDs.push(pid);
	const forced = [];
	for (const pid of leakedPIDs) {
		try {
			process.kill(pid);
			forced.push(pid);
		} catch (e) {
			/* ignore */
		}
	}
	await sleep(500);
	const stillAlive = leakedPIDs.filter((pid) => isPIDAlive(pid));
	return {
		dependsOn: [
			"terminal dispose must terminate the spawned pty process",
		],
		evidence: {
			forcedKilledPIDs: forced,
			instanceBefore: ours,
			instancesAfter: after,
			killReply,
			leakedPIDs,
			stillAliveAfterForce: stillAlive,
		},
		owner: "terminal / localPty process lifecycle",
		pass: killReply.ok && !stillInstance && leakedPIDs.length === 0,
	};
};
