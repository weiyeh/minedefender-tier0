"use strict";
// HTML rendering of the page and of every fragment. Pure ES5, no PocketBase globals.
//
// Rules kept here (checked by test/render.test.js):
//   * every value that comes from the box or the customer is passed through esc(); no value
//     is concatenated into HTML any other way;
//   * no inline <script>, no inline event handler (on...=), no style="..." attribute: the
//     portal's Content-Security-Policy forbids them. Behaviour is htmx attributes plus
//     assets/site.js;
//   * every URL is relative (ui/..., assets/...) except the portal links, which are absolute
//     portal paths on purpose (/my, /learn, /account, /account/data, /localdefender).

var escapeLib = require(__hooks + "/lib/escape.js");
var validate = require(__hooks + "/lib/validate.js");
var fixed = require(__hooks + "/lib/fixed.js");

var esc = escapeLib.esc;

var DEVICE_KIND_LABELS = { phone: "Phone", tablet: "Tablet", computer: "Computer", tv: "TV", other: "Other" };
var DEFAULT_DEVICE_LABELS = { "": "No default", iphone: "iPhone", android: "Android", windows: "Windows", mac: "Mac" };
var EVENT_LABELS = {
  "switch.changed": "You changed a switch",
  "notice.raised": "A new kind of connection was seen",
  "egress.refused": "A connection was refused",
  "undo": "A change was undone"
};

// ---------------------------------------------------------------- small helpers

function isObj(v) {
  return v !== null && typeof v === "object" && !Array.isArray(v);
}

function str(v) {
  return typeof v === "string" ? v : "";
}

// A non-negative whole number as text, "0" for anything else.
function whole(v) {
  var n = typeof v === "number" ? v : NaN;
  if (!isFinite(n) || n < 0) {
    return "0";
  }
  return String(Math.floor(n));
}

function humanBytes(v) {
  var n = typeof v === "number" && isFinite(v) && v > 0 ? v : 0;
  var units = ["B", "KB", "MB", "GB", "TB"];
  var i = 0;
  while (n >= 1024 && i < units.length - 1) {
    n = n / 1024;
    i++;
  }
  return (i === 0 ? String(Math.floor(n)) : (Math.round(n * 10) / 10).toFixed(1)) + " " + units[i];
}

function onOff(b) {
  return b === true ? "on" : "off";
}

function list(items) {
  var html = "<ul>";
  for (var i = 0; i < items.length; i++) {
    html += "<li>" + esc(items[i]) + "</li>";
  }
  return html + "</ul>";
}

function banner(msg) {
  if (!msg || typeof msg.text !== "string") {
    return "";
  }
  if (msg.kind === "err") {
    return "<p class=\"banner err\" role=\"alert\">" + esc(msg.text) + "</p>";
  }
  return "<p class=\"banner ok\" role=\"status\">" + esc(msg.text) + "</p>";
}

// The two fixed halves, shown with every switch and notice (Principles 6 and 7).
function halves() {
  return "<div class=\"halves\">" +
    "<div><h4>What is recorded</h4>" + list(fixed.RECORDED) + "</div>" +
    "<div><h4>What is not recorded</h4>" + list(fixed.NOT_RECORDED) + "</div>" +
    "</div>";
}

// ---------------------------------------------------------------- unavailable

// Plain sentence in place of a fragment whose data needs the box, when the box is down.
// No box URL, no error text.
function unavailable(id, path, msg) {
  return "<div id=\"" + esc(id) + "\" class=\"panel\">" +
    banner(msg) +
    "<p>The private service is not answering right now. Nothing has been lost; try again in a moment.</p>" +
    "<button type=\"button\" class=\"btn secondary\" hx-get=\"" + esc(path) + "\" hx-target=\"#" + esc(id) + "\" hx-swap=\"outerHTML\">Try again</button>" +
    "</div>";
}

// ---------------------------------------------------------------- status

