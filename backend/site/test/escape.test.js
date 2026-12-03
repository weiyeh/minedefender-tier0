"use strict";
var h = require("./harness.js");
var esc = h.lib("escape").esc;

h.test("esc: the five characters", function () {
  h.assert.strictEqual(esc("<"), "&lt;");
  h.assert.strictEqual(esc(">"), "&gt;");
  h.assert.strictEqual(esc("&"), "&amp;");
  h.assert.strictEqual(esc("\""), "&quot;");
  h.assert.strictEqual(esc("'"), "&#39;");
});
h.test("esc: & is escaped once, first", function () {
  h.assert.strictEqual(esc("&lt;"), "&amp;lt;");
  h.assert.strictEqual(esc("<script>alert('x')</script>"), "&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt;");
});
h.test("esc: attribute break-out and backtick", function () {
  h.assert.strictEqual(esc("\" onmouseover=\"x"), "&quot; onmouseover=&quot;x");
  h.assert.strictEqual(esc("`"), "&#96;");
});
h.test("esc: null, undefined, numbers, plain text", function () {
  h.assert.strictEqual(esc(null), "");
  h.assert.strictEqual(esc(undefined), "");
  h.assert.strictEqual(esc(42), "42");
  h.assert.strictEqual(esc("plain text 1.2"), "plain text 1.2");
});
