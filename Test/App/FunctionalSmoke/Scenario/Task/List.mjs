/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Task/List.mjs: Scenario body for tasks.list: TaskService.getWorkspaceTasks resolves with the scratch .vscode/tasks.json tasks.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Task/List
 */

import fs from "node:fs";
import path from "node:path";

import repl from "../../Connection/ReplInstance.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	// getWorkspaceTasks() returns a Map keyed by folder URI (plus a "settings" key) whose values are
	// IWorkspaceTaskGroup-ish objects: { workspaceFolder, set: { tasks: [...] }, configurations: { byIdentifier: {...} }, hasErrors }.
	// Earlier this helper flattened only one level and treated the group object itself as a task, so it never saw value.set.tasks.
	const r = await repl.evalFn(async () => {
		const ts = globalThis.__CEL_SERVICES__.Tasks;
		if (!ts || typeof ts.getWorkspaceTasks !== "function")
			return { noService: true };
		const res = await Promise.race([
			ts.getWorkspaceTasks(),
			new Promise((r) => setTimeout(() => r("__TIMEOUT__"), 5000)),
		]);
		if (res === "__TIMEOUT__") return { timedOut: true };
		const labelOf = (t) =>
			t
				? (t._label ??
					t.configurationProperties?.name ??
					t.label ??
					t.configuration?.label ??
					null)
				: null;
		const out = [];
		const push = (t, src) => {
			const label = labelOf(t);
			if (label) out.push({ label, src });
		};
		const mapKeys = [];
		const shape = {};
		if (res instanceof Map) {
			for (const [k, v] of res) {
				mapKeys.push(String(k));
				if (!v || typeof v !== "object") continue;
				const src = String(k).slice(0, 60);
				shape[src] = {
					byIdentifier: v.configurations?.byIdentifier
						? Object.keys(v.configurations.byIdentifier).length
						: null,
					hasErrors: v.hasErrors ?? null,
					keys: Object.keys(v).slice(0, 12),
					setTasks: Array.isArray(v.set?.tasks)
						? v.set.tasks.length
						: null,
				};
				if (Array.isArray(v.set?.tasks))
					v.set.tasks.forEach((t) => push(t, src + ":set.tasks"));
				if (v.configurations?.byIdentifier)
					for (const t of Object.values(
						v.configurations.byIdentifier,
					))
						push(t, src + ":byIdentifier");
				if (Array.isArray(v.tasks))
					v.tasks.forEach((t) => push(t, src + ":tasks"));
				if (Array.isArray(v))
					v.forEach((t) => push(t, src + ":array"));
				if (
					labelOf(v) &&
					!Array.isArray(v.set?.tasks) &&
					!Array.isArray(v.tasks)
				)
					push(v, src + ":value");
			}
		} else if (Array.isArray(res)) res.forEach((t) => push(t, "array"));
		else if (res && typeof res === "object")
			for (const k of Object.keys(res)) {
				const v = res[k];
				if (Array.isArray(v)) v.forEach((t) => push(t, k));
				else if (v && typeof v === "object") {
					if (Array.isArray(v.set?.tasks))
						v.set.tasks.forEach((t) =>
							push(t, k + ":set.tasks"),
						);
					else push(v, k);
				}
			}
		// Preferred public accessor when present: Tasks.tasks() -> Task[].
		let apiTasks = null;
		try {
			if (typeof ts.tasks === "function") {
				const listed = await Promise.race([
					ts.tasks(),
					new Promise((r) =>
						setTimeout(() => r("__TIMEOUT__"), 3000),
					),
				]);
				if (Array.isArray(listed))
					apiTasks = listed.map((t) => ({
						label: labelOf(t),
						scope: t._scope ?? null,
						type: t._source?.kind ?? null,
					}));
			}
		} catch (e) {
			apiTasks = { error: String(e.message || e) };
		}
		return {
			apiTasks,
			mapKeys,
			shape,
			tasks: out,
			type: res && res.constructor && res.constructor.name,
		};
	});
	let disk = [];
	try {
		disk = (
			JSON.parse(
				fs.readFileSync(
					path.join(S.scratchDir, ".vscode", "tasks.json"),
					"utf8",
				),
			).tasks || []
		).map((t) => t.label);
	} catch {
		/* ignore */
	}
	const apiLabels = Array.isArray(r.apiTasks)
		? r.apiTasks.map((t) => t.label).filter(Boolean)
		: [];
	const mapLabels = (r.tasks || []).map((t) => t.label).filter(Boolean);
	const apiDuplicates = ((values) => [
		...new Set(
			values.filter(
				(value, index) => values.indexOf(value) !== index,
			),
		),
	])(apiLabels);
	const labels = [...new Set([...apiLabels, ...mapLabels])];
	const missingDiskLabels = disk.filter(
		(label) => !labels.includes(label),
	);
	const extraLabels = apiLabels.filter((label) => !disk.includes(label));
	const pass =
		!r.timedOut &&
		!r.noService &&
		disk.length > 0 &&
		missingDiskLabels.length === 0 &&
		extraLabels.length === 0 &&
		apiDuplicates.length === 0;
	return {
		dependsOn: [
			"TaskService workspace task resolution (task system registration)",
		],
		evidence: {
			apiDuplicates,
			apiLabels,
			diskTaskLabels: disk,
			extraLabels,
			mapLabels,
			missingDiskLabels,
			resolvedLabels: labels,
			serviceResult: r,
		},
		owner: "tasks agent / TaskService",
		pass,
	};
};
