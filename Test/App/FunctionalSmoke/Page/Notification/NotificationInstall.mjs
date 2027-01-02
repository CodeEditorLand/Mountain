/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Notification/NotificationInstall.mjs: Installs one smoke notification on the page notification service.
 *
 * @module Test/App/FunctionalSmoke/Page/Notification/NotificationInstall
 */

export default (marker) => {
	const n = globalThis.__CEL_SERVICES__.Notification;
	globalThis.__landSmokeNotif = n.notify({ message: marker, severity: 1 });
	return { called: true };
};
