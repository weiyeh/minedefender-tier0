"use strict";
// The only module that touches the PocketBase request/response event `e` and the globals
// $os, $http, toString. main.pb.js calls into it from each handler (a handler runs in an
// isolated scope, so shared code is `require`d from here, not shared through variables).

var authLib = require(__hooks + "/lib/auth.js");
var boxLib = require(__hooks + "/lib/box.js");
var handlers = require(__hooks + "/lib/handlers.js");
var store = require(__hooks + "/lib/store.js");

var MAX_BODY = 65536; // 64 KiB, the same bound the hosting relay applies

function getenv(name) {
  return $os.getenv(name) || "";
}

// ---- authentication: the global middleware (routerUse)

// Everything except GET/HEAD /api/health needs X-MD-Site-Token, compared in constant time.
// With no MD_SITE_TOKEN configured nothing passes (fail closed).
function guard(e) {
  var method = e.request.method;
  var path = e.request.url.path;
  if ((method === "GET" || method === "HEAD") && path === "/api/health") {
    return e.next();
  }
  var given = e.request.header.get("X-MD-Site-Token");
  if (!authLib.tokenOk(given, getenv("MD_SITE_TOKEN"))) {
    return e.json(401, { error: "unauthorized", message: "A valid site token is required." });
  }
  return e.next();
}

// ---- request context and response

function bodyOf(e, method) {
  var out = { rawBody: "", bodyTooLarge: false };
  if (method !== "POST" && method !== "PUT") {
    return out;
  }
  var len = e.request.contentLength;
  if (typeof len === "number" && len > MAX_BODY) {
    out.bodyTooLarge = true;
    return out;
  }
  try {
    var raw = toString(e.request.body);
    if (raw.length > MAX_BODY) {
      out.bodyTooLarge = true;
    } else {
      out.rawBody = raw;
    }
  } catch (err) {
    out.bodyTooLarge = true; // the server's own body limit tripped
  }
  return out;
}

function makeCtx(e) {
  var method = e.request.method;
  var b = bodyOf(e, method);
  return {
    param: function (name) { return e.request.pathValue(name); },
    query: function (name) { return e.request.url.query().get(name); },
    contentType: e.request.header.get("Content-Type"),
    rawBody: b.rawBody,
    bodyTooLarge: b.bodyTooLarge
  };
}

function makeDeps() {
  return {
    box: boxLib.create({
      getenv: getenv,
      send: function (params) { return $http.send(params); },
      decode: function (bytes) { return toString(bytes); }
    }),
    store: store,
    readAsset: function (file) {
      try {
        return $os.readFile(__hooks + "/../pb_public/assets/" + file);
      } catch (err) {
        return null;
      }
    }
  };
}

function noStore(e) {
  try {
    e.response.header().set("Cache-Control", "no-store");
  } catch (err) {
    // optional; the portal sets Cache-Control as well
  }
}

function send(e, r) {
  noStore(e);
  if (r.type === "json") {
    return e.json(r.status, r.body);
  }
  if (r.type === "html") {
    return e.html(r.status, r.body);
  }
  if (r.type === "blob") {
    return e.blob(r.status, r.contentType, r.body);
  }
  return e.noContent(r.status);
}

// One call per route: build the context, run the handler, send the answer. An unexpected
// exception becomes a plain 500 with no detail; only the route id is logged.
function handle(routeId, e) {
  var r;
  try {
    r = handlers.handle(routeId, makeCtx(e), makeDeps());
  } catch (err) {
    try {
      $app.logger().error("site handler failed", "route", routeId);
    } catch (err2) {
      // nothing to do
    }
    r = { status: 500, type: "json", body: { error: "internal", message: "Something went wrong in the private site." } };
  }
  return send(e, r);
}

module.exports = { guard: guard, handle: handle };
