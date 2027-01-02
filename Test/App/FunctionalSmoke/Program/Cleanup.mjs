/**
 * # Mountain/Test/App/FunctionalSmoke/Program/Cleanup.mjs: Runs the suite cleanup steps and collects residual verification evidence.
 *
 * @module Test/App/FunctionalSmoke/Program/Cleanup
 */

import fs from "node:fs";
import path from "node:path";

import cdp from "../Connection/CdpState.mjs";
import repl from "../Connection/ReplInstance.mjs";
import dialogHelper from "../Dialog/Helper.mjs";
import listDialogs from "../Dialog/ListDialogs.mjs";
import closeEditorFile from "../Helper/Editor/CloseEditorFile.mjs";
import closeSettingsEditor from "../Helper/Editor/CloseSettingsEditor.mjs";
import ensureMenusClosed from "../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../Helper/Input/EnsureQuickClosed.mjs";
import pressEscape from "../Helper/Input/PressEscape.mjs";
import isPIDAlive from "../Helper/Process/IsPIDAlive.mjs";
import terminalInstances from "../Helper/Terminal/TerminalInstances.mjs";
import uriPath from "../Helper/Text/URIPath.mjs";
import sleep from "../Helper/Timing/Sleep.mjs";
import pfEditorTabs from "../Page/Editor/EditorTabs.mjs";
import pfNotificationCleanup from "../Page/Notification/NotificationCleanup.mjs";
import pfPanelState from "../Page/Workbench/PanelState.mjs";
import pfSidebarTitle from "../Page/Workbench/SidebarTitle.mjs";
import pfVisibleOverlays from "../Page/Workbench/VisibleOverlays.mjs";
import S from "../State/Session.mjs";
import isWin from "../Value/IsWindows.mjs";
import STAMP from "../Value/Stamp.mjs";

