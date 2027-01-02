/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Notification/Toast.mjs: Scenario body for notifications.toast: Workbench notification toast is shown and can be dismissed with its close button.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Notification/Toast
 */

import cdp from "../../Connection/CdpState.mjs";
import clickAt from "../../Helper/Input/ClickAt.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfNotificationCleanup from "../../Page/Notification/NotificationCleanup.mjs";
import pfNotificationInstall from "../../Page/Notification/NotificationInstall.mjs";
import pfToastState from "../../Page/Notification/ToastState.mjs";
import STAMP from "../../Value/Stamp.mjs";

export default async () => {
	const marker = `LAND-SMOKE-TOAST-${STAMP}`;
	const shown = await cdp.evalFn(pfNotificationInstall, marker);
	const vis = await poll(
		async () => cdp.evalFn(pfToastState, marker),
		(t) => t.length > 0 && t[0].rect.w > 0,
		4000,
		200,
	);
	const toastCountAtShow = Array.isArray(vis.value)
		? vis.value.length
		: 0;
	const firstToast = Array.isArray(vis.value) ? vis.value[0] : null;
	const accessible =
		!!firstToast &&
		typeof firstToast.role === "string" &&
		firstToast.role.length > 0 &&
		typeof firstToast.text === "string" &&
		firstToast.text.includes(marker);
	let dismissed = false,
		clickInfo = null,
		buttonInfo = null;
	if (vis.ok) {
		const toast = vis.value[0];
		await cdp.send("Input.dispatchMouseEvent", {
			type: "mouseMoved",
			x: toast.rect.x,
			y: toast.rect.y,
		});
		await sleep(500);
		const t2 = (await cdp.evalFn(pfToastState, marker))[0];
		buttonInfo = t2 && t2.close;
		clickInfo = t2 && t2.close && t2.close.w > 0;
		if (clickInfo) {
			await cdp.send("Input.dispatchMouseEvent", {
				type: "mouseMoved",
				x: t2.close.x,
				y: t2.close.y,
			});
			await sleep(150);
			await clickAt(t2.close.x, t2.close.y);
		}
		dismissed = (
			await poll(
				async () => cdp.evalFn(pfToastState, marker),
				(t) => t.length === 0,
				4000,
				200,
			)
		).ok;
	}
	await cdp.evalFn(pfNotificationCleanup);
	return {
		evidence: {
			accessible,
			clicked: clickInfo,
			closeButtonAfterHover: buttonInfo,
			dismissed,
			marker,
			shown,
			toast: firstToast,
			toastCountAtShow,
			toastRect: vis.value?.[0]?.rect || null,
		},
		pass:
			shown.called &&
			vis.ok &&
			toastCountAtShow === 1 &&
			accessible &&
			dismissed,
	};
};
