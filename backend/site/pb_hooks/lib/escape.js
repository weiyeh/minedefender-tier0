"use strict";
// The one HTML escaper. Every value that comes from the box or from the customer
// goes through esc() before it is placed in HTML text or in a quoted attribute.
// Pure ES5; no PocketBase globals.

var MAP = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  "\"": "&quot;",
  "'": "&#39;",
  "`": "&#96;"
};

function esc(value) {
  if (value === null || value === undefined) {
    return "";
  }
  return String(value).replace(/[&<>"'`]/g, function (c) {
    return MAP[c];
  });
}

module.exports = { esc: esc };
