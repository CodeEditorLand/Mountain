/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Extension/ViewBuiltin.mjs: Scenario body for extensions.view-builtin: Extensions view @builtin search shows built-in extensions.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Extension/ViewBuiltin
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	const open = await repl.ui(
		"workbench.view.extensions",
		undefined,
		10000,
	);
	await sleep(1200);
	const search = await repl.ui(
		"workbench.extensions.search",
		["@builtin"],
		10000,
	);
	const r = await poll(
		async () =>
			cdp.evalFn(() => {
				const v = document.querySelector(".extensions-viewlet");
				const rows = [
					...document.querySelectorAll(
						".extensions-viewlet .monaco-list-row",
					),
				];
				return {
					bodySnippet: (v?.textContent || "")
						.replace(/\s+/g, " ")
						.slice(0, 240),
					categories: [
						...document.querySelectorAll(
							".extensions-viewlet .composite.title, .extensions-viewlet .pane-header, .extensions-viewlet .category-title",
						),
					].map((e) => e.textContent.trim().slice(0, 60)),
					emptyText: (
						v?.querySelector(
							".message-container, .no-results, .empty-message",
						)?.textContent || ""
					)
						.replace(/\s+/g, " ")
						.slice(0, 120),
					rowLabels: rows
						.map((e) =>
							(
								e.querySelector(".name")?.textContent ||
								e.getAttribute("aria-label") ||
								""
							)
								.trim()
								.slice(0, 80),
						)
						.filter(Boolean),
					rows: rows.length,
					sample: rows
						.slice(0, 8)
						.map((e) =>
							(
								e.querySelector(".name")?.textContent ||
								e.getAttribute("aria-label") ||
								""
							)
								.trim()
								.slice(0, 80),
						),
					viewlet: !!v,
				};
			}),
		(v) =>
			v.viewlet &&
			(v.rows > 0 ||
				/No extensions found/i.test(
					v.emptyText + " " + v.bodySnippet,
				)),
		6000,
		300,
	);
	const v = r.value || {};
	const rowLabels = v.rowLabels || [];
	const duplicateRowLabels = [
		...new Set(
			rowLabels.filter(
				(label, index) => rowLabels.indexOf(label) !== index,
			),
		),
	];
	const everyRowHasIdentity = rowLabels.length === v.rows;
	return {
		dependsOn: ["built-in extensions discovered by the extension scan"],
		evidence: {
			duplicateRowLabels,
			everyRowHasIdentity,
			openReply: open,
			searchReply: search,
			view: v,
		},
		owner: "extensions view / built-in extensions",
		pass:
			r.ok &&
			v.rows > 0 &&
			everyRowHasIdentity &&
			duplicateRowLabels.length === 0,
	};
};
