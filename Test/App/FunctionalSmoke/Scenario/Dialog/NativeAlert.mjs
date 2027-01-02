/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Dialog/NativeAlert.mjs: Scenario body for alert.native: Native alert via REPL `alert` appears and is dismissed with Win32 BM_CLICK.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Dialog/NativeAlert
 */

import parseReply from "../../Connection/ParseReply.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import dialogHelper from "../../Dialog/Helper.mjs";
import listDialogs from "../../Dialog/ListDialogs.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import S from "../../State/Session.mjs";
import isWin from "../../Value/IsWindows.mjs";
import opts from "../../Value/Options.mjs";
import STAMP from "../../Value/Stamp.mjs";

export default async () => {
	if (opts.noAlert) return { note: "skipped by --no-alert", skip: true };
	if (!isWin)
		return { note: "native dialog check is Windows-only", skip: true };
	const title = `Land Smoke ${STAMP}`;
	S.alertTitle = title;
	const reply = await repl.send(
		JSON.stringify({
			form: "alert",
			message: "Land functional smoke native alert",
			title,
			type: "info",
		}),
		8000,
	);
	const p = parseReply(reply);
	const rec = p.ok ? p.json : null;
	if (!rec || !rec.id) return { evidence: { reply }, pass: false };
	const found = await poll(
		async () => listDialogs(title),
		(v) => v.dialogs.length > 0,
		6000,
		350,
	);
	const dlg = found.ok ? found.value.dialogs[0] : null;
	const dialogCountAtShow = found.ok ? found.value.dialogs.length : 0;
	const click = dlg ? dialogHelper("click", title, 1) : null;
	const ledger = await poll(
		async () => repl.snap("alerts", 8000),
		(v) =>
			v.ok &&
			(v.json.alerts || []).some(
				(a) => a.id === rec.id && a.status !== "pending",
			),
		6000,
		300,
	);
	const gone = await poll(
		async () => listDialogs(title),
		(v) => v.dialogs.length === 0,
		5000,
		300,
	);
	const matchingAlerts = (
		ledger.ok ? ledger.value.json.alerts || [] : []
	).filter((a) => a.id === rec.id || a.title === title);
	const finalRec = matchingAlerts.find((a) => a.id === rec.id) ?? null;
	const ledgerCountForRequest = matchingAlerts.length;
	const pass =
		!!dlg &&
		dialogCountAtShow === 1 &&
		!!click &&
		click.json &&
		click.json.clicked === true &&
		gone.ok &&
		ledgerCountForRequest === 1 &&
		!!finalRec &&
		finalRec.status === "answered" &&
		finalRec.response === 0;
	if (!gone.ok) {
		dialogHelper("close", title);
		await sleep(600);
		S.alertTitle = null;
	} else S.alertTitle = null;
	return {
		dependsOn: [
			"Mountain NativeHost ShowMessageBox + DebugREPL alert ledger",
		],
		evidence: {
			alertID: rec.id,
			click,
			dialog: dlg,
			dialogCountAtShow,
			dialogGone: gone.ok,
			ledgerCountForRequest,
			ledgerRecord: finalRec,
			title,
		},
		owner: "Mountain native dialogs / REPL alert",
		pass,
	};
};
