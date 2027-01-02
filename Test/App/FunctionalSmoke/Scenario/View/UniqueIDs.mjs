/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/View/UniqueIDs.mjs: Scenario body for dom.unique-ids: Every DOM id under .monaco-workbench is unique (including ids observed during the suite) and workbench parts appear once.
 *
 * @module Test/App/FunctionalSmoke/Scenario/View/UniqueIDs
 */

import cdp from "../../Connection/CdpState.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfInstallDuplicateIDObserver from "../../Page/Workbench/InstallDuplicateIDObserver.mjs";

export default async () => {
	try {
		await cdp.evalFn(pfInstallDuplicateIDObserver);
	} catch {
		/* reported below */
	}
	await sleep(800);
	const snap = await cdp.evalFn(() => {
		const root = document.querySelector(".monaco-workbench");
		const nodes = root ? [...root.querySelectorAll("[id]")] : [];
		if (root && root.id) nodes.push(root);
		const map = new Map();
		for (const el of nodes) {
			if (!el.id) continue;
			if (!map.has(el.id)) map.set(el.id, []);
			const r = el.getBoundingClientRect();
			map.get(el.id).push({
				cls: String(el.className || "").slice(0, 120),
				rect: [r.x, r.y, r.width, r.height].map(Math.round),
				tag: el.tagName,
				text: (el.textContent || "")
					.replace(/\s+/g, " ")
					.trim()
					.slice(0, 100),
			});
		}
		const duplicates = [...map.entries()]
			.filter(([, els]) => els.length > 1)
			.map(([id, els]) => ({
				count: els.length,
				els: els.slice(0, 4),
				id,
			}));
		const partIDs = [
			...document.querySelectorAll(".monaco-workbench .part"),
		]
			.map((e) => e.id)
			.filter(Boolean);
		const partCounts = {};
		for (const id of partIDs)
			partCounts[id] = (partCounts[id] || 0) + 1;
		const observerRecords = Array.isArray(
			globalThis.__landSmokeDuplicateIDRecords,
		)
			? [...globalThis.__landSmokeDuplicateIDRecords]
			: [];
		return {
			distinctIDs: map.size,
			duplicateCount: duplicates.length,
			duplicatePartIDs: Object.entries(partCounts)
				.filter(([, c]) => c > 1)
				.map(([id]) => id),
			duplicates: duplicates.slice(0, 20),
			observerInstalled: !!globalThis.__landSmokeIDObserverInstalled,
			observerRecordCount: observerRecords.length,
			observerRecords: observerRecords.slice(0, 20),
			partCounts,
			rootFound: !!root,
			totalIDNodes: nodes.length,
		};
	});
	const problems = [];
	if (!snap.rootFound) problems.push("workbenchRootMissing");
	if (!snap.observerInstalled)
		problems.push("duplicateIDObserverNotInstalled");
	for (const d of snap.duplicates || [])
		problems.push(`duplicateDomId:${d.id}=${d.count}`);
	for (const id of snap.duplicatePartIDs || [])
		problems.push(`duplicateWorkbenchPartId:${id}`);
	for (const r of snap.observerRecords || [])
		problems.push(
			`observedDuplicateId:${r.id}=${r.count}@${r.source}(${String(r.tag || "").toLowerCase()}:${(r.text || "").slice(0, 30)})`,
		);
	for (const id of [
		"workbench.parts.activitybar",
		"workbench.parts.editor",
		"workbench.parts.statusbar",
		"workbench.parts.titlebar",
	]) {
		if ((snap.partCounts?.[id] || 0) !== 1)
			problems.push(
				`workbenchPartCount:${id}=${snap.partCounts?.[id] || 0}(expected 1)`,
			);
	}
	for (const [id, count] of Object.entries(snap.partCounts || {})) {
		if (count > 1)
			problems.push(`workbenchPartDuplicate:${id}=${count}`);
	}
	return {
		dependsOn: [
			"DOM id uniqueness across workbench, status bar, SCM and extension views",
		],
		evidence: {
			distinctIDs: snap.distinctIDs,
			duplicateCount: snap.duplicateCount,
			duplicates: snap.duplicates,
			observerInstalled: snap.observerInstalled,
			observerRecordCount: snap.observerRecordCount,
			observerRecords: snap.observerRecords,
			partCounts: snap.partCounts,
			problems,
			totalIDNodes: snap.totalIDNodes,
		},
		owner: "workbench DOM / status bar / SCM / extension view contributions",
		pass: problems.length === 0,
	};
};
