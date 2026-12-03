"use strict";
var h = require("./harness.js");
var render = h.lib("render");
var fixed = h.lib("fixed");

var EVIL = "<img src=x onerror=alert(1)>\"'&`";
var EVIL_ESC = "&lt;img src=x onerror=alert(1)&gt;&quot;&#39;&amp;&#96;";

// No raw hostile string, no inline script, no inline handler, no style attribute, no absolute asset URL.
function assertSafe(htmlText, label) {
  h.assert.ok(htmlText.indexOf(EVIL) === -1, label + ": raw hostile value in output");
  h.assert.ok(!/<script(?![^>]*\ssrc=)/i.test(htmlText), label + ": inline script");
  var bare = htmlText.replace(/"[^"]*"/g, "\"\"").replace(/'[^']*'/g, "''"); // drop quoted attribute values (inert text)
  h.assert.ok(!/<[a-z][^>]*\son[a-z]+\s*=/i.test(bare), label + ": inline event handler");
  h.assert.ok(!/<[a-z][^>]*\sstyle\s*=/i.test(bare), label + ": style attribute");
  h.assert.ok(!/javascript:/i.test(htmlText), label + ": javascript: URL");
  h.assert.ok(!/(src|href)="https?:\/\//i.test(htmlText), label + ": absolute external URL");
}

var UUID = "3f2b8c1e-5a7d-4e1f-9b3a-0123456789ab";