function status(data) {
  var root = "<div id=\"md-status\" class=\"panel\" hx-get=\"ui/status\" hx-trigger=\"every 30s\" hx-swap=\"outerHTML\">";
  if (!data || data.box_reachable !== true) {
    return root + "<p class=\"err\"><strong>Not answering.</strong> The private service is not answering right now.</p>" +
      "<p class=\"muted\">This page checks again every half minute.</p></div>";
  }
  var audit = data.audit;
  var auditLine;
  if (audit && audit.ok === true) {
    auditLine = "<dd class=\"on\">Verified: the record of changes is intact (" + esc(whole(audit.length)) + " entries).</dd>";
  } else {
    auditLine = "<dd class=\"err\">Not verified: the record of changes could not be checked.</dd>";
  }
  return root +
    "<p class=\"on\"><strong>Answering.</strong> Your private service is running.</p>" +
    "<dl class=\"kv\">" +
    "<dt>Record of changes</dt>" + auditLine +
    "<dt>Kinds of connection seen</dt><dd>" + esc(whole(data.classes)) + "</dd>" +
    "<dt>Waiting for your decision</dt><dd>" + esc(whole(data.pending_notices)) + "</dd>" +
    "</dl></div>";
}

// ---------------------------------------------------------------- notices

function noticeCard(n) {
  if (!isObj(n)) {
    return "";
  }
  var id = validate.validUuid(n.id);
  var html = "<li class=\"notice\">" +
    "<h3>" + esc(str(n.class)) + "</h3>" +
    "<p class=\"muted\">Kind: " + esc(str(n.category)) + ". First seen " + esc(str(n.raised_at)) + ".</p>" +
    "<p>This is a new kind of connection. It is refused until you decide.</p>" +
    halves();
  if (id) {
    html += "<div class=\"actions\">" +
      "<button type=\"button\" class=\"btn\" hx-post=\"ui/notices/" + esc(id) + "/enable_egress\" hx-target=\"#md-notices\" hx-swap=\"outerHTML\">Allow it out</button>" +
      "<button type=\"button\" class=\"btn secondary\" hx-post=\"ui/notices/" + esc(id) + "/enable_capture\" hx-target=\"#md-notices\" hx-swap=\"outerHTML\">Record it</button>" +
      "</div>" +
      "<p class=\"muted\">\"Allow it out\" lets this kind of connection go through. \"Record it\" keeps the short note described under \"What is recorded\".</p>";
  }
  return html + "</li>";
}

function notices(items, msg) {
  var root = "<div id=\"md-notices\" class=\"panel\" hx-get=\"ui/notices\" hx-trigger=\"every 30s\" hx-swap=\"outerHTML\">" + banner(msg);
  if (!Array.isArray(items) || items.length === 0) {
    return root + "<p>Nothing is waiting for your decision.</p><p class=\"muted\">" + esc(fixed.STARTS_OFF) + "</p></div>";
  }
  var html = root + "<p class=\"muted\">" + esc(fixed.STARTS_OFF) + "</p><ul class=\"plain\">";
  for (var i = 0; i < items.length; i++) {
    html += noticeCard(items[i]);
  }
  return html + "</ul></div>";
}

// ---------------------------------------------------------------- switchboard

function switchForm(cls, which, current) {
  var turnOn = current !== true;
  var label = (which === "egress" ? "Let out: " : "Record: ") + (current === true ? "on" : "off");
  var action = turnOn ? "Turn on" : "Turn off";
  return "<form class=\"switch\" hx-put=\"ui/switchboard/" + esc(encodeURIComponent(cls)) + "\" hx-target=\"#md-switchboard\" hx-swap=\"outerHTML\">" +
    "<input type=\"hidden\" name=\"switch\" value=\"" + which + "\">" +
    "<input type=\"hidden\" name=\"value\" value=\"" + (turnOn ? "on" : "off") + "\">" +
    "<span class=\"" + (current === true ? "on" : "off") + "\">" + esc(label) + "</span> " +
    "<button type=\"submit\" class=\"btn small " + (turnOn ? "" : "secondary") + "\" aria-label=\"" + esc(action + " " + (which === "egress" ? "letting out" : "recording") + " for " + cls) + "\">" + action + "</button>" +
    "</form>";
}

