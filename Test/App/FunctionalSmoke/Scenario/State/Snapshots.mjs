/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/State/Snapshots.mjs: Scenario body for state.snapshots: REPL snapshots app/workspace/dto/window/gates parse and agree on PID/readiness.
 *
 * @module Test/App/FunctionalSmoke/Scenario/State/Snapshots
 */

import repl from "../../Connection/ReplInstance.mjs";
import S from "../../State/Session.mjs";
import opts from "../../Value/Options.mjs";

export default async () => {
	const [app, workspace, dto, win, gates] = await Promise.all(
		["app", "workspace", "dto", "window", "gates"].map((f) =>
			repl.snap(f, 12000),
		),
	);
	const pass =
		app.ok &&
		workspace.ok &&
		dto.ok &&
		win.ok &&
		gates.ok &&
		app.json.pid === S.replPID &&
		app.json.ready.handle === true &&
		app.json.ready.runtime === true &&
		gates.json.compiled.DebugREPL === true &&
		gates.json.repl.bound_port === opts.port &&
		Array.isArray(win.json.windows) &&
		win.json.windows.length >= 1;
	S.gates = gates.ok ? gates.json : null;
	return {
		evidence: {
			app: app.ok
				? {
						commands: app.json.commands,
						documents: app.json.documents,
						extensions: app.json.extensions,
						lifecycle_phase: app.json.lifecycle_phase,
						pid: app.json.pid,
						ready: app.json.ready,
						route: app.json.route,
						uptime_ms: app.json.uptime_ms,
						windows: app.json.windows,
						workspace: app.json.workspace,
					}
				: app,
			dto: dto.ok
				? {
						configuration: dto.json.configuration,
						extension_descriptions:
							dto.json.extension_descriptions,
						open_documents: Object.keys(
							dto.json.open_documents || {},
						),
						workspace_folders: dto.json.workspace_folders,
					}
				: dto,
			gates: gates.ok
				? {
						build: gates.json.build,
						compiledTrue: Object.keys(
							gates.json.compiled || {},
						).filter((k) => gates.json.compiled[k]),
						repl: gates.json.repl,
						runtime: gates.json.runtime,
					}
				: gates,
			window: win.ok
				? {
						count: win.json.count,
						state: win.json.state,
						windows: (win.json.windows || []).map((w) => ({
							focused: w.focused,
							inner_size: w.inner_size,
							label: w.label,
							outer_position: w.outer_position,
							title: w.title,
							url: w.url,
							visible: w.visible,
						})),
					}
				: win,
			workspace: workspace.ok
				? {
						active_document: workspace.json.active_document,
						configuration_path:
							workspace.json.configuration_path,
						folder_count: workspace.json.folder_count,
						folders: workspace.json.folders,
						identifier: workspace.json.identifier,
						open_document_count:
							workspace.json.open_document_count,
						open_documents: workspace.json.open_documents,
						trusted: workspace.json.trusted,
						workspace_configuration_keys: Object.keys(
							workspace.json.workspace_configuration || {},
						),
					}
				: workspace,
		},
		pass,
	};
};
