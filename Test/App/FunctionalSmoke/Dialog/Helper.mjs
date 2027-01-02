/**
 * # Mountain/Test/App/FunctionalSmoke/Dialog/Helper.mjs: Runs the temporary PowerShell native dialog helper.
 *
 * @module Test/App/FunctionalSmoke/Dialog/Helper
 */

import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import S from "../State/Session.mjs";
import isWin from "../Value/IsWindows.mjs";
import DIALOG_PS1 from "./Script.mjs";

export default (action, title, buttonID = 1) => {
	if (!isWin || !S.replPID) return { available: false };
	if (!S.dialogScript) {
		S.dialogScript = path.join(
			os.tmpdir(),
			`land-smoke-dialog-${process.pid}.ps1`,
		);
		fs.writeFileSync(S.dialogScript, DIALOG_PS1, "utf8");
	}
	const r = spawnSync(
		"powershell.exe",
		[
			"-NoProfile",
			"-NonInteractive",
			"-ExecutionPolicy",
			"Bypass",
			"-File",
			S.dialogScript,
			"-ProcessID",
			String(S.replPID),
			"-Title",
			String(title || ""),
			"-Action",
			action,
			"-ButtonID",
			String(buttonID),
		],
		{ encoding: "utf8", timeout: 20000, windowsHide: true },
	);
	const out = String(r.stdout || "")
		.replace(/^\uFEFF/, "")
		.trim();
	let json = null;
	try {
		json = out ? JSON.parse(out) : null;
	} catch {
		json = null;
	}
	return {
		available: true,
		json,
		raw: json ? undefined : out.slice(0, 400),
		status: r.status,
		stderr: String(r.stderr || "").slice(0, 300) || undefined,
	};
};
