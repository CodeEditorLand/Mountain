/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/KeyChord.mjs: Dispatches CDP raw key down and key up events for a key chord.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/KeyChord
 */

import cdp from "../../Connection/CdpState.mjs";

export default async (key, code, vk, modifiers = 0) => {
	if (!cdp) throw new Error("CDP not connected");
	await cdp.send("Input.dispatchKeyEvent", {
		code,
		key,
		modifiers,
		nativeVirtualKeyCode: vk,
		type: "rawKeyDown",
		windowsVirtualKeyCode: vk,
	});
	await cdp.send("Input.dispatchKeyEvent", {
		code,
		key,
		modifiers,
		nativeVirtualKeyCode: vk,
		type: "keyUp",
		windowsVirtualKeyCode: vk,
	});
};
