"use strict";
// Route logic. Pure ES5 and free of PocketBase globals: everything it needs arrives in
// `deps`, so test/handlers.test.js drives it with a fake box and a fake store.
//
//   handle(routeId, ctx, deps)  ->  { status, type: "json"|"html"|"blob"|"none", body, contentType? }
//
//   ctx  = { param(name), query(name), contentType, rawBody (string), bodyTooLarge (bool) }
//   deps = { box: {get, put, post}, store: {...}, readAsset(file) -> bytes|null }
//
// Order inside every handler: validate the path parameters, then the body, THEN call the box
// or the store. A request that fails validation never reaches the box.

var validate = require(__hooks + "/lib/validate.js");
var render = require(__hooks + "/lib/render.js");
var fixed = require(__hooks + "/lib/fixed.js");
var boxlib = require(__hooks + "/lib/box.js");

var MAX_DEVICES = 50;
var ASSET_TYPES = { js: "text/javascript; charset=utf-8", css: "text/css; charset=utf-8" };

// ---------------------------------------------------------------- response builders

function json(status, body) {
  return { status: status, type: "json", body: body };
}

function html(body) {
  return { status: 200, type: "html", body: body };
}

function err(status, code, message) {
  return json(status, { error: code, message: message });
}

function fromFail(f) {
  return err(f.status, f.code, f.message);
}

function fromBox(r) {
  return err(r.status, r.code, boxlib.messageFor(r.code));
}

function bad(msg) {
  return { kind: "err", text: msg };
}

function okMsg(msg) {
  return { kind: "ok", text: msg };
}

function boxMsg(r) {
  return bad(boxlib.messageFor(r.code));
}

// ---------------------------------------------------------------- request body helpers

function mediaType(ctx) {
  return String(ctx.contentType || "").split(";")[0].replace(/^\s+|\s+$/g, "").toLowerCase();
}

// { ok, value } for a JSON object body, or { ok:false } (wrong media type, bad JSON, too large).
function jsonBody(ctx) {
  if (ctx.bodyTooLarge || mediaType(ctx) !== "application/json") {
    return { ok: false };
  }
  try {
    return { ok: true, value: JSON.parse(ctx.rawBody) };
  } catch (e) {
    return { ok: false };
  }
}

// The parsed form (null-prototype object) or null.
function formBody(ctx) {
  if (ctx.bodyTooLarge || mediaType(ctx) !== "application/x-www-form-urlencoded") {
    return null;
  }
  return validate.parseForm(ctx.rawBody);
}

function tooLarge(ctx) {
  return ctx.bodyTooLarge ? err(413, "body_too_large", "That request is too large.") : null;
}

// ---------------------------------------------------------------- shared data

// The /api/md/status answer. A box that does not answer gives the "down" shape.
function statusData(box) {
  var down = { box_reachable: false, audit: null, classes: 0, pending_notices: 0 };
  var v = box.get("/v1/audit/verify");
  if (!v.ok || v.data === null || typeof v.data !== "object") {
    return down;
  }
  var sb = box.get("/v1/switchboard");
  if (!sb.ok || sb.data === null || typeof sb.data !== "object" || Array.isArray(sb.data)) {
    return down;
  }
  var nt = box.get("/v1/notices");
  if (!nt.ok || !Array.isArray(nt.data)) {
    return down;
  }
  var length = typeof v.data.length === "number" && v.data.length >= 0 ? Math.floor(v.data.length) : 0;
  return {
    box_reachable: true,
    audit: { ok: v.data.ok === true, length: length },
    classes: Object.keys(sb.data).length,
    pending_notices: nt.data.length
  };
}

// Fetch from the box and render, or render the plain "not answering" fragment.
function viewFromBox(deps, boxPath, build, id, uiPath, msg) {
  var r = deps.box.get(boxPath);
  if (!r.ok) {
    return html(render.unavailable(id, uiPath, msg));
  }
  return html(build(r.data, msg));
}

// ---------------------------------------------------------------- page and assets

function indexPage() {
  return html(render.indexPage());
}

function asset(ctx, deps) {
  var file = validate.validAssetFile(ctx.param("file"));
  if (!file) {
    return err(404, "not_found", "There is no such file.");
  }
  var bytes = deps.readAsset(file);
  if (bytes === null || bytes === undefined) {
    return err(404, "not_found", "There is no such file.");
  }
  var ext = file.slice(file.lastIndexOf(".") + 1);
  return { status: 200, type: "blob", contentType: ASSET_TYPES[ext] || "application/octet-stream", body: bytes };
}

function notFound() {
  return err(404, "not_found", "There is nothing at that address.");
}

// ---------------------------------------------------------------- JSON API

var H = {};

H["page.index"] = indexPage;
H["page.asset"] = asset;
H["page.notfound"] = notFound;

