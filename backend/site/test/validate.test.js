"use strict";
var h = require("./harness.js");
var v = h.lib("validate");
var eq = h.assert.strictEqual;

h.test("class: accepted", function () {
  ["a", "bbc.co.uk", "echo.test", "a:b-c_d.e", "x".repeat(253), "0"].forEach(function (c) { eq(v.validClass(c), c, c); });
});
h.test("class: rejected", function () {
  ["", "A", "Ab.com", "a b", "a/b", "a\\b", "..", "a..b", "a.b..", "%2e%2e", "a%2fb", "a\nb", "a\u0000b", "é.com",
   "x".repeat(254), "a?b", "a#b", "a;b", "a,b", "a*"].forEach(function (c) { eq(v.validClass(c), null, JSON.stringify(c)); });
  [null, undefined, 5, {}, [], true].forEach(function (c) { eq(v.validClass(c), null); });
});
h.test("class: single dot is allowed by the pattern, '..' never", function () {
  eq(v.validClass("."), ".");
  eq(v.validClass(".."), null);
});

h.test("uuid", function () {
  var u = "3f2b8c1e-5a7d-4e1f-9b3a-0123456789ab";
  eq(v.validUuid(u), u);
  eq(v.validUuid(u.toUpperCase()), u);
  ["", "x", u + "0", u.slice(1), u.replace(/-/g, ""), "3f2b8c1e-5a7d-4e1f-9b3a-0123456789ag", "../" + u, u + "\n", " " + u, "%33" + u.slice(1)].forEach(function (c) { eq(v.validUuid(c), null, c); });
  eq(v.validUuid(null), null);
  eq(v.validUuid(12), null);
});

h.test("action", function () {
  eq(v.validAction("enable_egress"), "enable_egress");
  eq(v.validAction("enable_capture"), "enable_capture");
  ["", "enable_refine_and_sell", "ENABLE_EGRESS", "enable_egress ", "enable_egress\n", "disable_egress", "enable_egress/x", "..", "enable"].forEach(function (c) { eq(v.validAction(c), null, c); });
});

h.test("seq", function () {
  eq(v.validSeq("1"), "1");
  eq(v.validSeq("42"), "42");
  eq(v.validSeq("007"), "7");
  eq(v.validSeq("999999999999999"), "999999999999999");
  ["", "-1", "1.5", "1e3", "0x10", " 1", "1 ", "1\n", "9999999999999999", "../1", "%31", "a", "+1"].forEach(function (c) { eq(v.validSeq(c), null, c); });
  eq(v.validSeq(5), null);
});

h.test("device id", function () {
  eq(v.validDeviceId("abc123"), "abc123");
  eq(v.validDeviceId("a".repeat(32)), "a".repeat(32));
  ["", "a".repeat(33), "ABC", "a-b", "a_b", "a.b", "..", "a/b", "a b", "a\n", "é", "%61"].forEach(function (c) { eq(v.validDeviceId(c), null, c); });
});

h.test("asset file: whitelist and pattern", function () {
  ["htmx.min.js", "site.css", "site.js"].forEach(function (f) { eq(v.validAssetFile(f), f); });
  ["", ".", "..", "../site.js", "..%2fsite.js", "%2e%2e", "%2e%2e%2fsite.js", ".htaccess", "site.js\n", "SITE.JS", "other.js", "site.js.map", "a".repeat(65), "site.css/", "\u0000", "site..js", "htmx.min.js ", "index.html"].forEach(function (f) { eq(v.validAssetFile(f), null, JSON.stringify(f)); });
  eq(v.validAssetFile(undefined), null);
});

h.test("limit", function () {
  eq(v.checkLimit(undefined).value, 20);
  eq(v.checkLimit("").value, 20);
  eq(v.checkLimit(null).value, 20);
  eq(v.checkLimit("1").value, 1);
  eq(v.checkLimit("100").value, 100);
  eq(v.checkLimit("007").value, 7);
  ["0", "101", "-1", "1.5", "abc", "1e2", " 5", "5 ", "99999", "0x10", "1;2", "5\n"].forEach(function (c) {
    var r = v.checkLimit(c);
    eq(r.ok, false, c);
    eq(r.status, 422);
    eq(r.code, "invalid_limit");
  });
});

