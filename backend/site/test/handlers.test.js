"use strict";
var fs = require("fs");
var path = require("path");
var h = require("./harness.js");
var handlers = h.lib("handlers");
var fixed = h.lib("fixed");
var eq = h.assert.strictEqual;

var UUID = "3f2b8c1e-5a7d-4e1f-9b3a-0123456789ab";

function fakeBox(answers) {
  var calls = [];
  function answer(method, p, body) {
    calls.push({ method: method, path: p, body: body });
    var key = method + " " + p;
    if (answers && answers[key]) { return answers[key]; }
    if (answers && answers["*"]) { return answers["*"]; }
    return { ok: true, status: 200, data: {}, code: "" };
  }
  return {
    calls: calls,
    get: function (p) { return answer("GET", p); },
    put: function (p, b) { return answer("PUT", p, b); },
    post: function (p, b) { return answer("POST", p, b); }
  };
}

function fakeStore() {
  var prefs = { display_name: "", default_device: "", notify_new_class: true };
  var devs = [];
  var n = 0;
  return {
    getPreferences: function () { return JSON.parse(JSON.stringify(prefs)); },
    setPreferences: function (p) { prefs = JSON.parse(JSON.stringify(p)); return prefs; },
    listDevices: function () { return devs.slice(); },
    countDevices: function () { return devs.length; },
    createDevice: function (d) { var r = { id: "dev" + (++n), name: d.name, kind: d.kind, added_at: "2026-11-18T00:00:00.000Z" }; devs.push(r); return r; },
    deleteDevice: function (id) { var i = devs.map(function (x) { return x.id; }).indexOf(id); if (i < 0) { return false; } devs.splice(i, 1); return true; }
  };
}

function ctx(o) {
  o = o || {};
  return {
    param: function (k) { return (o.params || {})[k]; },
    query: function (k) { return (o.query || {})[k]; },
    contentType: o.ct,
    rawBody: o.body === undefined ? "" : o.body,
    bodyTooLarge: !!o.tooLarge
  };
}
function J(body) { return { ct: "application/json", body: JSON.stringify(body) }; }
function F(body) { return { ct: "application/x-www-form-urlencoded", body: body }; }
function run(id, c, box, store) {
  box = box || fakeBox();
  store = store || fakeStore();
  var r = handlers.handle(id, c, { box: box, store: store, readAsset: function (f) { return f === "site.css" ? "css" : null; } });
  return { r: r, box: box, store: store };
}
function mk(extra, o) { o = o || {}; for (var k in extra) { o[k] = extra[k]; } return ctx(o); }

