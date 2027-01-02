/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/OpenPalette.mjs: Opens the command palette, optionally types a query and reports its state.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/OpenPalette
 */

import cdp from "../../Connection/CdpState.mjs";
import poll from "../Timing/Poll.mjs";
import sleep from "../Timing/Sleep.mjs";
import ensureMenusClosed from "./EnsureMenusClosed.mjs";
import ensureQuickClosed from "./EnsureQuickClosed.mjs";
import keyChord from "./KeyChord.mjs";
import quickState from "./QuickState.mjs";

export default async (query) => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	await keyChord("F1", "F1", 112, 0);
	await sleep(700);
	if (
		!(
			await poll(
				() => quickState(),
				(q) => q.visible,
				2500,
				150,
			)
		).ok
	)
		return { opened: false, state: await quickState() };
	if (query) {
		await cdp.send("Input.insertText", { text: query });
		await sleep(900);
	}
	return { opened: true, state: await quickState() };
};