function switchboard(board, msg) {
  var root = "<div id=\"md-switchboard\" class=\"panel\">" + banner(msg);
  var names = isObj(board) ? Object.keys(board).sort() : [];
  var html = root + "<p class=\"muted\">" + esc(fixed.STARTS_OFF) + "</p>";
  if (names.length === 0) {
    return html + "<p>No connections have been seen yet. When a device uses your private proxy, each new kind of connection appears here, switched off.</p>" + halves() + "</div>";
  }
  html += "<div class=\"scroll\"><table><caption class=\"sr\">Switches for each kind of connection</caption><thead><tr>" +
    "<th scope=\"col\">Kind of connection</th><th scope=\"col\">Category</th>" +
    "<th scope=\"col\">Let it out</th><th scope=\"col\">Record it</th><th scope=\"col\">Refine and sell</th>" +
    "</tr></thead><tbody>";
  for (var i = 0; i < names.length; i++) {
    var cls = names[i];
    var st = isObj(board[cls]) ? board[cls] : {};
    var ok = validate.validClass(cls) !== null;
    html += "<tr><th scope=\"row\">" + esc(cls) + "</th><td>" + esc(str(st.category)) + "</td>";
    if (ok) {
      html += "<td>" + switchForm(cls, "egress", st.egress) + "</td><td>" + switchForm(cls, "capture", st.capture) + "</td>";
    } else {
      html += "<td>" + esc(onOff(st.egress)) + "</td><td>" + esc(onOff(st.capture)) + "</td>";
    }
    html += "<td><span class=\"off\">Off, always.</span> " + esc(fixed.NEVER_SOLD) + "</td></tr>";
  }
  html += "</tbody></table></div>" + halves() + "</div>";
  return html;
}

// ---------------------------------------------------------------- activity

function eventDetail(ev) {
  var p = isObj(ev.payload) ? ev.payload : {};
  var parts = [];
  if (typeof p.class === "string" && p.class !== "") {
    parts.push(p.class);
  }
  if (ev.event_type === "switch.changed" || ev.event_type === "undo") {
    parts.push("let out " + onOff(p.egress) + ", record " + onOff(p.capture));
  }
  return parts.join(": ");
}

function activity(events, msg) {
  var html = "<div id=\"md-activity\" class=\"panel\">" + banner(msg);
  if (!Array.isArray(events) || events.length === 0) {
    return html + "<p>Nothing has happened yet.</p></div>";
  }
  html += "<ul class=\"plain\">";
  for (var i = 0; i < events.length; i++) {
    var ev = events[i];
    if (!isObj(ev)) {
      continue;
    }
    var label = EVENT_LABELS[str(ev.event_type)] || "Private service event";
    var detail = eventDetail(ev);
    var seq = typeof ev.seq === "number" ? validate.validSeq(String(ev.seq)) : null;
    html += "<li class=\"event\"><div><strong>" + esc(label) + "</strong>" +
      (detail ? " <span>" + esc(detail) + "</span>" : "") +
      "<br><span class=\"muted\">" + esc(str(ev.ts)) + " (entry " + esc(whole(ev.seq)) + ")</span></div>";
    if (ev.event_type === "switch.changed" && seq) {
      html += "<button type=\"button\" class=\"btn small secondary\" hx-post=\"ui/activity/" + esc(seq) + "/undo\" hx-target=\"#md-activity\" hx-swap=\"outerHTML\" aria-label=\"Undo entry " + esc(seq) + "\">Undo</button>";
    }
    html += "</li>";
  }
  return html + "</ul><p class=\"muted\">Undo puts a switch back. It adds a new entry to the record; nothing is ever deleted.</p></div>";
}

// ---------------------------------------------------------------- tracker view

function busiestHours(hours) {
  if (!Array.isArray(hours)) {
    return "";
  }
  var rows = [];
  for (var h = 0; h < hours.length && h < 24; h++) {
    if (typeof hours[h] === "number" && hours[h] > 0) {
      rows.push({ h: h, n: hours[h] });
    }
  }
  rows.sort(function (a, b) { return b.n - a.n || a.h - b.h; });
  var out = [];
  for (var i = 0; i < rows.length && i < 3; i++) {
    out.push((rows[i].h < 10 ? "0" : "") + rows[i].h + ":00");
  }
  return out.join(", ");
}

