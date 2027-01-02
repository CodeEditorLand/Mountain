/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/SCM/ChangesTree.mjs: Scenario body for scm.changes-tree: Git Changes tree shows real modified/untracked rows, unique identities and working Stage/Unstage/Open actions.
 *
 * @module Test/App/FunctionalSmoke/Scenario/SCM/ChangesTree
 */

import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import closeActiveViaCommand from "../../Helper/Editor/CloseActiveViaCommand.mjs";
import closeEditorFile from "../../Helper/Editor/CloseEditorFile.mjs";
import waitForActiveFile from "../../Helper/Editor/WaitForActiveFile.mjs";
import clickAt from "../../Helper/Input/ClickAt.mjs";
import runGit from "../../Helper/Process/RunGit.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfSCMTreeState from "../../Page/SCM/SCMTreeState.mjs";
import pfDiffEditorState from "../../Page/Workbench/DiffEditorState.mjs";
import S from "../../State/Session.mjs";
import opts from "../../Value/Options.mjs";
import STAMP from "../../Value/Stamp.mjs";

export default async () => {
	if (!S.scratchDir) throw new Error("scratch dir unknown");
	const gitVersion = runGit(["--version"]);
	if (gitVersion.status !== 0)
		return opts.conformance
			? {
					evidence: { gitVersion },
					note:
						"git executable unavailable (conformance FAIL): " +
						(gitVersion.stderr || gitVersion.status),
					pass: false,
				}
			: {
					note:
						"git executable unavailable: " +
						(gitVersion.stderr || gitVersion.status),
					skip: true,
				};
	const rootCheck = runGit(["rev-parse", "--show-toplevel"]);
	if (rootCheck.status !== 0)
		return opts.conformance
			? {
					evidence: { rootCheck },
					note:
						"scratch workspace is not a git repository (conformance FAIL): " +
						rootCheck.stderr,
					pass: false,
				}
			: {
					note:
						"scratch workspace is not a git repository: " +
						rootCheck.stderr,
					skip: true,
				};
	const untrackedName = `.land-smoke-scm-${STAMP}-untracked.txt`;
	const stagedName = `.land-smoke-scm-${STAMP}-staged.txt`;
	const untrackedPath = path.join(S.scratchDir, untrackedName);
	const stagedPath = path.join(S.scratchDir, stagedName);
	try {
		fs.writeFileSync(
			untrackedPath,
			`LAND_SMOKE_SCM_${STAMP}\n`,
			"utf8",
		);
		fs.writeFileSync(
			stagedPath,
			`LAND_SMOKE_SCM_STAGED_${STAMP}\n`,
			"utf8",
		);
		const add = runGit(["add", "--", stagedName]);
		if (add.status !== 0)
			throw new Error("git add failed: " + add.stderr);
		const gt0 = (() => {
			const r = runGit([
				"status",
				"--porcelain=v1",
				"-z",
				"--untracked-files=all",
			]);
			if (r.status !== 0)
				return {
					entries: [],
					error: r.stderr || `git status exit ${r.status}`,
					ok: false,
				};
			const parts = r.stdout.split("\0").filter((p) => p.length > 0);
			const entries = [];
			for (let i = 0; i < parts.length; i++) {
				const p = parts[i];
				if (p.length < 4) continue;
				const xy = p.slice(0, 2);
				const rel = p.slice(3);
				if (xy[0] === "R" || xy[0] === "C") i++;
				entries.push({ basename: path.basename(rel), rel, xy });
			}
			return { entries, ok: true };
		})();
		if (!gt0.ok) throw new Error("git status failed: " + gt0.error);
		await repl.ui("workbench.view.scm", undefined, 12000);
		const rowFor = (dom, name) =>
			(dom.rows || []).find(
				(r) =>
					!r.groupLike &&
					(r.name === name ||
						r.aria.includes(name) ||
						r.text.includes(name)),
			);
		let tree =
			(
				await poll(
					async () => cdp.evalFn(pfSCMTreeState),
					(t) =>
						t.viewPresent &&
						t.viewVisible &&
						!t.hasScanningText &&
						!!rowFor(t, untrackedName) &&
						!!rowFor(t, stagedName),
					20000,
					600,
				)
			).value || (await cdp.evalFn(pfSCMTreeState));
		await sleep(1200);
		tree = await cdp.evalFn(pfSCMTreeState);
		const problems = [];
		if (!tree.viewPresent) problems.push("scmViewMissing");
		if (!tree.viewVisible) problems.push("scmViewNotVisible");
		if (tree.hasNoProvidersText) problems.push("noProvidersTextShown");
		if (tree.hasScanningText) problems.push("scanningTextShown");
		const uRow = rowFor(tree, untrackedName);
		const sRow = rowFor(tree, stagedName);
		const modifiedEntries = (gt0.entries || []).filter(
			(e) => /^.?M/.test(e.xy) && !e.xy.includes("??"),
		);
		if (!uRow) problems.push(`untrackedRowMissing:${untrackedName}`);
		else {
			if (!/Untracked/i.test(uRow.tooltip + " " + uRow.aria))
				problems.push(
					`untrackedRowTypeNotUntracked:${uRow.tooltip || uRow.aria}`,
				);
			if (!uRow.visible) problems.push("untrackedRowNotVisible");
		}
		if (!sRow) problems.push(`stagedRowMissing:${stagedName}`);
		else {
			if (
				!/Index Added|Index Modified|Added|Staged/i.test(
					sRow.tooltip + " " + sRow.aria,
				)
			)
				problems.push(
					`stagedRowTypeWrong:${sRow.tooltip || sRow.aria}`,
				);
			if (!sRow.visible) problems.push("stagedRowNotVisible");
		}
		const gtNames = new Set((gt0.entries || []).map((e) => e.basename));
		const resourceRows = tree.resourceRows || [];
		const orphanRows = resourceRows.filter(
			(r) => r.name && !gtNames.has(r.name),
		);
		if (orphanRows.length)
			problems.push(
				`domRowsNotInGitStatus:${orphanRows
					.slice(0, 4)
					.map((r) => r.name)
					.join(",")}`,
			);
		for (const e of modifiedEntries) {
			if (!rowFor(tree, e.basename))
				problems.push(`modifiedTrackedRowMissing:${e.basename}`);
		}
		const rowKeys = resourceRows
			.filter((r) => r.name)
			.map((r) => `${r.name}|${(r.tooltip || r.aria || "").trim()}`);
		const dupRows = rowKeys.filter((k, i) => rowKeys.indexOf(k) !== i);
		if (dupRows.length)
			problems.push(
				`duplicateResourceRows:${[...new Set(dupRows)]
					.slice(0, 4)
					.join(",")}`,
			);
		const expectedMin = 2 + modifiedEntries.length;
		if (resourceRows.length < expectedMin)
			problems.push(
				`resourceRowCountTooLow:${resourceRows.length}(expected>=${expectedMin})`,
			);
		// Exact row multiset against real `git status --porcelain=v1 -z
		// --untracked-files=all`: every row is identified by basename+state
		// (untracked/staged/modified), so missing, extra or duplicated rows fail.
		const classifyGitState = (xy) => {
			if (xy === "??") return "untracked";
			if (xy[0] !== " " && xy[0] !== "?") return "staged";
			if (/[MDRTA]/.test(xy[1] ?? "")) return "modified";
			return "other";
		};
		const classifyDomState = (row) => {
			const name = row.name || "";
			let identity = [row.tooltip, row.aria]
				.filter(Boolean)
				.join(" ");
			if (name) identity = identity.split(name).join(" ");
			if (/Untracked/i.test(identity)) return "untracked";
			if (
				/Index (?:Added|Modified|Deleted|Renamed|Copied)|Staged/i.test(
					identity,
				)
			)
				return "staged";
			if (
				/Modified|Deleted|Renamed|Conflict|Index Modified/i.test(
					identity,
				)
			)
				return "modified";
			return "other";
		};
		const expectedRowIdentity = (gt0.entries || [])
			.map(
				(entry) =>
					`${String(entry.basename || "").toLowerCase()}|${classifyGitState(entry.xy)}`,
			)
			.sort();
		const actualRowIdentity = resourceRows
			.map(
				(row) =>
					`${String(row.name || "").toLowerCase()}|${classifyDomState(row)}`,
			)
			.sort();
		const expectedRowCounts = {};
		const actualRowCounts = {};
		for (const key of expectedRowIdentity)
			expectedRowCounts[key] = (expectedRowCounts[key] || 0) + 1;
		for (const key of actualRowIdentity)
			actualRowCounts[key] = (actualRowCounts[key] || 0) + 1;
		const missingRowIdentity = Object.keys(expectedRowCounts).filter(
			(key) => (actualRowCounts[key] || 0) < expectedRowCounts[key],
		);
		const extraRowIdentity = Object.keys(actualRowCounts).filter(
			(key) => actualRowCounts[key] > (expectedRowCounts[key] || 0),
		);
		if (missingRowIdentity.length)
			problems.push(
				`domRowsMissingFromGitStatus:${missingRowIdentity.join(",")}`,
			);
		if (extraRowIdentity.length)
			problems.push(
				`domRowsExtraVsGitStatus:${extraRowIdentity.join(",")}`,
			);
		let diffOpened = false;
		let diffState = null;
		if (sRow) {
			await clickAt(sRow.labelX, sRow.labelY);
			const diff = await poll(
				async () => cdp.evalFn(pfDiffEditorState),
				(v) => v.present && v.visible && v.original && v.modified,
				9000,
				250,
			);
			diffOpened = diff.ok;
			diffState = diff.value || (await cdp.evalFn(pfDiffEditorState));
			if (!diffOpened) problems.push(`openDiffFailed:${stagedName}`);
			await closeActiveViaCommand();
		}
		let editorOpened = false;
		if (uRow) {
			S.trackedURIs.set(
				pathToFileURL(untrackedPath).href,
				untrackedName,
			);
			await clickAt(uRow.labelX, uRow.labelY);
			const opened = await waitForActiveFile(untrackedPath, 7000);
			editorOpened = opened.ok;
			if (!opened.ok)
				problems.push(`openEditorFailed:${untrackedName}`);
		}
		let stageAction = null;
		let stageMoved = false;
		let cachedAfterStage = [];
		if (uRow) {
			const stageBtn = (uRow.actions || []).find(
				(a) => a.visible && /^Stage Changes$/i.test(a.label),
			);
			if (!stageBtn)
				problems.push("stageActionMissingOnUntrackedRow");
			else {
				stageAction = stageBtn;
				await clickAt(stageBtn.x, stageBtn.y);
				const staged = await poll(
					async () => {
						const cached = runGit([
							"diff",
							"--cached",
							"--name-only",
						]);
						const dom = await cdp.evalFn(pfSCMTreeState);
						return {
							cached: cached.stdout
								.split(/\r?\n/)
								.map((s) => s.trim())
								.filter(Boolean),
							dom,
							row: rowFor(dom, untrackedName),
						};
					},
					(v) =>
						v.cached.includes(untrackedName) &&
						!!v.row &&
						/Index Added|Index Modified|Added|Staged/i.test(
							(v.row.tooltip || "") +
								" " +
								(v.row.aria || ""),
						) &&
						!/Untracked/i.test(v.row.tooltip || ""),
					12000,
					400,
				);
				stageMoved = staged.ok;
				cachedAfterStage = staged.value?.cached || [];
				if (!stageMoved)
					problems.push("stageActionDidNotMoveRowOrIndex");
				tree =
					staged.value?.dom || (await cdp.evalFn(pfSCMTreeState));
			}
		}
		let unstageMoved = null;
		if (stageMoved) {
			const unstageBtn = (
				rowFor(tree, untrackedName)?.actions || []
			).find((a) => a.visible && /^Unstage Changes$/i.test(a.label));
			if (!unstageBtn)
				problems.push("unstageActionMissingOnStagedRow");
			else {
				await clickAt(unstageBtn.x, unstageBtn.y);
				unstageMoved = (
					await poll(
						async () => {
							const cached = runGit([
								"diff",
								"--cached",
								"--name-only",
							]);
							const dom = await cdp.evalFn(pfSCMTreeState);
							return {
								cached: cached.stdout
									.split(/\r?\n/)
									.map((s) => s.trim())
									.filter(Boolean),
								row: rowFor(dom, untrackedName),
							};
						},
						(v) =>
							!v.cached.includes(untrackedName) &&
							!!v.row &&
							/Untracked/i.test(
								(v.row.tooltip || "") +
									" " +
									(v.row.aria || ""),
							),
						12000,
						400,
					)
				).ok;
				if (!unstageMoved)
					problems.push("unstageActionDidNotRestoreRowOrIndex");
			}
		}
		return {
			dependsOn: [
				"git extension (vscode.git) SCM provider, real repository working tree/index, SCM view DOM + resource actions",
			],
			evidence: {
				cachedAfterStage,
				diffOpened,
				diffState,
				editorOpened,
				fixture: { stagedName, untrackedName },
				groundTruth: gt0.entries,
				problems,
				resourceRows: resourceRows.map((r) => ({
					actions: (r.actions || []).map((a) => a.label),
					name: r.name,
					tooltip: r.tooltip,
				})),
				rowCounts: {
					resourceRows: resourceRows.length,
					rows: tree.rows.length,
				},
				rowMultiset: {
					actualRowCounts,
					expectedRowCounts,
					extraRowIdentity,
					missingRowIdentity,
				},
				stageAction,
				stageMoved,
				treeViewText: tree.viewTextSample,
				unstageMoved,
			},
			owner: "git extension / SCM changes tree",
			pass: problems.length === 0,
		};
	} finally {
		try {
			runGit(["reset", "-q", "--", stagedName]);
		} catch {}
		try {
			runGit(["reset", "-q", "--", untrackedName]);
		} catch {}
		try {
			if (fs.existsSync(stagedPath)) fs.unlinkSync(stagedPath);
		} catch {}
		try {
			if (fs.existsSync(untrackedPath)) fs.unlinkSync(untrackedPath);
		} catch {}
		try {
			await closeEditorFile(untrackedPath);
		} catch {}
	}
};