h.test("index page: contract bits", function () {
  var p = render.indexPage();
  h.assert.ok(p.indexOf("<meta name=\"md-csrf\" content=\"__MD_CSRF__\">") !== -1);
  h.assert.ok(p.indexOf("href=\"assets/site.css\"") !== -1);
  h.assert.ok(p.indexOf("src=\"assets/htmx.min.js\"") !== -1);
  h.assert.ok(p.indexOf("src=\"assets/site.js\"") !== -1);
  assertSafe(p, "index");
  // relative htmx paths only
  var gets = p.match(/hx-get="[^"]*"/g);
  h.assert.strictEqual(gets.length, 7);
  gets.forEach(function (g) { h.assert.ok(/^hx-get="ui\//.test(g), g); });
  // the sections in order
  var order = ["md-status", "md-notices", "md-switchboard", "md-activity", "md-tracker", "What this service cannot see", "md-devices", "md-preferences"].map(function (s) { return p.indexOf(s); });
  order.forEach(function (n, i) { h.assert.ok(n > 0, "section " + i); if (i) { h.assert.ok(n > order[i - 1], "order " + i); } });
  // fixed statements, verbatim
  fixed.NOT_COVERED.forEach(function (s) { h.assert.ok(p.indexOf(s.replace(/'/g, "&#39;")) !== -1 || p.indexOf(s) !== -1, s); });
  h.assert.ok(p.indexOf("Everything starts switched off. A new kind of connection is refused until you allow it.") !== -1);
  h.assert.ok(p.indexOf("The hosted plan never sells your data.") !== -1);
  ["/localdefender", "/my", "/learn", "/account/data", "/account"].forEach(function (l) { h.assert.ok(p.indexOf("href=\"" + l + "\"") !== -1, l); });
});

h.test("status: up, audit not ok, down", function () {
  var up = render.status({ box_reachable: true, audit: { ok: true, length: 12 }, classes: 3, pending_notices: 1 });
  h.assert.ok(up.indexOf("id=\"md-status\"") !== -1 && up.indexOf("Verified") !== -1 && up.indexOf("12 entries") !== -1);
  h.assert.ok(render.status({ box_reachable: true, audit: { ok: false, length: 0 }, classes: 0, pending_notices: 0 }).indexOf("Not verified") !== -1);
  var down = render.status({ box_reachable: false, audit: null, classes: 0, pending_notices: 0 });
  h.assert.ok(down.indexOf("not answering") !== -1);
  assertSafe(up + down, "status");
});

h.test("notices: both halves, buttons, escaping", function () {
  var out = render.notices([{ id: UUID, class: EVIL, category: EVIL, raised_at: EVIL, actions: ["enable_egress", "enable_capture"] }], null);
  h.assert.ok(out.indexOf("id=\"md-notices\"") !== -1);
  assertSafe(out, "notices");
  h.assert.ok(out.indexOf(EVIL_ESC) !== -1);
  h.assert.ok(out.indexOf("hx-post=\"ui/notices/" + UUID + "/enable_egress\"") !== -1);
  h.assert.ok(out.indexOf("hx-post=\"ui/notices/" + UUID + "/enable_capture\"") !== -1);
  h.assert.ok(out.indexOf(">Allow it out<") !== -1 && out.indexOf(">Record it<") !== -1);
  fixed.NOT_RECORDED.concat(fixed.RECORDED).forEach(function (s) { h.assert.ok(out.indexOf(s.replace(/'/g, "&#39;")) !== -1, s); });
  h.assert.ok(out.indexOf("What is recorded") !== -1 && out.indexOf("What is not recorded") !== -1);
});
h.test("notices: a malformed id gets no action buttons; empty list", function () {
  var out = render.notices([{ id: "../x\"onclick=\"y", class: "a.com", category: "unknown", raised_at: "t" }], null);
  h.assert.ok(out.indexOf("hx-post") === -1);
  assertSafe(out, "bad id");
  h.assert.ok(render.notices([], null).indexOf("Nothing is waiting") !== -1);
  h.assert.ok(render.notices(null, null).indexOf("Nothing is waiting") !== -1);
});

h.test("switchboard: forms, refine and sell off, escaping, bad class", function () {
  var out = render.switchboard({
    "ads.example.com": { category: "tracker", egress: false, capture: true, refine_and_sell: false },
    "bad/class": { category: EVIL, egress: true, capture: false },
    "<b>": { category: "x" }
  }, { kind: "ok", text: "Saved." });
  assertSafe(out, "switchboard");
  h.assert.ok(out.indexOf("id=\"md-switchboard\"") !== -1);
  h.assert.ok(out.indexOf("hx-put=\"ui/switchboard/ads.example.com\"") !== -1);
  h.assert.ok(out.indexOf("name=\"switch\" value=\"egress\"") !== -1 && out.indexOf("name=\"switch\" value=\"capture\"") !== -1);
  // capture is on for ads -> the form offers "off"
  h.assert.ok(/value="capture"><input type="hidden" name="value" value="off">/.test(out));
  h.assert.ok(/value="egress"><input type="hidden" name="value" value="on">/.test(out));
  h.assert.ok(out.indexOf("hx-put=\"ui/switchboard/bad") === -1, "no form for an invalid class");
  h.assert.ok(out.indexOf("&lt;b&gt;") !== -1);
  h.assert.ok(out.indexOf("The hosted plan never sells your data.") !== -1);
  h.assert.ok(out.indexOf("Off, always.") !== -1);
  h.assert.ok(out.indexOf("Saved.") !== -1);
  h.assert.ok(out.indexOf("What is not recorded") !== -1);
  h.assert.ok(render.switchboard({}, null).indexOf("No connections have been seen yet") !== -1);
});

h.test("activity: undo only for switch.changed, escaping", function () {
  var out = render.activity([
    { seq: 7, ts: "2026-11-18T00:00:00Z", event_type: "switch.changed", payload: { class: EVIL, egress: true, capture: false } },
    { seq: 8, ts: "t", event_type: "notice.raised", payload: { class: "x.com" } },
    { seq: 9, ts: "t", event_type: EVIL, payload: EVIL },
    { seq: 10, ts: "t", event_type: "undo", payload: { class: "x.com", egress: false, capture: false } }
  ], null);
  assertSafe(out, "activity");
  h.assert.ok(out.indexOf("hx-post=\"ui/activity/7/undo\"") !== -1);
  h.assert.strictEqual((out.match(/hx-post=/g) || []).length, 1);
  h.assert.ok(out.indexOf("id=\"md-activity\"") !== -1);
  h.assert.ok(render.activity([], null).indexOf("Nothing has happened") !== -1);
});

h.test("tracker: escaping and numbers", function () {
  var out = render.tracker({
    "x.com": { category: "tracker", destinations: [EVIL, "cdn.x.com:443"], connection_count: 12, bytes: { up: 2048, down: 5 * 1024 * 1024 },
               first_seen: "a", last_seen: EVIL, hours_of_day: [0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0] }
  });
  assertSafe(out, "tracker");
  h.assert.ok(out.indexOf("id=\"md-tracker\"") !== -1);
  h.assert.ok(out.indexOf("2.0 KB / 5.0 MB") !== -1);
  h.assert.ok(out.indexOf("21:00, 08:00") !== -1);
  h.assert.ok(render.tracker({}).indexOf("nothing to show") !== -1);
});

h.test("devices and preferences: escaping, ids", function () {
  var d = render.devices([{ id: "abc123", name: EVIL, kind: "tv", added_at: EVIL }, { id: "../x", name: "n", kind: "phone", added_at: "t" }], { kind: "err", text: EVIL });
  assertSafe(d, "devices");
  h.assert.ok(d.indexOf("id=\"md-devices\"") !== -1);
  h.assert.ok(d.indexOf("hx-delete=\"ui/devices/abc123\"") !== -1);
  h.assert.strictEqual((d.match(/hx-delete=/g) || []).length, 1);
  h.assert.ok(d.indexOf("hx-post=\"ui/devices\"") !== -1);
  h.assert.ok(d.indexOf("href=\"/my\"") !== -1);
  var p = render.preferences({ display_name: EVIL, default_device: "mac", notify_new_class: false }, null);
  assertSafe(p, "preferences");
  h.assert.ok(p.indexOf("id=\"md-preferences\"") !== -1 && p.indexOf("hx-put=\"ui/preferences\"") !== -1);
  h.assert.ok(p.indexOf("<option value=\"mac\" selected>") !== -1 && p.indexOf("<option value=\"off\" selected>") !== -1);
  h.assert.ok(/<label for="pref-name">/.test(p) && /<label for="device-name">/.test(d));
});

h.test("unavailable: plain sentence, no URL", function () {
  var out = render.unavailable("md-notices", "ui/notices", null);
  h.assert.ok(out.indexOf("id=\"md-notices\"") !== -1 && out.indexOf("not answering") !== -1);
  h.assert.ok(out.indexOf("http") === -1);
});
