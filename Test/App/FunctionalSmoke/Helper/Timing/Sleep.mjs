/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Timing/Sleep.mjs: Awaits one real-time delay in milliseconds.
 *
 * @module Test/App/FunctionalSmoke/Helper/Timing/Sleep
 */

export default (ms) => new Promise((r) => setTimeout(r, ms));
