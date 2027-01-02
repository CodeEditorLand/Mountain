/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Workbench/InstallDuplicateIDObserver.mjs: Installs the duplicate element-id mutation observer and returns its initial record count.
 *
 * @module Test/App/FunctionalSmoke/Page/Workbench/InstallDuplicateIDObserver
 */

export default () => {
	if (globalThis.__landSmokeIDObserverInstalled)
		return { already: true, installed: true };
	const records = [];
	globalThis.__landSmokeDuplicateIDRecords = records;
	const check = (el, source) => {
		if (!el || el.nodeType !== 1 || !el.id) return;
		const count = [...document.querySelectorAll("[id]")].filter(
			(e) => e.id === el.id,
		).length;
		if (count > 1) {
			records.push({
				at: Date.now(),
				cls: String(el.className || "").slice(0, 120),
				count,
				id: el.id,
				source,
				tag: el.tagName,
				text: (el.textContent || "")
					.replace(/\s+/g, " ")
					.trim()
					.slice(0, 100),
			});
			if (records.length > 200) records.shift();
		}
	};
	const scan = (node, source) => {
		if (!node || node.nodeType !== 1) return;
		if (node.id) check(node, source);
		for (const el of node.querySelectorAll("[id]")) check(el, source);
	};
	const observer = new MutationObserver((mutations) => {
		for (const m of mutations) {
			if (m.type === "attributes" && m.target && m.target.id)
				check(m.target, "attribute");
			for (const n of m.addedNodes || []) scan(n, "added");
		}
	});
	observer.observe(document.documentElement || document, {
		attributeFilter: ["id"],
		attributes: true,
		childList: true,
		subtree: true,
	});
	globalThis.__landSmokeIDObserverInstalled = true;
	globalThis.__landSmokeIDObserver = observer;
	scan(
		document.querySelector(".monaco-workbench") || document.body,
		"initial",
	);
	return { initialRecords: records.length, installed: true };
};
