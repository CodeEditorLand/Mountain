/**
 * # Mountain/Test/App/FunctionalSmoke/Program/Main.mjs: Connects to DebugREPL and CDP, runs the selected checks, writes the report and exits.
 *
 * @module Test/App/FunctionalSmoke/Program/Main
 */

import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import log from "../CommandLine/Log.mjs";
import Cdp from "../Connection/Cdp.mjs";
import cdp, { setCdp } from "../Connection/CdpState.mjs";
import parseState from "../Connection/ParseState.mjs";
import repl from "../Connection/ReplInstance.mjs";
import uriPath from "../Helper/Text/URIPath.mjs";
import sleep from "../Helper/Timing/Sleep.mjs";
import pfInstallDuplicateIDObserver from "../Page/Workbench/InstallDuplicateIDObserver.mjs";
import pfPanelState from "../Page/Workbench/PanelState.mjs";
import pfSidebarTitle from "../Page/Workbench/SidebarTitle.mjs";
import effectivePrettierMode from "../Prettier/EffectiveMode.mjs";
import checks from "../State/Checks.mjs";
import results from "../State/Results.mjs";
import S from "../State/Session.mjs";
import opts from "../Value/Options.mjs";
import cleanup from "./Cleanup.mjs";

export default async () => {
	const startedAt = new Date().toISOString();
	// Wait for REPL ready=true (retry connection refused until deadline).
	const readyDeadline = Date.now() + Math.max(opts.timeout, 5000);
	let lastState = null,
		lastErr = null,
		ready = false;
	while (Date.now() < readyDeadline) {
		try {
			const st = parseState(await repl.send("state", 4000));
			lastState = st;
			lastErr = null;
			if (st.ready === true) {
				ready = true;
				S.replPID = st.pid;
				S.readyState = st;
				break;
			}
		} catch (e) {
			lastErr = String(e.message || e);
		}
		await sleep(300);
	}
	if (!ready) {
		const msg = {
			error: lastErr || "REPL never reported ready=true",
			fatal: true,
			lastState,
			port: opts.port,
			stage: "repl-ready",
		};
		if (opts.JSON)
			process.stdout.write(JSON.stringify(msg, null, 2) + "\n");
		else console.error("functional-smoke: " + JSON.stringify(msg));
		repl.close();
		process.exit(2);
	}
	// Connect CDP (optional for REPL-only, but DOM checks fail without it).
	if (opts.cdpPort > 0) {
		try {
			setCdp(new Cdp(opts.cdpPort, Math.min(opts.timeout, 12000)));
			await cdp.connect();
			S.cdpTarget = cdp.target;
		} catch (e) {
			setCdp(null);
			S.cdpError = String(e.message || e);
		}
	} else S.cdpError = "CDP disabled (--cdp-port 0 or CdpPort off/invalid)";
	if (cdp) {
		try {
			await cdp.evalFn(pfInstallDuplicateIDObserver);
		} catch {
			/* dom.unique-ids reports observer installation state */
		}
		try {
			S.initialSidebar = await cdp.evalFn(pfSidebarTitle);
			const p = await cdp.evalFn(pfPanelState);
			S.panelVisibleBefore =
				!!p.panelRect &&
				p.panelRect[3] > 20 &&
				!/hidden/.test(p.panelClass || "");
		} catch {
			/* ignore */
		}
	}
	// Resolve scratch dir from REPL workspace when not passed explicitly.
	if (opts.scratch) S.scratchDir = path.resolve(opts.scratch);
	if (!S.scratchDir) {
		try {
			const ws = await repl.snap("workspace", 10000);
			if (ws.ok && ws.json.folders?.[0]) {
				const p = uriPath(ws.json.folders[0].uri);
				if (p && fs.existsSync(p)) S.scratchDir = path.resolve(p);
			}
		} catch {
			/* ignore */
		}
	}
	if (!S.scratchDir)
		S.scratchDir = path.resolve(
			process.env.LAND_SMOKE_SCRATCH ||
				path.join(os.tmpdir(), "land-functional-smoke-scratch"),
		);
	log(
		`functional-smoke: REPL 127.0.0.1:${opts.port} pid=${S.replPID} ready=true; CDP ${cdp ? "127.0.0.1:" + opts.cdpPort : "unavailable (" + S.cdpError + ")"}; scratch=${S.scratchDir}; mode=${opts.quick ? "quick" : "full"}; timeout=${opts.timeout}ms`,
	);
	// Select checks.
	let selected = checks;
	if (opts.only && opts.only.length)
		selected = checks.filter((c) =>
			opts.only.some(
				(tok) => c.id === tok || c.id.startsWith(tok) || c.area === tok,
			),
		);
	else if (opts.quick) selected = checks.filter((c) => c.quick);
	if (opts.list) {
		for (const c of checks)
			log(
				`${c.quick ? "quick" : "full "} ${c.id} [${c.area}] ${c.title}`,
			);
		repl.close();
		if (cdp) cdp.close();
		process.exit(0);
	}
	let cleanupInfo = null;
	let residualResult = null;
	try {
		for (const c of selected)
			await (async (id, area, title, fn, meta = {}) => {
				const started = Date.now();
				let status = "PASS",
					evidence = null,
					note = null,
					error = null,
					skipped = false;
				try {
					const out = await fn();
					if (
						out &&
						typeof out === "object" &&
						("pass" in out || "skip" in out || "warn" in out)
					) {
						evidence = out.evidence ?? null;
						note = out.note ?? null;
						if (out.skip) {
							status = "SKIP";
							skipped = true;
						} else if (!out.pass) status = "FAIL";
						else status = out.warn ? "WARN" : "PASS";
					} else evidence = out ?? null;
				} catch (e) {
					status = "FAIL";
					error =
						e && e.stack
							? e.stack.split("\n").slice(0, 5).join("\n")
							: String(e);
				}
				const r = {
					area,
					durationMs: Date.now() - started,
					id,
					status,
					title,
				};
				if (meta.dependsOn) r.dependsOn = meta.dependsOn;
				if (meta.owner) r.owner = meta.owner;
				if (note) r.note = note;
				if (error) r.error = error;
				r.evidence = evidence;
				results.push(r);
				if (!opts.JSON) {
					log(
						`${status.padEnd(4)} ${id} - ${title} (${r.durationMs}ms)`,
					);
					if (status === "FAIL")
						log(
							"     " +
								JSON.stringify({
									error: r.error,
									evidence,
									note,
								}).slice(0, 1800),
						);
					else if (status === "WARN" || status === "SKIP")
						log("     " + (note || ""));
				}
				return r;
			})(c.id, c.area, c.title, c.fn, c.meta);
	} finally {
		cleanupInfo = await cleanup();
		const res = cleanupInfo.steps.find((s) => s.step === "residual") || {};
		const overlays = res.overlays || {};
		const residualProblems = [];
		if ((res.tempFilesRemaining || []).length)
			residualProblems.push(
				"temp files remain: " + res.tempFilesRemaining.join(","),
			);
		if ((res.leakedPIDsAlive || []).length)
			residualProblems.push(
				"terminal pids alive: " + res.leakedPIDsAlive.join(","),
			);
		if ((res.ourTabsRemaining || []).length)
			residualProblems.push(
				"our editor tabs remain: " + res.ourTabsRemaining.join(","),
			);
		if (res.dialogScriptRemaining)
			residualProblems.push("dialog helper script remains");
		if (
			res.overlays &&
			(overlays.quickInput ||
				overlays.menus > 0 ||
				overlays.find > 0 ||
				overlays.suggest > 0)
		)
			residualProblems.push(
				"overlay remains: " + JSON.stringify(overlays),
			);
		if (res.dialogsRemaining)
			residualProblems.push("native dialog remains");
		if ((res.ourTerminalsRemaining || []).length)
			residualProblems.push(
				"our terminal instances remain: " +
					res.ourTerminalsRemaining.join(","),
			);
		residualResult = {
			area: "cleanup",
			durationMs: 0,
			evidence: {
				residualProblems,
				...res,
				cleanupSteps: cleanupInfo.steps.filter(
					(s) => s.step !== "residual",
				),
				cleanupErrors: cleanupInfo.errors,
			},
			id: "cleanup.residual",
			status: residualProblems.length ? "FAIL" : "PASS",
			title: "Suite leaves no temp files, our editors/terminals, overlays or native dialogs behind",
		};
		results.push(residualResult);
		if (!opts.JSON) {
			log(
				`${residualResult.status.padEnd(4)} ${residualResult.id} - ${residualResult.title}`,
			);
			if (residualResult.status === "FAIL")
				log("     " + JSON.stringify(residualProblems));
		}
		try {
			repl.close();
		} catch {}
		try {
			if (cdp) cdp.close();
		} catch {}
	}
	const counts = {
		fail: results.filter((r) => r.status === "FAIL").length,
		pass: results.filter((r) => r.status === "PASS").length,
		skip: results.filter((r) => r.status === "SKIP").length,
		total: results.length,
		warn: results.filter((r) => r.status === "WARN").length,
	};
	const finishedAt = new Date().toISOString();
	const report = {
		binding:
			results.find((r) => r.id === "package.binding")?.evidence ?? null,
		cleanup: cleanupInfo,
		console: cdp
			? {
					errorCount: cdp.consoleErrors.length,
					errors: cdp.consoleErrors.slice(0, 20),
					warningCount: cdp.consoleWarnings.length,
					warnings: cdp.consoleWarnings.slice(0, 10),
				}
			: null,
		counts,
		durationMs: Date.parse(finishedAt) - Date.parse(startedAt),
		failures: results
			.filter((r) => r.status === "FAIL")
			.map((r) => ({
				area: r.area,
				dependsOn: r.dependsOn,
				error: r.error,
				id: r.id,
				note: r.note,
				owner: r.owner,
				title: r.title,
			})),
		finishedAt,
		mode: opts.quick ? "quick" : "full",
		options: {
			cdpPort: opts.cdpPort,
			conformance: opts.conformance === true,
			expectPackageSHA256: opts.expectPackageSHA256,
			expectProcessID: Number.isFinite(opts.expectProcessID)
				? opts.expectProcessID
				: null,
			extensionRoot: opts.extensionRoot,
			noAlert: opts.noAlert,
			packageDirectory: opts.packageDirectory,
			port: opts.port,
			prettierMode: effectivePrettierMode(),
			profile: opts.profile,
			timeoutMs: opts.timeout,
		},
		results,
		schema: 1,
		skips: results
			.filter((r) => r.status === "SKIP")
			.map((r) => ({ id: r.id, note: r.note })),
		startedAt,
		target: {
			cdp: cdp
				? { port: opts.cdpPort, target: S.cdpTarget }
				: { unavailable: S.cdpError || "not connected" },
			gates: S.gates
				? {
						build: S.gates.build,
						compiledTrue: Object.keys(
							S.gates.compiled || {},
						).filter((k) => S.gates.compiled[k]),
						runtime: S.gates.runtime,
					}
				: null,
			repl: {
				pid: S.replPID,
				port: opts.port,
				ready: true,
				state: S.readyState,
			},
			scratchDir: S.scratchDir,
		},
		tool: "functional-smoke.mjs",
		warnings: results
			.filter((r) => r.status === "WARN")
			.map((r) => ({ id: r.id, note: r.note })),
	};
	if (opts.JSON) process.stdout.write(JSON.stringify(report, null, 2) + "\n");
	else {
		log("\n=== functional-smoke summary ===");
		log(
			`target: REPL 127.0.0.1:${opts.port} pid=${S.replPID}; CDP ${cdp ? "127.0.0.1:" + opts.cdpPort : "unavailable"}; scratch=${S.scratchDir}; mode=${opts.quick ? "quick" : "full"}`,
		);
		log(
			`checks: ${counts.total} total, ${counts.pass} PASS, ${counts.fail} FAIL, ${counts.warn} WARN, ${counts.skip} SKIP`,
		);
		if (counts.fail) {
			log("failures:");
			for (const r of results.filter((x) => x.status === "FAIL"))
				log(
					`  - ${r.id}: ${r.title}${r.owner ? " [owner: " + r.owner + "]" : ""}`,
				);
		}
		if (counts.warn) {
			log("warnings:");
			for (const r of results.filter((x) => x.status === "WARN"))
				log(`  - ${r.id}: ${r.note || ""}`);
		}
		if (counts.skip) {
			log("skips:");
			for (const r of results.filter((x) => x.status === "SKIP"))
				log(`  - ${r.id}: ${r.note || ""}`);
		}
		const con = report.console;
		if (con && con.errorCount) {
			log(
				`console errors observed: ${con.errorCount} (first: ${String(con.errors[0]?.text || "").slice(0, 180)})`,
			);
		}
		log(
			`report JSON is available with --JSON (started ${startedAt}, finished ${finishedAt}).`,
		);
	}
	process.exit(counts.fail > 0 ? 1 : 0);
};