h.test("every registered route id has a handler, and main.pb.js registers each exactly once", function () {
  var src = fs.readFileSync(path.join(__dirname, "..", "pb_hooks", "main.pb.js"), "utf8");
  var ids = [];
  src.replace(/\.handle\("([a-z.]+)", e\)/g, function (_, id) { ids.push(id); });
  h.assert.strictEqual(ids.length, handlers.routes.length);
  handlers.routes.forEach(function (id) { eq(ids.filter(function (x) { return x === id; }).length, 1, id); });
  // the contract's routes: 17 page/api + 14 ui... count of method+path pairs
  eq((src.match(/routerAdd\(/g) || []).length, 31);
  eq((src.match(/routerUse\(/g) || []).length, 1);
});

h.test("status: up and down shapes", function () {
  var up = run("api.status", ctx(), fakeBox({
    "GET /v1/audit/verify": { ok: true, status: 200, data: { ok: true, length: 9 } },
    "GET /v1/switchboard": { ok: true, status: 200, data: { "a.com": {}, "b.com": {} } },
    "GET /v1/notices": { ok: true, status: 200, data: [{}] }
  }));
  eq(up.r.status, 200);
  h.assert.deepStrictEqual(up.r.body, { box_reachable: true, audit: { ok: true, length: 9 }, classes: 2, pending_notices: 1 });
  var down = run("api.status", ctx(), fakeBox({ "*": { ok: false, status: 502, data: null, code: "box_unavailable" } }));
  eq(down.r.status, 200);
  h.assert.deepStrictEqual(down.r.body, { box_reachable: false, audit: null, classes: 0, pending_notices: 0 });
  var broken = run("api.status", ctx(), fakeBox({
    "GET /v1/audit/verify": { ok: true, status: 200, data: { ok: false, length: 0, error: "chain broken" } },
    "GET /v1/switchboard": { ok: true, status: 200, data: {} },
    "GET /v1/notices": { ok: true, status: 200, data: [] }
  }));
  eq(broken.r.body.box_reachable, true);
  h.assert.deepStrictEqual(broken.r.body.audit, { ok: false, length: 0 });
  eq(JSON.stringify(broken.r.body).indexOf("chain broken"), -1);
});

h.test("switchboard get / box down -> 502 box_unavailable", function () {
  var ok = run("api.switchboard.get", ctx(), fakeBox({ "GET /v1/switchboard": { ok: true, status: 200, data: { "a.com": { egress: true } } } }));
  h.assert.deepStrictEqual(ok.r.body, { "a.com": { egress: true } });
  var down = run("api.switchboard.get", ctx(), fakeBox({ "*": { ok: false, status: 502, data: null, code: "box_unavailable" } }));
  eq(down.r.status, 502);
  eq(down.r.body.error, "box_unavailable");
});

h.test("switchboard put: validates first, box never called on bad input", function () {
  var bad = [
    [{ params: { class: "A" } }, "invalid_class", 422],
    [{ params: { class: "a..b" } }, "invalid_class", 422],
    [{ params: { class: "../x" } }, "invalid_class", 422],
    [mk({ params: { class: "a.com" } }, J({ refine_and_sell: true })), "not_available_on_hosted", 422],
    [mk({ params: { class: "a.com" } }, J({ egress: true, refine_and_sell: false })), "not_available_on_hosted", 422],
    [mk({ params: { class: "a.com" } }, J({})), "invalid_switch_patch", 422],
    [mk({ params: { class: "a.com" } }, J({ egress: "yes" })), "invalid_switch_patch", 422],
    [mk({ params: { class: "a.com" } }, { ct: "text/plain", body: "{\"egress\":true}" }), "invalid_switch_patch", 422],
    [mk({ params: { class: "a.com" } }, { ct: "application/json", body: "{not json" }), "invalid_switch_patch", 422],
    [mk({ params: { class: "a.com" } }, { ct: "application/json", body: "[]", tooLarge: false }), "invalid_switch_patch", 422],
    [mk({ params: { class: "a.com" } }, { ct: "application/json", body: "", tooLarge: true }), "body_too_large", 413]
  ];
  bad.forEach(function (c, i) {
    var o = run("api.switchboard.put", c[0].param ? c[0] : ctx(c[0]));
    eq(o.r.status, c[2], "case " + i);
    eq(o.r.body.error, c[1], "case " + i);
    eq(o.box.calls.length, 0, "box called in case " + i);
  });
  var good = run("api.switchboard.put", mk({ params: { class: "a.com:443" } }, J({ egress: true })), fakeBox({ "PUT /v1/switchboard/a.com%3A443": { ok: true, status: 200, data: { class: "a.com:443", changed: true } } }));
  eq(good.r.status, 200);
  eq(good.r.body.changed, true);
  h.assert.deepStrictEqual(good.box.calls[0].body, { egress: true });
  var passed = run("api.switchboard.put", mk({ params: { class: "a.com" } }, J({ capture: true })), fakeBox({ "*": { ok: false, status: 422, data: null, code: "not_available_on_hosted" } }));
  eq(passed.r.status, 422);
  eq(passed.r.body.error, "not_available_on_hosted");
});

h.test("notices: get, act (validated), box 404 passthrough", function () {
  eq(run("api.notices.get", ctx(), fakeBox({ "GET /v1/notices": { ok: true, status: 200, data: [] } })).r.body.length, 0);
  [{ id: "x", action: "enable_egress" }, { id: UUID, action: "enable_refine_and_sell" }, { id: UUID + "/..", action: "enable_egress" }, { id: UUID, action: "" }].forEach(function (p) {
    var o = run("api.notices.act", ctx({ params: p }));
    eq(o.r.status, 422);
    eq(o.box.calls.length, 0);
  });
  var good = run("api.notices.act", ctx({ params: { id: UUID.toUpperCase(), action: "enable_capture" } }));
  eq(good.r.status, 200);
  eq(good.box.calls[0].path, "/v1/notices/" + UUID + "/enable_capture");
  eq(good.box.calls[0].method, "POST");
  var nf = run("api.notices.act", ctx({ params: { id: UUID, action: "enable_egress" } }), fakeBox({ "*": { ok: false, status: 404, data: null, code: "not_found" } }));
  eq(nf.r.status, 404);
  eq(nf.r.body.error, "not_found");
});

h.test("activity: limit rules, undo seq", function () {
  var d = run("api.activity.get", ctx());
  eq(d.box.calls[0].path, "/v1/activity?limit=20");
  eq(run("api.activity.get", ctx({ query: { limit: "100" } })).box.calls[0].path, "/v1/activity?limit=100");
  ["0", "101", "x", "-5", "1;drop"].forEach(function (l) {
    var o = run("api.activity.get", ctx({ query: { limit: l } }));
    eq(o.r.status, 422);
    eq(o.r.body.error, "invalid_limit");
    eq(o.box.calls.length, 0);
  });
  ["", "abc", "-1", "1.5", "99999999999999999", "../1"].forEach(function (s) {
    var o = run("api.activity.undo", ctx({ params: { seq: s } }));
    eq(o.r.status, 422);
    eq(o.box.calls.length, 0);
  });
  var u = run("api.activity.undo", ctx({ params: { seq: "12" } }));
  eq(u.box.calls[0].path, "/v1/activity/12/undo");
  eq(u.box.calls[0].method, "POST");
  var c = run("api.activity.undo", ctx({ params: { seq: "12" } }), fakeBox({ "*": { ok: false, status: 409, data: null, code: "conflict" } }));
  eq(c.r.status, 409);
});

h.test("tracker and coverage", function () {
  var t = run("api.tracker", ctx(), fakeBox({ "GET /v1/education/tracker-view": { ok: true, status: 200, data: { "a.com": {} } } }));
  h.assert.deepStrictEqual(t.r.body, { "a.com": {} });
  var c = run("api.coverage", ctx());
  h.assert.deepStrictEqual(c.r.body, fixed.coverage());
  eq(c.r.body.recorded.length, 3);
  eq(c.r.body.not_recorded[2], "Nothing at all for a class whose capture switch is off.");
  eq(c.r.body.not_covered[1], "A phone's traffic over mobile data; the proxy setting applies to Wi-Fi only.");
  eq(c.box.calls.length, 0);
});

h.test("preferences: defaults, put merge, validation", function () {
  var store = fakeStore();
  h.assert.deepStrictEqual(run("api.prefs.get", ctx(), null, store).r.body, { display_name: "", default_device: "", notify_new_class: true });
  var p = run("api.prefs.put", mk({}, J({ display_name: "Sam", default_device: "mac", notify_new_class: false })), null, store);
  eq(p.r.status, 200);
  h.assert.deepStrictEqual(p.r.body, { display_name: "Sam", default_device: "mac", notify_new_class: false });
  var q = run("api.prefs.put", mk({}, J({ display_name: "Al" })), null, store);
  h.assert.deepStrictEqual(q.r.body, { display_name: "Al", default_device: "mac", notify_new_class: false });
  [J({ display_name: "x".repeat(65) }), J({ foo: 1 }), J([]), { ct: "text/plain", body: "{}" }, { ct: "application/json", body: "nope" }].forEach(function (b) {
    var o = run("api.prefs.put", mk({}, b), null, store);
    eq(o.r.status, 422);
    eq(o.r.body.error, "invalid_preferences");
  });
  eq(run("api.prefs.put", mk({}, { ct: "application/json", body: "", tooLarge: true }), null, store).r.status, 413);
  eq(store.getPreferences().display_name, "Al");
});

h.test("devices: create 201, list ordered, delete 204, 404, 409", function () {
  var store = fakeStore();
  var c = run("api.devices.create", mk({}, J({ name: "Den TV", kind: "tv" })), null, store);
  eq(c.r.status, 201);
  eq(c.r.body.name, "Den TV");
  eq(c.r.body.id, "dev1");
  eq(run("api.devices.list", ctx(), null, store).r.body.devices.length, 1);
  eq(run("api.devices.create", mk({}, J({ name: "", kind: "tv" })), null, store).r.body.error, "invalid_device");
  var d = run("api.devices.delete", ctx({ params: { id: "dev1" } }), null, store);
  eq(d.r.status, 204);
  eq(d.r.type, "none");
  eq(run("api.devices.delete", ctx({ params: { id: "dev1" } }), null, store).r.status, 404);
  eq(run("api.devices.delete", ctx({ params: { id: "../x" } }), null, store).r.body.error, "not_found");
  for (var i = 0; i < handlers.MAX_DEVICES; i++) { store.createDevice({ name: "n" + i, kind: "other" }); }
  var full = run("api.devices.create", mk({}, J({ name: "one more", kind: "other" })), null, store);
  eq(full.r.status, 409);
  eq(full.r.body.error, "too_many_devices");
  eq(store.countDevices(), handlers.MAX_DEVICES);
});

h.test("export", function () {
  var store = fakeStore();
  store.createDevice({ name: "a", kind: "tv" });
  var r = run("api.export", ctx(), null, store);
  eq(r.r.status, 200);
  eq(r.r.body.devices.length, 1);
  eq(r.r.body.preferences.notify_new_class, true);
  eq(r.box.calls.length, 0);
});

h.test("page and assets", function () {
  var p = run("page.index", ctx());
  eq(p.r.type, "html");
  h.assert.ok(p.r.body.indexOf("__MD_CSRF__") !== -1);
  var a = run("page.asset", ctx({ params: { file: "site.css" } }));
  eq(a.r.type, "blob");
  eq(a.r.contentType, "text/css; charset=utf-8");
  eq(run("page.asset", ctx({ params: { file: "..%2fx" } })).r.status, 404);
  eq(run("page.asset", ctx({ params: { file: "site.js" } })).r.status, 404); // fake reader has only site.css
  eq(run("page.asset", ctx({ params: { file: "../../etc/passwd" } })).r.status, 404);
  eq(run("page.notfound", ctx()).r.status, 404);
  eq(handlers.handle("nope", ctx(), {}).status, 404);
});

h.test("ui fragments: GET fragments, root ids, 200 with plain sentence when the box is down", function () {
  var DOWN = { ok: false, status: 502, data: null, code: "box_unavailable" };
  [["ui.status", "md-status"], ["ui.notices.get", "md-notices"], ["ui.switchboard.get", "md-switchboard"], ["ui.activity.get", "md-activity"], ["ui.tracker", "md-tracker"]].forEach(function (c) {
    var o = run(c[0], ctx(), fakeBox({ "*": DOWN }));
    eq(o.r.status, 200, c[0]);
    eq(o.r.type, "html");
    h.assert.ok(o.r.body.indexOf("id=\"" + c[1] + "\"") !== -1, c[0]);
    h.assert.ok(/not answering/.test(o.r.body), c[0]);
    h.assert.ok(o.r.body.indexOf("http") === -1, c[0]);
  });
  eq(run("ui.devices.get", ctx()).r.body.indexOf("id=\"md-devices\"") > -1, true);
  eq(run("ui.preferences.get", ctx()).r.body.indexOf("id=\"md-preferences\"") > -1, true);
});

function answersFor404() {
  var a = { "GET /v1/notices": { ok: true, status: 200, data: [] } };
  a["POST /v1/notices/" + UUID + "/enable_egress"] = { ok: false, status: 404, data: null, code: "not_found" };
  return a;
}

h.test("ui writes: notices, switchboard, activity", function () {
  var notice = { id: UUID, class: "a.com", category: "unknown", raised_at: "t" };
  var o = run("ui.notices.act", ctx({ params: { id: UUID, action: "enable_egress" } }), fakeBox({ "GET /v1/notices": { ok: true, status: 200, data: [] } }));
  eq(o.box.calls[0].method, "POST");
  eq(o.box.calls[1].path, "/v1/notices");
  h.assert.ok(o.r.body.indexOf("Done.") !== -1 && o.r.body.indexOf("id=\"md-notices\"") !== -1);
  var bad = run("ui.notices.act", ctx({ params: { id: "x", action: "enable_egress" } }), fakeBox({ "GET /v1/notices": { ok: true, status: 200, data: [notice] } }));
  eq(bad.box.calls.filter(function (c) { return c.method !== "GET"; }).length, 0);
  h.assert.ok(bad.r.body.indexOf("not understood") !== -1);
  var failed = run("ui.notices.act", ctx({ params: { id: UUID, action: "enable_egress" } }), fakeBox(answersFor404()));
  h.assert.ok(failed.r.body.indexOf("no such item") !== -1);

  var sw = run("ui.switchboard.put", mk({ params: { class: "a.com" } }, F("switch=capture&value=on")), fakeBox({ "GET /v1/switchboard": { ok: true, status: 200, data: { "a.com": { category: "x", egress: false, capture: true } } } }));
  h.assert.deepStrictEqual(sw.box.calls[0].body, { capture: true });
  h.assert.ok(sw.r.body.indexOf("Saved.") !== -1);
  ["switch=refine_and_sell&value=on", "switch=egress", "", "switch=egress&value=maybe"].forEach(function (b) {
    var x = run("ui.switchboard.put", mk({ params: { class: "a.com" } }, F(b)));
    eq(x.box.calls.filter(function (c) { return c.method === "PUT"; }).length, 0, b);
    h.assert.ok(x.r.body.indexOf("not understood") !== -1, b);
  });
  var wrongCt = run("ui.switchboard.put", mk({ params: { class: "a.com" } }, { ct: "application/json", body: "{\"egress\":true}" }));
  eq(wrongCt.box.calls.filter(function (c) { return c.method === "PUT"; }).length, 0);

  var undo = run("ui.activity.undo", ctx({ params: { seq: "5" } }), fakeBox({ "GET /v1/activity?limit=20": { ok: true, status: 200, data: [] } }));
  eq(undo.box.calls[0].path, "/v1/activity/5/undo");
  h.assert.ok(undo.r.body.indexOf("Undone.") !== -1);
  var badUndo = run("ui.activity.undo", ctx({ params: { seq: "x" } }));
  eq(badUndo.box.calls.filter(function (c) { return c.method === "POST"; }).length, 0);
});

h.test("ui writes: devices and preferences", function () {
  var store = fakeStore();
  var a = run("ui.devices.create", mk({}, F("name=Mum%27s+phone&kind=phone")), null, store);
  h.assert.ok(a.r.body.indexOf("Mum&#39;s phone") !== -1 && a.r.body.indexOf("Added.") !== -1);
  var bad = run("ui.devices.create", mk({}, F("name=&kind=phone")), null, store);
  h.assert.ok(bad.r.body.indexOf("needs a name") !== -1);
  eq(store.countDevices(), 1);
  var del = run("ui.devices.delete", ctx({ params: { id: "dev1" } }), null, store);
  h.assert.ok(del.r.body.indexOf("Removed.") !== -1);
  eq(store.countDevices(), 0);
  h.assert.ok(run("ui.devices.delete", ctx({ params: { id: "dev9" } }), null, store).r.body.indexOf("no such device") !== -1);
  var p = run("ui.preferences.put", mk({}, F("display_name=Sam&default_device=android&notify_new_class=off")), null, store);
  h.assert.ok(p.r.body.indexOf("Saved.") !== -1);
  h.assert.deepStrictEqual(store.getPreferences(), { display_name: "Sam", default_device: "android", notify_new_class: false });
  var pb = run("ui.preferences.put", mk({}, F("display_name=" + "x".repeat(65) + "&default_device=android&notify_new_class=off")), null, store);
  h.assert.ok(pb.r.body.indexOf("not valid") !== -1);
  eq(store.getPreferences().display_name, "Sam");
});
