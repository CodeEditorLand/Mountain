/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Process/RunGit.mjs: Runs git in the scratch workspace and returns status and trimmed output.
 *
 * @module Test/App/FunctionalSmoke/Helper/Process/RunGit
 */

import { spawnSync } from "node:child_process";

import S from "../../State/Session.mjs";

export default (args) => {
	const r = spawnSync("git", args, {
		cwd: S.scratchDir,
		encoding: "utf8",
		timeout: 20000,
	});
	return {
		status: r.status,
		stderr: String(r.stderr || "").trim(),
		stdout: String(r.stdout || "").trim(),
	};
};
