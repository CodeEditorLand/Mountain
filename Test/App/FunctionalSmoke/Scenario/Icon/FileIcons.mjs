/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Icon/FileIcons.mjs: Scenario body for icons.file-icons: Explorer file icons render via the active file icon theme (font ::before glyph or image background/mask).
 *
 * @module Test/App/FunctionalSmoke/Scenario/Icon/FileIcons
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfExplorerRows from "../../Page/Explorer/ExplorerRows.mjs";
import pfFileIconThemeState from "../../Page/Workbench/FileIconThemeState.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	const metaPoll = await poll(
		async () => cdp.evalFn(pfFileIconThemeState),
		(m) => !!(m.theme && m.theme.hasFileIcons === true),
		6000,
		250,
	);
	const meta = metaPoll.value || (await cdp.evalFn(pfFileIconThemeState));
	// Another agent may switch the sidebar view while the suite runs, so re-issue the reveal command
	// and retry if the Explorer rows are not present yet (do not fail on a transient empty view).
	let explorerReply = null;
	let rowsPoll = { ok: false, value: [] };
	let explorerAttempts = 0;
	for (let attempt = 0; attempt < 3; attempt++) {
		explorerAttempts++;
		explorerReply = await repl.ui(
			"workbench.view.explorer",
			undefined,
			10000,
		);
		rowsPoll = await poll(
			async () => cdp.evalFn(pfExplorerRows),
			(rows) =>
				rows.length >= 5 &&
				rows.some((r) =>
					/(?:^|\s)file-icon(?:\s|$)/.test(r.labelClass || ""),
				),
			2500,
			250,
		);
		if (rowsPoll.ok) break;
		await sleep(300);
	}
	const rows = rowsPoll.value || [];
	const theme = meta.theme || null;
	const loadedFamilies = (meta.fonts || [])
		.filter((f) => f.status === "loaded")
		.map((f) => String(f.family || "").toLowerCase())
		.filter(Boolean);
	const themeFontHint = theme
		? String(
				[theme.id, theme.label, theme.settingsID].join(" "),
			).toLowerCase()
		: "";
	const hasGlyph = (c) => {
		const s = String(c ?? "").trim();
		return (
			!!s &&
			s !== "none" &&
			s !== "normal" &&
			s !== '""' &&
			s !== "''" &&
			s !== "open-quote" &&
			s !== "close-quote"
		);
	};
	const isFile = (r) =>
		/(?:^|\s)file-icon(?:\s|$)/.test(r.labelClass || "");
	const isFolder = (r) =>
		/(?:^|\s)folder-icon(?:\s|$)/.test(r.labelClass || "");
	const classify = (r) => {
		const font = String(r.beforeFont || "").toLowerCase();
		const labelVisible =
			r.labelWidth > 0 &&
			r.labelHeight > 0 &&
			r.labelDisplay !== "none" &&
			r.labelVisibility !== "hidden";
		const fontMatches =
			loadedFamilies.some((f) => font.includes(f)) ||
			(themeFontHint.includes("seti") && font.includes("seti"));
		// Font themes (Seti): glyph is painted by the label's ::before with the theme font; the inner
		// .monaco-file-icon is display:none. Image themes: inner element carries background/mask image.
		const fontGlyph =
			hasGlyph(r.beforeContent) &&
			r.beforeDisplay !== "none" &&
			r.beforeVisibility !== "hidden" &&
			fontMatches &&
			labelVisible;
		const imageGlyph =
			r.innerDisplay !== "none" &&
			r.iconWidth > 0 &&
			r.iconHeight > 0 &&
			((r.backgroundImage && r.backgroundImage !== "none") ||
				(r.maskImage && r.maskImage !== "none"));
		return {
			byFont: fontGlyph,
			byImage: imageGlyph,
			rendered: fontGlyph || imageGlyph,
		};
	};
	const fileRows = rows.filter(isFile);
	const folderRows = rows.filter(isFolder);
	const fileInfo = fileRows.map((r) => ({
		name: r.name,
		...classify(r),
		beforeContent: r.beforeContent,
		beforeFont: r.beforeFont,
		beforeDisplay: r.beforeDisplay,
		innerDisplay: r.innerDisplay,
		iconWidth: r.iconWidth,
		iconHeight: r.iconHeight,
		backgroundImage: r.backgroundImage,
		labelClass: String(r.labelClass || "").slice(0, 110),
	}));
	const renderedFiles = fileInfo.filter((r) => r.rendered);
	const renderedByFont = fileInfo.filter((r) => r.byFont).length;
	const renderedByImage = fileInfo.filter((r) => r.byImage).length;
	const folderInfo = folderRows.map((r) => ({
		name: r.name,
		...classify(r),
		beforeContent: r.beforeContent,
		beforeFont: r.beforeFont,
		innerDisplay: r.innerDisplay,
		backgroundImage: r.backgroundImage,
	}));
	const renderedFolders = folderInfo.filter((r) => r.rendered);
	const hasFolderIcons = theme ? theme.hasFolderIcons === true : false;
	// Folder glyphs are only expected when the active theme declares folder icons. Seti has none: the
	// folder twistie is the expected affordance, so absent folder ::before glyphs are not a failure.
	const folderOk = hasFolderIcons
		? folderRows.length === 0 || renderedFolders.length > 0
		: true;
	const pass =
		metaPoll.ok &&
		rowsPoll.ok &&
		!!theme &&
		theme.hasFileIcons === true &&
		fileRows.length >= 3 &&
		renderedFiles.length === fileRows.length &&
		folderOk;
	return {
		dependsOn: [
			"active file icon theme loaded (Theme.getFileIconTheme) and its contributed stylesheet/font applied to Explorer labels",
		],
		evidence: {
			contributedThemeStyle: meta.contributedThemeStyle,
			explorerAttempts,
			explorerReply,
			failingFiles: fileInfo.filter((r) => !r.rendered).slice(0, 5),
			fileIconsEnabledClass: meta.fileIconsEnabledClass,
			fileRows: fileRows.length,
			folderExpectation: hasFolderIcons
				? "folder glyph required because theme.hasFolderIcons is true"
				: "theme has no folder icons (Seti): twistie expected, no folder glyph required",
			folderRows: folderRows.length,
			fonts: meta.fonts,
			hasFolderIcons,
			renderedByFont,
			renderedByImage,
			renderedFiles: renderedFiles.length,
			renderedFolders: renderedFolders.length,
			rowCount: rows.length,
			sampleFiles: fileInfo.slice(0, 6),
			sampleFolders: folderInfo.slice(0, 3),
			theme,
		},
		owner: "icons / file icon theme",
		pass,
	};
};