H["api.status"] = function (ctx, deps) {
  return json(200, statusData(deps.box));
};

H["api.switchboard.get"] = function (ctx, deps) {
  var r = deps.box.get("/v1/switchboard");
  return r.ok ? json(200, r.data) : fromBox(r);
};

H["api.switchboard.put"] = function (ctx, deps) {
  var cls = validate.validClass(ctx.param("class"));
  if (!cls) {
    return err(422, "invalid_class", "That kind of connection is not a valid name.");
  }
  var big = tooLarge(ctx);
  if (big) {
    return big;
  }
  var b = jsonBody(ctx);
  if (!b.ok) {
    return err(422, "invalid_switch_patch", "Send a JSON object with egress and/or capture.");
  }
  var p = validate.checkSwitchPatch(b.value);
  if (!p.ok) {
    return fromFail(p);
  }
  var r = deps.box.put("/v1/switchboard/" + encodeURIComponent(cls), p.value);
  return r.ok ? json(200, r.data) : fromBox(r);
};

H["api.notices.get"] = function (ctx, deps) {
  var r = deps.box.get("/v1/notices");
  return r.ok ? json(200, r.data) : fromBox(r);
};

H["api.notices.act"] = function (ctx, deps) {
  var id = validate.validUuid(ctx.param("id"));
  if (!id) {
    return err(422, "invalid_notice_id", "That notice id is not valid.");
  }
  var action = validate.validAction(ctx.param("action"));
  if (!action) {
    return err(422, "invalid_action", "The action must be enable_egress or enable_capture.");
  }
  var r = deps.box.post("/v1/notices/" + id + "/" + action);
  return r.ok ? json(200, r.data) : fromBox(r);
};

H["api.activity.get"] = function (ctx, deps) {
  var l = validate.checkLimit(ctx.query("limit"));
  if (!l.ok) {
    return fromFail(l);
  }
  var r = deps.box.get("/v1/activity?limit=" + l.value);
  return r.ok ? json(200, r.data) : fromBox(r);
};

H["api.activity.undo"] = function (ctx, deps) {
  var seq = validate.validSeq(ctx.param("seq"));
  if (!seq) {
    return err(422, "invalid_seq", "That entry number is not valid.");
  }
  var r = deps.box.post("/v1/activity/" + seq + "/undo");
  return r.ok ? json(200, r.data) : fromBox(r);
};

H["api.tracker"] = function (ctx, deps) {
  var r = deps.box.get("/v1/education/tracker-view");
  return r.ok ? json(200, r.data) : fromBox(r);
};

H["api.coverage"] = function () {
  return json(200, fixed.coverage());
};

H["api.prefs.get"] = function (ctx, deps) {
  return json(200, deps.store.getPreferences());
};

H["api.prefs.put"] = function (ctx, deps) {
  var big = tooLarge(ctx);
  if (big) {
    return big;
  }
  var b = jsonBody(ctx);
  if (!b.ok) {
    return err(422, "invalid_preferences", "The preferences are not valid.");
  }
  var p = validate.checkPreferences(b.value);
  if (!p.ok) {
    return fromFail(p);
  }
  return json(200, deps.store.setPreferences(mergePrefs(deps.store.getPreferences(), p.value)));
};

H["api.devices.list"] = function (ctx, deps) {
  return json(200, { devices: deps.store.listDevices() });
};

H["api.devices.create"] = function (ctx, deps) {
  var big = tooLarge(ctx);
  if (big) {
    return big;
  }
  var b = jsonBody(ctx);
  if (!b.ok) {
    return err(422, "invalid_device", "A device needs a name (1 to 64 characters) and a kind.");
  }
  var d = validate.checkDevice(b.value);
  if (!d.ok) {
    return fromFail(d);
  }
  if (deps.store.countDevices() >= MAX_DEVICES) {
    return err(409, "too_many_devices", "You can list up to " + MAX_DEVICES + " devices.");
  }
  return json(201, deps.store.createDevice(d.value));
};

H["api.devices.delete"] = function (ctx, deps) {
  var id = validate.validDeviceId(ctx.param("id"));
  if (!id || !deps.store.deleteDevice(id)) {
    return err(404, "not_found", "There is no such device.");
  }
  return { status: 204, type: "none", body: null };
};

H["api.export"] = function (ctx, deps) {
  return json(200, { preferences: deps.store.getPreferences(), devices: deps.store.listDevices() });
};

function mergePrefs(current, patch) {
  return {
    display_name: patch.display_name !== undefined ? patch.display_name : current.display_name,
    default_device: patch.default_device !== undefined ? patch.default_device : current.default_device,
    notify_new_class: patch.notify_new_class !== undefined ? patch.notify_new_class : current.notify_new_class
  };
}

