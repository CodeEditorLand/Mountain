/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Process/IsPIDAlive.mjs: Reports whether a process id is alive using a signal-0 probe.
 *
 * @module Test/App/FunctionalSmoke/Helper/Process/IsPIDAlive
 */

export default (pid) => {
	if (!pid) return false;
	try {
		process.kill(pid, 0);
		return true;
	} catch (e) {
		return e.code === "EPERM";
	}
};
