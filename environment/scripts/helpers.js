/**
 * Helper utilities for the offline pnpm test suite.
 */

function formatOutput(stdout) {
    return stdout.trim().replace(/\r\n/g, '\n');
}

module.exports = {
    formatOutput
};