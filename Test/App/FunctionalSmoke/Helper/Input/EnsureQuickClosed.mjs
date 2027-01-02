/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/EnsureQuickClosed.mjs: Presses Escape up to three times until the quick input closes.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/EnsureQuickClosed
 */

import cdp from "../../Connection/CdpState.mjs";
import sleep from "../Timing/Sleep.mjs";
import pressEscape from "./PressEscape.mjs";
import quickState from "./QuickState.mjs";

export default async () => {
	if (!cdp) return;
	for (let i = 0; i < 3; i++) {
		if (!(await quickState()).visible) break;
		await pressEscape();
		await sleep(250);
	}
};
