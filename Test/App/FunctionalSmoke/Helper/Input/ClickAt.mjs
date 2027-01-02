/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/ClickAt.mjs: Dispatches CDP mouse move, press and release events at a point.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/ClickAt
 */

import cdp from "../../Connection/CdpState.mjs";

export default async (x, y) => {
	await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
	await cdp.send("Input.dispatchMouseEvent", {
		button: "left",
		clickCount: 1,
		type: "mousePressed",
		x,
		y,
	});
	await cdp.send("Input.dispatchMouseEvent", {
		button: "left",
		clickCount: 1,
		type: "mouseReleased",
		x,
		y,
	});
};
