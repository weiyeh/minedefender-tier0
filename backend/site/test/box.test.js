"use strict";
var h = require("./harness.js");
var boxlib = h.lib("box");

function make(env, send) {
  return boxlib.create({
    getenv: function (k) { return env[k] || ""; },
    send: send,
    decode: function (b) { return b; }
  });
}
var ENV = { MD_BOX_URL: "http://md-customer-1:8080/", MD_MGMT_TOKEN: "SECRET-TOKEN" };
function reply(status, obj) { return function () { return { statusCode: status, body: typeof obj === "string" ? obj : JSON.stringify(obj) }; }; }

h.test("box: bearer auth, url, timeout, no body on GET", function () {
  var seen;
  var b = make(ENV, function (p) { seen = p; return { statusCode: 200, body: "{\"ok\":true,\"length\":3}" }; });
  var r = b.get("/v1/audit/verify");
  h.assert.strictEqual(r.ok, true);
  h.assert.strictEqual(r.data.length, 3);
  h.assert.strictEqual(seen.url, "http://md-customer-1:8080/v1/audit/verify");
  h.assert.strictEqual(seen.method, "GET");
  h.assert.strictEqual(seen.headers.Authorization, "Bearer SECRET-TOKEN");
  h.assert.ok(seen.timeout > 0 && seen.timeout <= 8);
  h.assert.strictEqual(seen.body, undefined);
});
h.test("box: PUT sends JSON", function () {
  var seen;
  var b = make(ENV, function (p) { seen = p; return { statusCode: 200, body: "{}" }; });
  b.put("/v1/switchboard/a.com", { egress: true });
  h.assert.strictEqual(seen.method, "PUT");
  h.assert.strictEqual(seen.body, "{\"egress\":true}");
  h.assert.strictEqual(seen.headers["Content-Type"], "application/json");
});
h.test("box: timeout / network error -> 502 box_unavailable, text dropped", function () {
  var b = make(ENV, function () { throw new Error("Get \"http://md-customer-1:8080/v1\": dial tcp: connection refused SECRET-TOKEN"); });
  var r = b.get("/v1/notices");
  h.assert.deepStrictEqual(r, { ok: false, status: 502, data: null, code: "box_unavailable" });
  h.assert.ok(JSON.stringify(r).indexOf("SECRET") === -1 && JSON.stringify(r).indexOf("md-customer") === -1);
});
h.test("box: 5xx, 401, 403, odd status, non-JSON 2xx -> box_unavailable", function () {
  [500, 502, 503, 401, 403, 413, 301].forEach(function (s) {
    var r = make(ENV, reply(s, { error: "awaiting import", code: "awaiting_import" })).get("/v1/x");
    h.assert.strictEqual(r.status, 502, String(s));
    h.assert.strictEqual(r.code, "box_unavailable");
  });
  h.assert.strictEqual(make(ENV, reply(200, "<html>")).get("/v1/x").code, "box_unavailable");
  h.assert.strictEqual(make(ENV, reply(200, "")).get("/v1/x").code, "box_unavailable");
});
h.test("box: 4xx passed through with the box code or a derived code, never the box text", function () {
  var r = make(ENV, reply(422, { error: "refine_and_sell cannot be enabled at Tier 0 (R1) TEXT" })).put("/v1/switchboard/a", {});
  h.assert.deepStrictEqual([r.ok, r.status, r.code], [false, 422, "not_available_on_hosted"]);
  r = make(ENV, reply(404, { error: "no pending notice \"x\"" })).post("/v1/notices/x/enable_egress");
  h.assert.deepStrictEqual([r.status, r.code], [404, "not_found"]);
  r = make(ENV, reply(409, { error: "not undoable" })).post("/v1/activity/1/undo");
  h.assert.deepStrictEqual([r.status, r.code], [409, "conflict"]);
  r = make(ENV, reply(400, { error: "bad", code: "some_code" })).post("/v1/x");
  h.assert.deepStrictEqual([r.status, r.code], [400, "some_code"]);
  r = make(ENV, reply(400, { error: "bad", code: "Not A Code!" })).post("/v1/x");
  h.assert.strictEqual(r.code, "bad_request");
  h.assert.ok(JSON.stringify(r).indexOf("bad\"") === -1);
  h.assert.ok(boxlib.messageFor("not_found").indexOf("TEXT") === -1);
});
h.test("box: missing env -> box_unavailable without calling out", function () {
  var called = false;
  var send = function () { called = true; return { statusCode: 200, body: "{}" }; };
  h.assert.strictEqual(make({ MD_BOX_URL: "http://x:1" }, send).get("/v1/x").code, "box_unavailable");
  h.assert.strictEqual(make({ MD_MGMT_TOKEN: "t" }, send).get("/v1/x").code, "box_unavailable");
  h.assert.strictEqual(called, false);
});
