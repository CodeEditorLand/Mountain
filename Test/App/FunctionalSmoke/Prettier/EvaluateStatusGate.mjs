/**
 * # Mountain/Test/App/FunctionalSmoke/Prettier/EvaluateStatusGate.mjs: Evaluates the status bar Prettier item contract and returns problems.
 *
 * @module Test/App/FunctionalSmoke/Prettier/EvaluateStatusGate
 */

import PRETTIER_STATUS_BAR_CODICONS from "./StatusBarCodicons.mjs";
import PRETTIER_STATUS_BAR_DOM_IDS from "./StatusBarDOMIDs.mjs";

export default (summary, expectPrettier) => {
	const items = Array.isArray(summary?.prettierItems)
		? summary.prettierItems
		: [];
	const first = items[0] ?? null;
	const problems = [];
	const expected = expectPrettier ? 1 : 0;
	if (items.length !== expected) {
		problems.push(
			`prettierStatusItems=${items.length}(expected ${expected})`,
		);
	}
	for (const duplicate of summary?.duplicateAriaLabels || []) {
		problems.push(`duplicateStatusbarAriaLabel:${duplicate.value}`);
	}
	for (const duplicate of summary?.duplicateTitles || []) {
		problems.push(`duplicateStatusbarTitle:${duplicate.value}`);
	}
	for (const duplicate of summary?.duplicateTexts || []) {
		problems.push(`duplicateStatusbarText:${duplicate.value}`);
	}
	if (expectPrettier && first) {
		const id = String(first.id ?? "");
		const text = String(first.text ?? "")
			.replace(/\s+/g, " ")
			.trim();
		const aria = String(first.ariaLabel ?? "")
			.replace(/\s+/g, " ")
			.trim();
		const hasCheckCodicon = (
			Array.isArray(first.codiconClasses)
				? first.codiconClasses.map(String)
				: []
		).some((entry) =>
			PRETTIER_STATUS_BAR_CODICONS.some((codicon) =>
				entry.split(/\s+/).includes(codicon),
			),
		);
		if (!PRETTIER_STATUS_BAR_DOM_IDS.includes(id)) {
			problems.push(
				`prettierStatusItemId=${JSON.stringify(id)}(expected prettier.status)`,
			);
		}
		if (first.visible !== true) problems.push("prettierItemNotVisible");
		if (text !== "Prettier") {
			problems.push(
				`prettierStatusItemText=${JSON.stringify(text)}(expected "Prettier")`,
			);
		}
		if (!hasCheckCodicon && first.codicon !== true) {
			problems.push("prettierStatusItemCodiconMissing(codicon-check)");
		}
		if (aria !== "check Prettier") {
			problems.push(
				`prettierStatusItemAria=${JSON.stringify(aria)}(expected "check Prettier")`,
			);
		}
	} else if (expectPrettier && !first) {
		problems.push("prettierStatusItemContractUnavailable");
	}
	return { pass: problems.length === 0, problems };
};
