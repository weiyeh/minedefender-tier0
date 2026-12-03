"use strict";
// Pure validation of every path parameter, query value and body of contract section 4.
// Nothing here touches PocketBase, the box or the network. Handlers call these BEFORE
// any box call. Pure ES5.
//
// Conventions: the validX(string) functions return the (normalised) value, or null.
// The checkX(body) functions return { ok: true, value } or
// { ok: false, status, code, message }.

var CLASS_RE = /^[a-z0-9._:-]{1,253}$/;
var UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
var SEQ_RE = /^[0-9]{1,15}$/;
var DEVICE_ID_RE = /^[a-z0-9]{1,32}$/;
var ASSET_RE = /^[a-z0-9._-]{1,64}$/;

var ACTIONS = ["enable_egress", "enable_capture"];
var ASSET_FILES = ["htmx.min.js", "site.css", "site.js"];
var DEVICE_KINDS = ["phone", "tablet", "computer", "tv", "other"];
var DEFAULT_DEVICES = ["iphone", "android", "windows", "mac", ""];

var MAX_NAME = 64;
var DEFAULT_LIMIT = 20;
var MAX_LIMIT = 100;
var MAX_FORM_PAIRS = 20;

// C0 and C1 controls, DEL, and the Unicode line/paragraph separators.
var CONTROL_RE = /[\u0000-\u001f\u007f-\u009f\u2028\u2029]/;

function fail(status, code, message) {
  return { ok: false, status: status, code: code, message: message };
}

function good(value) {
  return { ok: true, value: value };
}

function isString(v) {
  return typeof v === "string";
}

function isPlainObject(v) {
  if (v === null || typeof v !== "object" || Array.isArray(v)) {
    return false;
  }
  var proto = Object.getPrototypeOf(v);
  return proto === null || proto === Object.prototype;
}

function has(obj, key) {
  return Object.prototype.hasOwnProperty.call(obj, key);
}

function inList(list, v) {
  return isString(v) && list.indexOf(v) !== -1;
}

function hasControl(s) {
  return CONTROL_RE.test(s);
}

// Length in Unicode code points (a surrogate pair counts once).
function codePointLength(s) {
  var n = 0;
  for (var i = 0; i < s.length; i++) {
    var c = s.charCodeAt(i);
    if (c >= 0xd800 && c <= 0xdbff && i + 1 < s.length) {
      var d = s.charCodeAt(i + 1);
      if (d >= 0xdc00 && d <= 0xdfff) {
        i++;
      }
    }
    n++;
  }
  return n;
}

// ---------------------------------------------------------------- path parameters

function validClass(s) {
  if (!isString(s) || !CLASS_RE.test(s) || s.indexOf("..") !== -1) {
    return null;
  }
  return s;
}

// Returns the id in lower case (the box issues lower-case v4 UUIDs).
function validUuid(s) {
  if (!isString(s) || !UUID_RE.test(s)) {
    return null;
  }
  return s.toLowerCase();
}

function validAction(s) {
  return inList(ACTIONS, s) ? s : null;
}

function validSeq(s) {
  if (!isString(s) || !SEQ_RE.test(s)) {
    return null;
  }
  return String(parseInt(s, 10));
}

function validDeviceId(s) {
  return isString(s) && DEVICE_ID_RE.test(s) ? s : null;
}

// The pattern of the contract AND a whitelist of the three real files.
function validAssetFile(s) {
  if (!isString(s) || !ASSET_RE.test(s) || s.indexOf("..") !== -1 || s.charAt(0) === ".") {
    return null;
  }
  return ASSET_FILES.indexOf(s) !== -1 ? s : null;
}

// `limit` query value: undefined / "" -> 20; digits only, 1..100. { ok, value }.
function checkLimit(v) {
  if (v === undefined || v === null || v === "") {
    return good(DEFAULT_LIMIT);
  }
  if (!isString(v) || !/^[0-9]{1,4}$/.test(v)) {
    return fail(422, "invalid_limit", "The limit must be a whole number from 1 to 100.");
  }
  var n = parseInt(v, 10);
  if (n < 1 || n > MAX_LIMIT) {
    return fail(422, "invalid_limit", "The limit must be a whole number from 1 to 100.");
  }
  return good(n);
}

// ---------------------------------------------------------------- bodies (JSON values)

// PUT /api/md/switchboard/{class}: { egress?: bool, capture?: bool }, at least one key.
// Any other key (refine_and_sell included, even as false) -> 422 not_available_on_hosted.
function checkSwitchPatch(body) {
  if (!isPlainObject(body)) {
    return fail(422, "invalid_switch_patch", "Send a JSON object with egress and/or capture.");
  }
  var keys = Object.keys(body);
  var i;
  for (i = 0; i < keys.length; i++) {
    if (keys[i] !== "egress" && keys[i] !== "capture") {
      return fail(422, "not_available_on_hosted", "That setting is not available on the hosted plan.");
    }
  }
  if (keys.length === 0) {
    return fail(422, "invalid_switch_patch", "Send at least one of egress or capture.");
  }
  var out = {};
  for (i = 0; i < keys.length; i++) {
    if (typeof body[keys[i]] !== "boolean") {
      return fail(422, "invalid_switch_patch", "egress and capture must be true or false.");
    }
    out[keys[i]] = body[keys[i]];
  }
  return good(out);
}

function checkDisplayName(v) {
  return isString(v) && codePointLength(v) <= MAX_NAME && !hasControl(v);
}

