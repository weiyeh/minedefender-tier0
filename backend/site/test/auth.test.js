"use strict";
var h = require("./harness.js");
var auth = h.lib("auth");

h.test("auth: equal tokens match", function () {
  h.assert.strictEqual(auth.tokenOk("abc-DEF_123", "abc-DEF_123"), true);
});
h.test("auth: wrong, prefix, longer, empty, wrong type", function () {
  h.assert.strictEqual(auth.tokenOk("abc-DEF_124", "abc-DEF_123"), false);
  h.assert.strictEqual(auth.tokenOk("abc", "abc-DEF_123"), false);
  h.assert.strictEqual(auth.tokenOk("abc-DEF_123x", "abc-DEF_123"), false);
  h.assert.strictEqual(auth.tokenOk("", "abc"), false);
  h.assert.strictEqual(auth.tokenOk(undefined, "abc"), false);
  h.assert.strictEqual(auth.tokenOk(null, "abc"), false);
  h.assert.strictEqual(auth.tokenOk(["abc"], "abc"), false);
});
h.test("auth: fail closed when no token is configured", function () {
  h.assert.strictEqual(auth.tokenOk("", ""), false);
  h.assert.strictEqual(auth.tokenOk("x", ""), false);
  h.assert.strictEqual(auth.tokenOk("x", undefined), false);
});
h.test("auth: NUL padding does not match a shorter token", function () {
  h.assert.strictEqual(auth.constantTimeEqual("abc\u0000", "abc"), false);
  h.assert.strictEqual(auth.constantTimeEqual("abc", "abc\u0000"), false);
});
