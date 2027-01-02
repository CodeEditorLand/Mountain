/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Notification/ToastState.mjs: Reads visible notification toasts with geometry, role and close button state.
 *
 * @module Test/App/FunctionalSmoke/Page/Notification/ToastState
 */

export default (marker) => {
	return [...document.querySelectorAll(".notification-toast")]
		.filter((t) => !marker || t.textContent.includes(marker))
		.map((t) => {
			const b = t.getBoundingClientRect();
			const btn = t.querySelector(".codicon-notifications-clear");
			const bb = btn ? btn.getBoundingClientRect() : null;
			return {
				ariaLabel:
					t.getAttribute("aria-label") ||
					t
						.querySelector("[aria-label]")
						?.getAttribute("aria-label") ||
					null,
				close: bb
					? {
							h: Math.round(bb.height),
							w: Math.round(bb.width),
							x: Math.round(bb.left + bb.width / 2),
							y: Math.round(bb.top + bb.height / 2),
						}
					: null,
				rect: {
					h: Math.round(b.height),
					w: Math.round(b.width),
					x: Math.round(b.left + b.width / 2),
					y: Math.round(b.top + b.height / 2),
				},
				role:
					t.getAttribute("role") ||
					t.querySelector("[role]")?.getAttribute("role") ||
					null,
				text: (t.textContent || "")
					.replace(/\s+/g, " ")
					.trim()
					.slice(0, 200),
				visible: b.width > 0 && b.height > 0,
			};
		});
};
