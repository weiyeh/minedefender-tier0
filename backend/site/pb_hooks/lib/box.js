"use strict";
// The one client of the box's management API (crates/md-localdefender mgmt.rs).
//
//   create({ getenv, send, decode, timeoutSeconds })  ->  { get, put, post }
//
// `getenv(name)` reads an environment variable, `send(params)` is $http.send, `decode(body)`
// turns the response body (bytes) into a string. They are injected so the module is testable
// with node and holds no PocketBase global.
//
// Every call answers { ok, status, data, code }:
//   ok true   -> status 2xx, data = the parsed JSON body
//   ok false  -> status 502 code "box_unavailable": the box did not answer, answered 5xx,
//                answered 401/403/other unexpected status, or answered 2xx with a body that
//                is not JSON; or status 400/404/409/422 with the box's stable code
//                (`code` when the box sends one, else derived from the status).
// The box's own error TEXT is never returned. Neither the token nor the URL is logged or
// placed in any result; the network error text (which can contain the URL) is dropped.

var TIMEOUT_SECONDS = 5;

var UNAVAILABLE = { ok: false, status: 502, data: null, code: "box_unavailable" };

var PASS_STATUS = { "400": "bad_request", "404": "not_found", "409": "conflict", "422": "not_available_on_hosted" };

// The fixed, plain-words message for a failed call. Never contains box text.
var MESSAGES = {
  box_unavailable: "The private service is not answering right now.",
  not_available_on_hosted: "That setting is not available on the hosted plan.",
  not_found: "The private service has no such item.",
  conflict: "That cannot be done now.",
  bad_request: "The private service did not accept that request."
};

function messageFor(code) {
  return MESSAGES[code] || "The private service did not accept that request.";
}

function create(deps) {
  var timeout = deps.timeoutSeconds || TIMEOUT_SECONDS;

  function call(method, path, body) {
    var base = String(deps.getenv("MD_BOX_URL") || "").replace(/\/+$/, "");
    var token = String(deps.getenv("MD_MGMT_TOKEN") || "");
    if (base === "" || token === "" || path.charAt(0) !== "/") {
      return UNAVAILABLE;
    }
    var headers = { "Authorization": "Bearer " + token, "Accept": "application/json" };
    var params = { url: base + path, method: method, headers: headers, timeout: timeout };
    if (body !== undefined) {
      headers["Content-Type"] = "application/json";
      params.body = JSON.stringify(body);
    }
    var res;
    try {
      res = deps.send(params);
    } catch (err) {
      return UNAVAILABLE; // timeout or network error; the error text is deliberately dropped
    }
    var status = res && typeof res.statusCode === "number" ? res.statusCode : 0;
    var data = null;
    try {
      data = JSON.parse(deps.decode(res.body));
    } catch (err2) {
      data = null;
    }
    if (status >= 200 && status < 300) {
      return data === null ? UNAVAILABLE : { ok: true, status: status, data: data, code: "" };
    }
    var derived = PASS_STATUS[String(status)];
    if (!derived) {
      return UNAVAILABLE; // 5xx, 401/403 (misconfigured token), anything unexpected
    }
    var code = derived;
    if (data && typeof data === "object" && typeof data.code === "string" && /^[a-z0-9_]{1,64}$/.test(data.code)) {
      code = data.code;
    }
    return { ok: false, status: status, data: null, code: code };
  }

  return {
    get: function (path) { return call("GET", path); },
    put: function (path, body) { return call("PUT", path, body); },
    post: function (path, body) { return call("POST", path, body); }
  };
}

module.exports = { create: create, messageFor: messageFor, TIMEOUT_SECONDS: TIMEOUT_SECONDS };