h.test("switch patch: valid", function () {
  h.assert.deepStrictEqual(v.checkSwitchPatch({ egress: true }).value, { egress: true });
  h.assert.deepStrictEqual(v.checkSwitchPatch({ capture: false }).value, { capture: false });
  h.assert.deepStrictEqual(v.checkSwitchPatch({ egress: true, capture: false }).value, { egress: true, capture: false });
});
h.test("switch patch: refine_and_sell and any other key -> 422 not_available_on_hosted", function () {
  [{ refine_and_sell: true }, { refine_and_sell: false }, { egress: true, refine_and_sell: true }, { egress: true, extra: 1 },
   { category: "x" }, JSON.parse("{\"__proto__\":1}"), { Egress: true }].forEach(function (b) {
    var r = v.checkSwitchPatch(b);
    eq(r.ok, false);
    eq(r.status, 422);
    eq(r.code, "not_available_on_hosted");
  });
});
h.test("switch patch: empty and wrong types -> 422 invalid_switch_patch", function () {
  [{}, [], null, "egress", 5, [true], { egress: "true" }, { egress: 1 }, { capture: null }, { egress: true, capture: "no" }].forEach(function (b) {
    var r = v.checkSwitchPatch(b);
    eq(r.ok, false);
    eq(r.status, 422);
    eq(r.code, "invalid_switch_patch");
  });
});

h.test("preferences: valid", function () {
  h.assert.deepStrictEqual(v.checkPreferences({ display_name: "Sam", default_device: "iphone", notify_new_class: false }).value,
    { display_name: "Sam", default_device: "iphone", notify_new_class: false });
  eq(v.checkPreferences({ display_name: "", default_device: "", notify_new_class: true }).ok, true);
  eq(v.checkPreferences({ display_name: "x".repeat(64) }).ok, true);
  eq(v.checkPreferences({}).ok, true);
  ["iphone", "android", "windows", "mac", ""].forEach(function (d) { eq(v.checkPreferences({ default_device: d }).ok, true, d); });
  eq(v.checkPreferences({ display_name: "\u{1F600}".repeat(64) }).ok, true, "64 code points of emoji");
  eq(v.checkPreferences({ display_name: "é\ttab".replace("\t", " ") }).ok, true);
});
h.test("preferences: invalid -> 422 invalid_preferences", function () {
  [null, [], "x", 5,
   { display_name: "x".repeat(65) }, { display_name: "\u{1F600}".repeat(65) }, { display_name: 5 }, { display_name: null },
   { display_name: "a\nb" }, { display_name: "a\u0000b" }, { display_name: "a\tb" }, { display_name: "a\u007fb" }, { display_name: "a\u0085b" }, { display_name: "a\u2028b" },
   { default_device: "linux" }, { default_device: "iPhone" }, { default_device: null }, { default_device: 1 },
   { notify_new_class: "yes" }, { notify_new_class: 1 }, { notify_new_class: null },
   { unknown: 1 }, { display_name: "x", extra: true }, { refine_and_sell: true }, JSON.parse("{\"__proto__\":{}}")].forEach(function (b) {
    var r = v.checkPreferences(b);
    eq(r.ok, false, JSON.stringify(b));
    eq(r.status, 422);
    eq(r.code, "invalid_preferences");
  });
});

h.test("device: valid", function () {
  h.assert.deepStrictEqual(v.checkDevice({ name: "Mum's phone", kind: "phone" }).value, { name: "Mum's phone", kind: "phone" });
  h.assert.deepStrictEqual(v.checkDevice({ name: "  Den TV  ", kind: "tv" }).value, { name: "Den TV", kind: "tv" });
  ["phone", "tablet", "computer", "tv", "other"].forEach(function (k) { eq(v.checkDevice({ name: "n", kind: k }).ok, true, k); });
  eq(v.checkDevice({ name: "x".repeat(64), kind: "other" }).ok, true);
});
h.test("device: invalid -> 422 invalid_device", function () {
  [null, [], "x", {}, { name: "x" }, { kind: "tv" }, { name: "", kind: "tv" }, { name: "   ", kind: "tv" }, { name: "x".repeat(65), kind: "tv" },
   { name: "a\nb", kind: "tv" }, { name: "a\u0000b", kind: "tv" }, { name: "a\u001bb", kind: "tv" }, { name: "a\u009fb", kind: "tv" },
   { name: 5, kind: "tv" }, { name: null, kind: "tv" }, { name: ["a"], kind: "tv" },
   { name: "n", kind: "watch" }, { name: "n", kind: "Phone" }, { name: "n", kind: 3 }, { name: "n", kind: "" },
   { name: "n", kind: "tv", extra: 1 }, { name: "n", kind: "tv", id: "x" }].forEach(function (b) {
    var r = v.checkDevice(b);
    eq(r.ok, false, JSON.stringify(b));
    eq(r.status, 422);
    eq(r.code, "invalid_device");
  });
});