export default async () => {
	const info = { errors: [], steps: [] };
	const step = async (name, fn) => {
		try {
			const r = await fn();
			info.steps.push({
				step: name,
				...(r && typeof r === "object" ? r : { result: r }),
			});
		} catch (e) {
			info.errors.push({ error: String(e.message || e), step: name });
		}
	};
	// 1. Close quick inputs, menus, find/suggest widgets.
	await step("dismiss-overlays", async () => {
		if (!cdp || !cdp.attached) return { skipped: "cdp unavailable" };
		await ensureQuickClosed();
		await ensureMenusClosed();
		for (let i = 0; i < 3; i++) {
			const ov = await cdp.evalFn(pfVisibleOverlays);
			if (!ov.find && !ov.suggest && !ov.hover) break;
			await pressEscape();
			await sleep(200);
		}
		try {
			await cdp.evalFn(pfNotificationCleanup);
		} catch {
			/* ignore */
		}
		return { overlays: await cdp.evalFn(pfVisibleOverlays) };
	});
	// 2. Close editors opened by this suite.
	await step("close-tracked-editors", async () => {
		if (!cdp || !cdp.attached) return { skipped: "cdp unavailable" };
		const closed = [];
		const failed = [];
		for (const [uri, base] of [...S.trackedURIs.entries()].sort(
			(a, b) =>
				(a[1] === "README.md" ? 1 : 0) - (b[1] === "README.md" ? 1 : 0),
		)) {
			const p = uriPath(uri);
			if (!p) continue;
			let ok = false;
			try {
				ok = await closeEditorFile(p);
			} catch (e) {
				failed.push({ base, error: String(e.message || e) });
				continue;
			}
			closed.push({ base, ok });
			if (!ok) failed.push({ base });
		}
		if (S.settingsOpened) {
			try {
				await closeSettingsEditor();
				closed.push({ base: "Settings", ok: true });
			} catch (e) {
				failed.push({
					base: "Settings",
					error: String(e.message || e),
				});
			}
		}
		return {
			closed,
			failed,
			remainingTabs: await cdp.evalFn(pfEditorTabs),
		};
	});
	// 3. Kill terminals created by this suite and reap leaked pty processes.
	await step("terminals", async () => {
		const created = [...S.createdTerminalIDs];
		const pids = [...S.createdTerminalPIDs];
		const result = {
			createdIDs: created,
			forcedKilledPIDs: [],
			killedInstances: [],
			leakedPIDs: [],
			pids,
		};
		if (created.length > 0) {
			try {
				if (
					(await terminalInstances()).some((i) =>
						created.includes(i.id),
					)
				) {
					try {
						await repl.ui(
							"workbench.action.terminal.kill",
							undefined,
							10000,
						);
					} catch {
						/* ignore */
					}
					await sleep(1500);
				}
				const list2 = await terminalInstances();
				for (const inst of list2.filter((i) =>
					created.includes(i.id),
				)) {
					try {
						await repl.evalFn((id) => {
							const i = (
								globalThis.__CEL_SERVICES__.Terminal
									.instances || []
							).find((x) => x.instanceId === id);
							if (i && typeof i.dispose === "function")
								i.dispose();
							return true;
						}, inst.id);
						result.killedInstances.push(inst.id);
					} catch {
						/* ignore */
					}
				}
				await sleep(800);
			} catch (e) {
				result.error = String(e.message || e);
			}
		}
		for (const pid of pids)
			if (isPIDAlive(pid)) {
				result.leakedPIDs.push(pid);
				try {
					process.kill(pid);
					result.forcedKilledPIDs.push(pid);
				} catch (e) {
					result.forceError = String(e.message || e);
				}
			}
		await sleep(400);
		result.stillAlive = pids.filter((pid) => isPIDAlive(pid));
		try {
			result.instancesAfter = await terminalInstances();
		} catch {
			/* ignore */
		}
		// Close the panel only if it was hidden before this run and no terminal instances remain.
		if (S.panelVisibleBefore === false) {
			try {
				if (
					(await terminalInstances()).length === 0 &&
					cdp &&
					cdp.attached
				) {
					const p = await cdp.evalFn(pfPanelState);
					if (
						p.panelRect &&
						p.panelRect[3] > 20 &&
						!/hidden/.test(p.panelClass || "")
					) {
						await repl.ui(
							"workbench.action.closePanel",
							undefined,
							8000,
						);
						await sleep(300);
						result.panelClosed = true;
					}
				}
			} catch {
				/* ignore */
			}
		}
		return result;
	});
	// 4. Ensure no alert dialog from this suite remains.
	await step("alert-dialog", async () => {
		if (!isWin || !S.replPID) return { skipped: "not windows / no pid" };
		const title = S.alertTitle || `Land Smoke ${STAMP}`;
		let found = await listDialogs(title);
		if (!found.dialogs.length) return { dialogs: [] };
		const click = dialogHelper("click", title, 1);
		await sleep(900);
		found = await listDialogs(title);
		if (found.dialogs.length) {
			const close = dialogHelper("close", title);
			await sleep(700);
			return {
				click,
				close,
				remaining: (await listDialogs(title)).dialogs.length,
			};
		}
		return { click, remaining: 0 };
	});
	// 5. Remove temp files and the dialog helper script.
	await step("temp-files", async () => {
		const removed = [];
		const failed = [];
		for (const f of S.tempFiles) {
			try {
				if (fs.existsSync(f)) fs.rmSync(f, { force: true });
				removed.push(path.basename(f));
			} catch (e) {
				failed.push({
					error: String(e.message || e),
					file: path.basename(f),
				});
			}
		}
		return {
			failed,
			removed,
			stillPresent: [...S.tempFiles]
				.filter((f) => fs.existsSync(f))
				.map((f) => path.basename(f)),
		};
	});
	await step("dialog-helper-script", async () => {
		if (S.dialogScript && fs.existsSync(S.dialogScript)) {
			fs.rmSync(S.dialogScript, { force: true });
			return { removed: true };
		}
		return { removed: false };
	});
	// 6. Restore sidebar view to what it was before the suite (best effort).
	await step("restore-sidebar", async () => {
		if (!cdp || !cdp.attached || !S.initialSidebar)
			return { skipped: true };
		const cur = await cdp.evalFn(pfSidebarTitle);
		if (cur && S.initialSidebar && cur.startsWith(S.initialSidebar))
			return { already: cur };
		const map = {
			Explorer: "workbench.view.explorer",
			Extensions: "workbench.view.extensions",
			Run: "workbench.view.debug",
			Search: "workbench.view.search",
			"Source Control": "workbench.view.scm",
			Testing: "workbench.view.testing",
		};
		const key = Object.keys(map).find((k) =>
			S.initialSidebar.startsWith(k),
		);
		if (!key)
			return { current: cur, initial: S.initialSidebar, skipped: true };
		try {
			await repl.ui(map[key], undefined, 8000);
			await sleep(300);
		} catch {
			/* ignore */
		}
		return {
			current: await cdp.evalFn(pfSidebarTitle),
			restored: map[key],
		};
	});
	// 7. Residual checks (while connections are still open).
	await step("residual", async () => {
		const residual = {};
		residual.tempFilesRemaining = [...S.tempFiles]
			.filter((f) => fs.existsSync(f))
			.map((f) => path.basename(f));
		residual.leakedPIDsAlive = [...S.createdTerminalPIDs].filter((pid) =>
			isPIDAlive(pid),
		);
		residual.dialogScriptRemaining = !!(
			S.dialogScript && fs.existsSync(S.dialogScript)
		);
		if (cdp && cdp.attached) {
			try {
				residual.overlays = await cdp.evalFn(pfVisibleOverlays);
			} catch (e) {
				residual.overlaysError = String(e.message || e);
			}
			try {
				residual.tabs = await cdp.evalFn(pfEditorTabs);
				residual.ourTabsRemaining = residual.tabs
					.filter(
						(t) =>
							[...S.trackedURIs.values()].includes(
								String(t.label || ""),
							) || /^\.land-smoke-/.test(String(t.label || "")),
					)
					.map((t) => t.label);
			} catch (e) {
				residual.tabsError = String(e.message || e);
			}
			try {
				residual.settingsEditorOpen = await cdp.evalFn(
					() => !!document.querySelector(".settings-editor"),
				);
			} catch {
				/* ignore */
			}
		}
		if (isWin && S.replPID) {
			try {
				residual.dialogsRemaining = (
					await listDialogs(`Land Smoke ${STAMP}`)
				).dialogs.length;
			} catch {
				/* ignore */
			}
		}
		try {
			residual.ourTerminalsRemaining = (await terminalInstances())
				.filter((i) => S.createdTerminalIDs.has(i.id))
				.map((i) => i.id);
		} catch {
			/* ignore */
		}
		return residual;
	});
	return info;
};