function tracker(view) {
  var html = "<div id=\"md-tracker\" class=\"panel\">" +
    "<p>This is what someone watching your devices' connections could work out: which servers, when, and how much. It is drawn from your private service's own record.</p>";
  var names = isObj(view) ? Object.keys(view).sort() : [];
  if (names.length === 0) {
    return html + "<p>There is nothing to show yet.</p></div>";
  }
  html += "<div class=\"scroll\"><table><caption class=\"sr\">What a tracker would see, by kind of connection</caption><thead><tr>" +
    "<th scope=\"col\">Kind of connection</th><th scope=\"col\">Servers</th><th scope=\"col\">Connections</th>" +
    "<th scope=\"col\">Sent / received</th><th scope=\"col\">Busiest hours</th><th scope=\"col\">Last seen</th></tr></thead><tbody>";
  for (var i = 0; i < names.length; i++) {
    var v = isObj(view[names[i]]) ? view[names[i]] : {};
    var dests = Array.isArray(v.destinations) ? v.destinations : [];
    var shown = [];
    for (var d = 0; d < dests.length && d < 8; d++) {
      shown.push(str(dests[d]));
    }
    var more = dests.length > 8 ? " and " + (dests.length - 8) + " more" : "";
    var bytes = isObj(v.bytes) ? v.bytes : {};
    html += "<tr><th scope=\"row\">" + esc(names[i]) + "</th>" +
      "<td>" + esc(shown.join(", ") + more) + "</td>" +
      "<td>" + esc(whole(v.connection_count)) + "</td>" +
      "<td>" + esc(humanBytes(bytes.up)) + " / " + esc(humanBytes(bytes.down)) + "</td>" +
      "<td>" + esc(busiestHours(v.hours_of_day)) + "</td>" +
      "<td>" + esc(str(v.last_seen)) + "</td></tr>";
  }
  return html + "</tbody></table></div></div>";
}

// ---------------------------------------------------------------- devices

function selectOptions(values, labels, selected) {
  var html = "";
  for (var i = 0; i < values.length; i++) {
    html += "<option value=\"" + esc(values[i]) + "\"" + (values[i] === selected ? " selected" : "") + ">" + esc(labels[values[i]]) + "</option>";
  }
  return html;
}

function devices(items, msg) {
  var html = "<div id=\"md-devices\" class=\"panel\">" + banner(msg);
  if (!Array.isArray(items) || items.length === 0) {
    html += "<p>You have not added any devices yet.</p>";
  } else {
    html += "<ul class=\"plain\">";
    for (var i = 0; i < items.length; i++) {
      var d = items[i];
      if (!isObj(d)) {
        continue;
      }
      var id = validate.validDeviceId(d.id);
      var name = str(d.name);
      html += "<li class=\"event\"><div><strong>" + esc(name) + "</strong> <span class=\"muted\">" +
        esc(DEVICE_KIND_LABELS[str(d.kind)] || "Other") + ", added " + esc(str(d.added_at)) + "</span></div>";
      if (id) {
        html += "<button type=\"button\" class=\"btn small danger\" hx-delete=\"ui/devices/" + esc(id) + "\" hx-target=\"#md-devices\" hx-swap=\"outerHTML\" hx-confirm=\"Remove this device from your list?\" aria-label=\"" + esc("Remove " + name) + "\">Remove</button>";
      }
      html += "</li>";
    }
    html += "</ul>";
  }
  html += "<form class=\"stack\" hx-post=\"ui/devices\" hx-target=\"#md-devices\" hx-swap=\"outerHTML\">" +
    "<h3>Add a device</h3>" +
    "<label for=\"device-name\">Name (up to 64 characters)</label>" +
    "<input id=\"device-name\" name=\"name\" type=\"text\" maxlength=\"64\" required autocomplete=\"off\">" +
    "<label for=\"device-kind\">Kind</label>" +
    "<select id=\"device-kind\" name=\"kind\">" + selectOptions(validate.DEVICE_KINDS, DEVICE_KIND_LABELS, "phone") + "</select>" +
    "<button type=\"submit\" class=\"btn\">Add device</button>" +
    "</form>" +
    "<p>To point a device at your private proxy, <a href=\"/my\">set up a device</a>.</p>" +
    "<p class=\"muted\">This list is only a memo for you. It does not change what the proxy does.</p></div>";
  return html;
}

// ---------------------------------------------------------------- preferences

