/**
 * # Mountain/Test/App/FunctionalSmoke/Dialog/ListDialogs.mjs: Lists native dialogs matching a title through the PowerShell helper.
 *
 * @module Test/App/FunctionalSmoke/Dialog/ListDialogs
 */

import dialogHelper from "./Helper.mjs";

export default async (title) => {
	const r = dialogHelper("list", title);
	if (!r.available) return { available: false, dialogs: [] };
	const j = r.json;
	const dialogs = Array.isArray(j) ? j : j ? [j] : [];
	return { available: true, dialogs, raw: r.raw, stderr: r.stderr };
};