// ---------------------------------------------------------------- HTML fragments (/ui/...)
// Problems are shown INSIDE the fragment with status 200, so htmx swaps them in.

H["ui.status"] = function (ctx, deps) {
  return html(render.status(statusData(deps.box)));
};

function noticesView(deps, msg) {
  return viewFromBox(deps, "/v1/notices", render.notices, "md-notices", "ui/notices", msg);
}

H["ui.notices.get"] = function (ctx, deps) {
  return noticesView(deps, null);
};

H["ui.notices.act"] = function (ctx, deps) {
  var id = validate.validUuid(ctx.param("id"));
  var action = validate.validAction(ctx.param("action"));
  if (!id || !action) {
    return noticesView(deps, bad("That request was not understood."));
  }
  var r = deps.box.post("/v1/notices/" + id + "/" + action);
  if (!r.ok) {
    return noticesView(deps, boxMsg(r));
  }
  return noticesView(deps, okMsg(action === "enable_egress" ?
    "Done. That kind of connection may now go out." :
    "Done. That kind of connection will now be recorded, as described below."));
};

function switchboardView(deps, msg) {
  return viewFromBox(deps, "/v1/switchboard", render.switchboard, "md-switchboard", "ui/switchboard", msg);
}

H["ui.switchboard.get"] = function (ctx, deps) {
  return switchboardView(deps, null);
};

H["ui.switchboard.put"] = function (ctx, deps) {
  var cls = validate.validClass(ctx.param("class"));
  var f = validate.checkSwitchForm(formBody(ctx));
  if (!cls || !f.ok) {
    return switchboardView(deps, bad("That request was not understood."));
  }
  var r = deps.box.put("/v1/switchboard/" + encodeURIComponent(cls), f.value);
  if (!r.ok) {
    return switchboardView(deps, boxMsg(r));
  }
  return switchboardView(deps, okMsg("Saved."));
};

function activityView(deps, msg) {
  return viewFromBox(deps, "/v1/activity?limit=" + validate.DEFAULT_LIMIT, render.activity, "md-activity", "ui/activity", msg);
}

H["ui.activity.get"] = function (ctx, deps) {
  return activityView(deps, null);
};

H["ui.activity.undo"] = function (ctx, deps) {
  var seq = validate.validSeq(ctx.param("seq"));
  if (!seq) {
    return activityView(deps, bad("That request was not understood."));
  }
  var r = deps.box.post("/v1/activity/" + seq + "/undo");
  if (!r.ok) {
    return activityView(deps, boxMsg(r));
  }
  return activityView(deps, okMsg("Undone. The switch is back as it was."));
};

H["ui.tracker"] = function (ctx, deps) {
  return viewFromBox(deps, "/v1/education/tracker-view", render.tracker, "md-tracker", "ui/tracker", null);
};

function devicesView(deps, msg) {
  return html(render.devices(deps.store.listDevices(), msg));
}

H["ui.devices.get"] = function (ctx, deps) {
  return devicesView(deps, null);
};

H["ui.devices.create"] = function (ctx, deps) {
  var d = validate.checkDeviceForm(formBody(ctx));
  if (!d.ok) {
    return devicesView(deps, bad("A device needs a name (1 to 64 characters, no control characters) and a kind."));
  }
  if (deps.store.countDevices() >= MAX_DEVICES) {
    return devicesView(deps, bad("You can list up to " + MAX_DEVICES + " devices. Remove one first."));
  }
  deps.store.createDevice(d.value);
  return devicesView(deps, okMsg("Added."));
};

H["ui.devices.delete"] = function (ctx, deps) {
  var id = validate.validDeviceId(ctx.param("id"));
  if (!id || !deps.store.deleteDevice(id)) {
    return devicesView(deps, bad("There is no such device."));
  }
  return devicesView(deps, okMsg("Removed."));
};

H["ui.preferences.get"] = function (ctx, deps) {
  return html(render.preferences(deps.store.getPreferences(), null));
};

H["ui.preferences.put"] = function (ctx, deps) {
  var p = validate.checkPreferencesForm(formBody(ctx));
  if (!p.ok) {
    return html(render.preferences(deps.store.getPreferences(), bad("The preferences are not valid. The name may be up to 64 characters with no control characters.")));
  }
  var stored = deps.store.setPreferences(mergePrefs(deps.store.getPreferences(), p.value));
  return html(render.preferences(stored, okMsg("Saved.")));
};

// ---------------------------------------------------------------- entry point

function handle(routeId, ctx, deps) {
  var fn = Object.prototype.hasOwnProperty.call(H, routeId) ? H[routeId] : null;
  if (!fn) {
    return notFound();
  }
  return fn(ctx, deps);
}

module.exports = { handle: handle, routes: Object.keys(H), statusData: statusData, MAX_DEVICES: MAX_DEVICES };