function preferences(p, msg) {
  var prefs = isObj(p) ? p : {};
  return "<div id=\"md-preferences\" class=\"panel\">" + banner(msg) +
    "<form class=\"stack\" hx-put=\"ui/preferences\" hx-target=\"#md-preferences\" hx-swap=\"outerHTML\">" +
    "<label for=\"pref-name\">Your name for this page (up to 64 characters)</label>" +
    "<input id=\"pref-name\" name=\"display_name\" type=\"text\" maxlength=\"64\" value=\"" + esc(str(prefs.display_name)) + "\" autocomplete=\"off\">" +
    "<label for=\"pref-device\">The device you set up most</label>" +
    "<select id=\"pref-device\" name=\"default_device\">" + selectOptions(validate.DEFAULT_DEVICES, DEFAULT_DEVICE_LABELS, str(prefs.default_device)) + "</select>" +
    "<label for=\"pref-notify\">Tell me when a new kind of connection appears</label>" +
    "<select id=\"pref-notify\" name=\"notify_new_class\">" +
    "<option value=\"on\"" + (prefs.notify_new_class === false ? "" : " selected") + ">Yes</option>" +
    "<option value=\"off\"" + (prefs.notify_new_class === false ? " selected" : "") + ">No</option>" +
    "</select>" +
    "<button type=\"submit\" class=\"btn\">Save preferences</button>" +
    "</form></div>";
}

// ---------------------------------------------------------------- the page

function section(id, title, fragmentId, path, intro) {
  return "<section aria-labelledby=\"" + id + "\"><h2 id=\"" + id + "\">" + esc(title) + "</h2>" + (intro || "") +
    "<div id=\"" + fragmentId + "\" hx-get=\"" + path + "\" hx-trigger=\"load\" hx-swap=\"outerHTML\"><p class=\"muted\">Loading.</p></div></section>";
}

function indexPage() {
  var html = "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">" +
    "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">" +
    "<title>Your private site</title>" +
    "<meta name=\"md-csrf\" content=\"__MD_CSRF__\">" +
    "<meta name=\"htmx-config\" content='{\"includeIndicatorStyles\":false,\"allowEval\":false,\"allowScriptTags\":false,\"selfRequestsOnly\":true,\"historyCacheSize\":0}'>" +
    "<link rel=\"stylesheet\" href=\"assets/site.css\">" +
    "<script src=\"assets/htmx.min.js\" defer></script>" +
    "<script src=\"assets/site.js\" defer></script>" +
    "</head><body>" +
    "<header class=\"top\"><div class=\"in\"><span class=\"wordmark\">MineDefender</span>" +
    "<nav aria-label=\"Main\"><a href=\"/my\">Set up a device</a><a href=\"/learn\">Learn</a><a href=\"/account/data\">My data</a><a href=\"/account\">Account</a></nav></div></header>" +
    "<main><h1>Your private site</h1>" +
    "<p class=\"lead\">" + esc(fixed.STARTS_OFF) + " " + esc(fixed.NEVER_SOLD) + "</p>" +
    "<noscript><p class=\"banner err\">This page shows live information with a small helper script, which is switched off in your browser. You can still read each part on its own: " +
    "<a href=\"ui/status\">status</a>, <a href=\"ui/notices\">decisions waiting</a>, <a href=\"ui/switchboard\">switches</a>, <a href=\"ui/activity\">recent activity</a>, " +
    "<a href=\"ui/tracker\">what a tracker would see</a>, <a href=\"ui/devices\">my devices</a>, <a href=\"ui/preferences\">my preferences</a>. Changing anything needs the script.</p></noscript>" +
    section("h-status", "Your private service", "md-status", "ui/status") +
    section("h-notices", "Decisions waiting for you", "md-notices", "ui/notices") +
    section("h-switches", "Your switches", "md-switchboard", "ui/switchboard") +
    section("h-activity", "Recent activity", "md-activity", "ui/activity") +
    section("h-tracker", "What a tracker would see", "md-tracker", "ui/tracker") +
    "<section aria-labelledby=\"h-cannot\"><h2 id=\"h-cannot\">What this service cannot see</h2><div class=\"panel\">" +
    list(fixed.NOT_COVERED) +
    "<p>To cover everything on your own network, <a href=\"/localdefender\">run the software yourself</a>.</p></div></section>" +
    section("h-devices", "My devices", "md-devices", "ui/devices") +
    section("h-prefs", "My preferences", "md-preferences", "ui/preferences") +
    "</main><footer><p>" + esc(fixed.NEVER_SOLD) + "</p></footer></body></html>";
  return html;
}

module.exports = {
  indexPage: indexPage,
  status: status,
  notices: notices,
  switchboard: switchboard,
  activity: activity,
  tracker: tracker,
  devices: devices,
  preferences: preferences,
  unavailable: unavailable,
  humanBytes: humanBytes,
  busiestHours: busiestHours
};
