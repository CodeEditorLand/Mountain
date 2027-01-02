/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/View/StatusBarContract.mjs: Scenario body for statusbar.contract: Status bar items have unique ids/aria/text, all core items exactly once with semantic values, and exactly one Prettier item in default env.
 *
 * @module Test/App/FunctionalSmoke/Scenario/View/StatusBarContract
 */

import path from "node:path";

import cdp from "../../Connection/CdpState.mjs";
import openFileViaCommand from "../../Helper/Editor/OpenFileViaCommand.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfStatusbarContract from "../../Page/Workbench/StatusBarContract.mjs";
import evaluatePrettierExpectation from "../../Prettier/EvaluateExpectation.mjs";
import evaluatePrettierStatusGate from "../../Prettier/EvaluateStatusGate.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	const CORE_STATUS_IDS = [
		"status.scm.0",
		"status.scm.1",
		"status.problems",
		"status.editor.selection",
		"status.editor.indentation",
		"status.editor.encoding",
		"status.editor.eol",
		"status.editor.mode",
	];
	await openFileViaCommand(path.join(S.scratchDir, "README.md"), true);
	await sleep(700);
	// Resolve the versioned real extension by installed manifest; the old
	// unversioned path check silently expected 0 Prettier items on this host.
	const prettierExpectation = evaluatePrettierExpectation();
	const expectPrettier = prettierExpectation.expectPrettier;
	const prettierExtDir = prettierExpectation.evidence.directory;
	const s =
		(
			await poll(
				async () => cdp.evalFn(pfStatusbarContract),
				(s) =>
					s.exists &&
					CORE_STATUS_IDS.every(
						(id) => (s.idCounts[id] || 0) >= 1,
					) &&
					(!expectPrettier || s.prettierItems.length >= 1),
				14000,
				400,
			)
		).value || (await cdp.evalFn(pfStatusbarContract));
	const problems = [];
	if (!s.exists) problems.push("statusbarMissing");
	if (s.barCount !== 1) problems.push(`statusbarBarCount=${s.barCount}`);
	if (!(s.itemCount >= CORE_STATUS_IDS.length))
		problems.push(`statusbarItemCountTooLow=${s.itemCount}`);
	for (const m of s.missingIDItems || [])
		problems.push(
			`statusbarItemMissingId:${(m.ariaLabel || m.text || "").slice(0, 40)}`,
		);
	for (const d of s.duplicateIDs || [])
		problems.push(`duplicateStatusbarId:${d.id}=${d.count}`);
	const byID = {};
	for (const it of s.items || [])
		if (it.id && !byID[it.id]) byID[it.id] = it;
	for (const id of CORE_STATUS_IDS) {
		const n = s.idCounts[id] || 0;
		if (n !== 1)
			problems.push(`coreStatusIdCount:${id}=${n}(expected 1)`);
		const it = byID[id];
		if (!it) continue;
		if (!it.visible) problems.push(`coreStatusItemNotVisible:${id}`);
		if (!(it.ariaLabel || it.title || it.text || it.codicon))
			problems.push(`coreStatusItemEmpty:${id}`);
	}
	const sem = {
		encoding: byID["status.editor.encoding"]?.text || "",
		eol: byID["status.editor.eol"]?.text || "",
		indentation: byID["status.editor.indentation"]?.text || "",
		language: byID["status.editor.mode"]?.text || "",
		problems: byID["status.problems"]?.text || "",
		scm0: {
			aria: byID["status.scm.0"]?.ariaLabel || "",
			text: byID["status.scm.0"]?.text || "",
		},
		scm1: {
			aria: byID["status.scm.1"]?.ariaLabel || "",
			codicon: !!byID["status.scm.1"]?.codicon,
			text: byID["status.scm.1"]?.text || "",
		},
		selection: byID["status.editor.selection"]?.text || "",
	};
	if (!/UTF-8/i.test(sem.encoding))
		problems.push(`encodingText=${JSON.stringify(sem.encoding)}`);
	if (!/^(LF|CRLF)$/i.test(sem.eol.trim()))
		problems.push(`eolText=${JSON.stringify(sem.eol)}`);
	if (!/Spaces?: \d+|Tab Size: \d+/i.test(sem.indentation))
		problems.push(`indentationText=${JSON.stringify(sem.indentation)}`);
	if (!/Markdown|Plain Text|TypeScript|JavaScript/i.test(sem.language))
		problems.push(`languageText=${JSON.stringify(sem.language)}`);
	if (!/^\d+\s+\d+$/.test(sem.problems.trim()))
		problems.push(`problemsText=${JSON.stringify(sem.problems)}`);
	if (!/Ln \d+, Col \d+/.test(sem.selection))
		problems.push(`selectionText=${JSON.stringify(sem.selection)}`);
	if (!(sem.scm0.aria || sem.scm0.text))
		problems.push("scmStatusItem0Empty");
	if (!(sem.scm1.aria || sem.scm1.text || sem.scm1.codicon))
		problems.push("scmStatusItem1Empty");
	const prettierCount = (s.prettierItems || []).length;
	if (prettierExpectation.failed) {
		problems.push(
			`prettierExpectationFailed:${prettierExpectation.reason}`,
		);
	}
	const prettierGate = evaluatePrettierStatusGate(s, expectPrettier);
	for (const problem of prettierGate.problems) {
		if (!problems.includes(problem)) problems.push(problem);
	}
	return {
		dependsOn: [
			"status bar contributions (stock MainThreadStatusBar + Sky Installstatusbar + user Prettier extension)",
		],
		evidence: {
			expectPrettier,
			mode: prettierExpectation.mode,
			prettierCount,
			prettierExpectation: {
				candidates: prettierExpectation.evidence.candidates,
				failed: prettierExpectation.failed,
				mode: prettierExpectation.mode,
				reason: prettierExpectation.reason,
				selected: prettierExpectation.evidence.selected,
				skip: prettierExpectation.skip,
			},
			prettierExtDir,
			prettierGate,
			prettierItems: s.prettierItems,
			problems,
			semantics: sem,
			snapshot: s,
		},
		owner: "status bar / status bar contribution registry",
		pass: problems.length === 0,
	};
};