// PUT /api/md/preferences. Every key is optional (a missing key keeps the stored value);
// an unknown key or a bad value -> 422 invalid_preferences.
function checkPreferences(body) {
  var bad = fail(422, "invalid_preferences", "The preferences are not valid.");
  if (!isPlainObject(body)) {
    return bad;
  }
  var keys = Object.keys(body);
  var out = {};
  for (var i = 0; i < keys.length; i++) {
    var k = keys[i];
    var v = body[k];
    if (k === "display_name") {
      if (!checkDisplayName(v)) {
        return bad;
      }
      out.display_name = v;
    } else if (k === "default_device") {
      if (!inList(DEFAULT_DEVICES, v)) {
        return bad;
      }
      out.default_device = v;
    } else if (k === "notify_new_class") {
      if (typeof v !== "boolean") {
        return bad;
      }
      out.notify_new_class = v;
    } else {
      return bad;
    }
  }
  return good(out);
}

// POST /api/md/devices: { name: 1..64 chars, no control characters, kind }.
// Exactly these two keys; the stored name is trimmed.
function checkDevice(body) {
  var bad = fail(422, "invalid_device", "A device needs a name (1 to 64 characters) and a kind.");
  if (!isPlainObject(body)) {
    return bad;
  }
  var keys = Object.keys(body);
  if (keys.length !== 2 || !has(body, "name") || !has(body, "kind")) {
    return bad;
  }
  if (!isString(body.name) || hasControl(body.name)) {
    return bad;
  }
  var name = body.name.replace(/^\s+|\s+$/g, "");
  var len = codePointLength(name);
  if (len < 1 || len > MAX_NAME) {
    return bad;
  }
  if (!inList(DEVICE_KINDS, body.kind)) {
    return bad;
  }
  return good({ name: name, kind: body.kind });
}

// ---------------------------------------------------------------- bodies (HTML forms)

// application/x-www-form-urlencoded -> object with a null prototype, or null when the
// text is malformed, repeats a key, or has too many pairs.
function parseForm(raw) {
  var out = Object.create(null);
  if (!isString(raw)) {
    return null;
  }
  if (raw === "") {
    return out;
  }
  var pairs = raw.split("&");
  if (pairs.length > MAX_FORM_PAIRS) {
    return null;
  }
  for (var i = 0; i < pairs.length; i++) {
    if (pairs[i] === "") {
      continue;
    }
    var eq = pairs[i].indexOf("=");
    var rk = eq === -1 ? pairs[i] : pairs[i].slice(0, eq);
    var rv = eq === -1 ? "" : pairs[i].slice(eq + 1);
    var k;
    var v;
    try {
      k = decodeURIComponent(rk.replace(/\+/g, " "));
      v = decodeURIComponent(rv.replace(/\+/g, " "));
    } catch (e) {
      return null;
    }
    if (k in out) {
      return null;
    }
    out[k] = v;
  }
  return out;
}

// switch=egress|capture & value=on|off (nothing else) -> { egress: bool } or { capture: bool }.
function checkSwitchForm(form) {
  var bad = fail(422, "invalid_switch_patch", "That switch request was not understood.");
  if (!form) {
    return bad;
  }
  var keys = Object.keys(form);
  if (keys.length !== 2 || !has(form, "switch") || !has(form, "value")) {
    return bad;
  }
  if (form["switch"] !== "egress" && form["switch"] !== "capture") {
    return bad;
  }
  if (form.value !== "on" && form.value !== "off") {
    return bad;
  }
  var out = {};
  out[form["switch"]] = form.value === "on";
  return good(out);
}

// display_name & default_device & notify_new_class=on|off. All three expected, none else.
function checkPreferencesForm(form) {
  var bad = fail(422, "invalid_preferences", "The preferences are not valid.");
  if (!form) {
    return bad;
  }
  var keys = Object.keys(form);
  if (keys.length !== 3 || !has(form, "display_name") || !has(form, "default_device") || !has(form, "notify_new_class")) {
    return bad;
  }
  if (form.notify_new_class !== "on" && form.notify_new_class !== "off") {
    return bad;
  }
  return checkPreferences({
    display_name: form.display_name,
    default_device: form.default_device,
    notify_new_class: form.notify_new_class === "on"
  });
}

// name & kind.
function checkDeviceForm(form) {
  if (!form) {
    return fail(422, "invalid_device", "A device needs a name (1 to 64 characters) and a kind.");
  }
  var keys = Object.keys(form);
  var plain = {};
  for (var i = 0; i < keys.length; i++) {
    plain[keys[i]] = form[keys[i]];
  }
  return checkDevice(plain);
}

module.exports = {
  CLASS_RE: CLASS_RE,
  DEVICE_KINDS: DEVICE_KINDS,
  DEFAULT_DEVICES: DEFAULT_DEVICES,
  ACTIONS: ACTIONS,
  ASSET_FILES: ASSET_FILES,
  DEFAULT_LIMIT: DEFAULT_LIMIT,
  hasControl: hasControl,
  codePointLength: codePointLength,
  validClass: validClass,
  validUuid: validUuid,
  validAction: validAction,
  validSeq: validSeq,
  validDeviceId: validDeviceId,
  validAssetFile: validAssetFile,
  checkLimit: checkLimit,
  checkSwitchPatch: checkSwitchPatch,
  checkPreferences: checkPreferences,
  checkDevice: checkDevice,
  parseForm: parseForm,
  checkSwitchForm: checkSwitchForm,
  checkPreferencesForm: checkPreferencesForm,
  checkDeviceForm: checkDeviceForm
};
