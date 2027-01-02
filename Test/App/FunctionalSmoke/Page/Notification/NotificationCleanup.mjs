/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Notification/NotificationCleanup.mjs: Closes the smoke notification installed on the page.
 *
 * @module Test/App/FunctionalSmoke/Page/Notification/NotificationCleanup
 */

export default () => {
	try {
		if (
			globalThis.__landSmokeNotif &&
			typeof globalThis.__landSmokeNotif.close === "function"
		)
			globalThis.__landSmokeNotif.close();
		globalThis.__landSmokeNotif = null;
		return { closed: true };
	} catch (e) {
		return { closed: false, error: String(e) };
	}
};
