"use strict";
// Constant-time comparison of the site token. Pure ES5.

// True when `given` equals `expected`. Never uses === on the secrets. The loop always runs
// over the longer of the two strings and folds the length difference into the result, so
// the time depends on the longer length only, not on where the first difference is.
// An empty expected token never matches (fail closed when MD_SITE_TOKEN is unset).
function constantTimeEqual(given, expected) {
  if (typeof given !== "string" || typeof expected !== "string") {
    return false;
  }
  var n = Math.max(given.length, expected.length);
  var diff = given.length ^ expected.length;
  for (var i = 0; i < n; i++) {
    var a = i < given.length ? given.charCodeAt(i) : 0;
    var b = i < expected.length ? expected.charCodeAt(i) : 0;
    diff |= a ^ b;
  }
  return diff === 0;
}

function tokenOk(given, expected) {
  if (typeof expected !== "string" || expected.length === 0) {
    return false;
  }
  return constantTimeEqual(given, expected);
}

module.exports = { constantTimeEqual: constantTimeEqual, tokenOk: tokenOk };