h.test("parseForm", function () {
  var f = v.parseForm("switch=egress&value=on");
  eq(f["switch"], "egress");
  eq(f.value, "on");
  eq(v.parseForm("name=Mum%27s+phone&kind=phone").name, "Mum's phone");
  eq(Object.keys(v.parseForm("")).length, 0);
  eq(v.parseForm("a=1&&b=2").b, "2");
  eq(v.parseForm("a=b=c").a, "b=c");
  eq(v.parseForm("flag").flag, "");
  eq(v.parseForm("%ZZ=1"), null);
  eq(v.parseForm("a=%E0%A4%A"), null);
  eq(v.parseForm("a=1&a=2"), null);
  eq(v.parseForm(Array.apply(null, Array(21)).map(function (_, i) { return "k" + i + "=1"; }).join("&")), null);
  eq(v.parseForm(5), null);
  var proto = v.parseForm("__proto__=x&constructor=y");
  eq(Object.getPrototypeOf(proto), null);
  eq(Object.keys(proto).length, 2);
});

h.test("switch form", function () {
  h.assert.deepStrictEqual(v.checkSwitchForm(v.parseForm("switch=egress&value=on")).value, { egress: true });
  h.assert.deepStrictEqual(v.checkSwitchForm(v.parseForm("switch=capture&value=off")).value, { capture: false });
  ["", "switch=egress", "value=on", "switch=refine_and_sell&value=on", "switch=egress&value=true", "switch=egress&value=ON",
   "switch=egress&value=on&x=1", "switch=a&value=on&switch=b", "switch=%ZZ&value=on", "Switch=egress&value=on"].forEach(function (b) {
    var r = v.checkSwitchForm(v.parseForm(b));
    eq(r.ok, false, b);
    eq(r.status, 422);
  });
  eq(v.checkSwitchForm(null).ok, false);
});

h.test("preferences form", function () {
  var ok = v.checkPreferencesForm(v.parseForm("display_name=Sam&default_device=mac&notify_new_class=off"));
  h.assert.deepStrictEqual(ok.value, { display_name: "Sam", default_device: "mac", notify_new_class: false });
  eq(v.checkPreferencesForm(v.parseForm("display_name=&default_device=&notify_new_class=on")).ok, true);
  ["", "display_name=a", "display_name=a&default_device=mac&notify_new_class=maybe", "display_name=a&default_device=linux&notify_new_class=on",
   "display_name=a&default_device=mac&notify_new_class=on&x=1", "display_name=a%0Ab&default_device=mac&notify_new_class=on",
   "display_name=" + "x".repeat(65) + "&default_device=mac&notify_new_class=on"].forEach(function (b) {
    var r = v.checkPreferencesForm(v.parseForm(b));
    eq(r.ok, false, b);
    eq(r.code, "invalid_preferences");
  });
  eq(v.checkPreferencesForm(null).ok, false);
});

h.test("device form", function () {
  h.assert.deepStrictEqual(v.checkDeviceForm(v.parseForm("name=Den+TV&kind=tv")).value, { name: "Den TV", kind: "tv" });
  ["", "name=x", "name=x&kind=watch", "name=&kind=tv", "name=x&kind=tv&y=1", "name=a%00b&kind=tv"].forEach(function (b) {
    var r = v.checkDeviceForm(v.parseForm(b));
    eq(r.ok, false, b);
    eq(r.code, "invalid_device");
  });
  eq(v.checkDeviceForm(null).ok, false);
});
