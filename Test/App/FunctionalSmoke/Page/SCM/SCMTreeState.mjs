/**
 * # Mountain/Test/App/FunctionalSmoke/Page/SCM/SCMTreeState.mjs: Reads the SCM view rows, actions, labels and group state.
 *
 * @module Test/App/FunctionalSmoke/Page/SCM/SCMTreeState
 */

export default () => {
	const view = document.querySelector(".scm-view");
	const rows = [
		...document.querySelectorAll(".scm-view .monaco-list-row"),
	].map((row) => {
		const rect = row.getBoundingClientRect();
		const resource = row.querySelector(".resource");
		const labelEl =
			row.querySelector(".label-name") ||
			resource?.querySelector(".label-name");
		const name = (labelEl?.textContent || "").trim();
		const tooltip =
			row.getAttribute("data-tooltip") ||
			resource?.getAttribute("data-tooltip") ||
			labelEl?.getAttribute("data-tooltip") ||
			"";
		const aria =
			row.getAttribute("aria-label") ||
			resource?.getAttribute("aria-label") ||
			"";
		const actions = [
			...row.querySelectorAll(".actions .action-label, .action-label"),
		].map((a) => {
			const b = a.getBoundingClientRect();
			return {
				label: (
					a.getAttribute("title") ||
					a.getAttribute("aria-label") ||
					""
				).trim(),
				visible: b.width > 0 && b.height > 0,
				x: Math.round(b.left + b.width / 2),
				y: Math.round(b.top + b.height / 2),
			};
		});
		const labelRect = labelEl ? labelEl.getBoundingClientRect() : rect;
		const text = (row.textContent || "").replace(/\s+/g, " ").trim();
		return {
			actions,
			aria,
			className: String(row.className || "").slice(0, 140),
			groupLike:
				/group/i.test(String(row.className || "")) ||
				!!row.querySelector(".resource-group, .group, .scm-group") ||
				/^(Changes|Staged Changes|Untracked Changes|Merge Changes|Incoming Changes|Outgoing Changes|Timeline|Graph)\b/.test(
					text,
				),
			hasResource: !!row.querySelector(".resource"),
			labelX: Math.round(labelRect.left + labelRect.width / 2),
			labelY: Math.round(labelRect.top + labelRect.height / 2),
			name,
			rowID: row.id || null,
			text: text.slice(0, 160),
			tooltip,
			visible:
				row.offsetParent !== null && rect.width > 0 && rect.height > 0,
		};
	});
	const viewText = (view?.textContent || "").replace(/\s+/g, " ").trim();
	return {
		hasNoProvidersText: /No source control providers registered/i.test(
			viewText,
		),
		hasScanningText: /Scanning folder for Git repositories/i.test(viewText),
		resourceRows: rows.filter(
			(r) =>
				!r.groupLike &&
				(r.name || r.tooltip || r.aria) &&
				(r.hasResource ||
					/Modified|Untracked|Index (?:Added|Modified|Deleted|Renamed)|Added|Deleted|Renamed|Conflict/i.test(
						r.tooltip || r.aria || "",
					)),
		),
		rows,
		viewPresent: !!view,
		viewTextSample: viewText.slice(0, 300),
		viewVisible: !!view && view.offsetParent !== null,
	};
};
