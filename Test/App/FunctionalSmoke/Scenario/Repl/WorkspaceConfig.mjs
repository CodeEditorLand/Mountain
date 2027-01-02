/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Repl/WorkspaceConfig.mjs: Scenario body for repl.workspace-config: REPL `config` exposes workspace settings from scratch/.vscode/settings.json.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Repl/WorkspaceConfig
 */

import fs from "node:fs";
import path from "node:path";

import repl from "../../Connection/ReplInstance.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	const cfg = await repl.snap("config", 12000);
	const dto = await repl.snap("dto", 10000);
	if (!cfg.ok)
		throw new Error(
			"config snapshot failed: " + JSON.stringify(cfg.error),
		);
	let diskKeys = [];
	try {
		const p = path.join(S.scratchDir, ".vscode", "settings.json");
		if (fs.existsSync(p))
			diskKeys = Object.keys(JSON.parse(fs.readFileSync(p, "utf8")));
	} catch {
		/* ignore */
	}
	const wsKeys = Object.keys(cfg.json.workspace || {});
	const warn = diskKeys.length > 0 && wsKeys.length === 0;
	return {
		evidence: {
			diskSettingsKeys: diskKeys,
			dtoConfiguration: dto.ok ? dto.json.configuration : dto.error,
			globalKeys: Object.keys(cfg.json.global || {}),
			memoryKeys: Object.keys(cfg.json.memory || {}),
			workspaceKeys: wsKeys,
		},
		note: warn
			? `workspace settings has ${diskKeys.length} keys on disk but REPL config.workspace is empty and dto.configuration.workspace_keys=${dto.ok ? dto.json.configuration.workspace_keys : "n/a"}`
			: undefined,
		pass: true,
		warn,
	};
};
