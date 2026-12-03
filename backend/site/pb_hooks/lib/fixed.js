"use strict";
// The fixed statements of contract section 5. Not editable by the customer, shown in the
// page and returned by GET /api/md/coverage. Verbatim.

var RECORDED = [
  "Which server was contacted (its name and port).",
  "When the connection started and ended.",
  "How many bytes went each way."
];

var NOT_RECORDED = [
  "Nothing inside the connection: no page contents, messages, searches, passwords or form entries.",
  "Not the address of the page you opened, only the server's name.",
  "Nothing at all for a class whose capture switch is off."
];

var NOT_COVERED = [
  "Devices you have not pointed at your private proxy.",
  "A phone's traffic over mobile data; the proxy setting applies to Wi-Fi only.",
  "Apps and devices that ignore the proxy setting, such as many smart TVs and games consoles."
];

var STARTS_OFF = "Everything starts switched off. A new kind of connection is refused until you allow it.";
var NEVER_SOLD = "The hosted plan never sells your data.";

function coverage() {
  return {
    recorded: RECORDED.slice(),
    not_recorded: NOT_RECORDED.slice(),
    not_covered: NOT_COVERED.slice()
  };
}

module.exports = {
  RECORDED: RECORDED,
  NOT_RECORDED: NOT_RECORDED,
  NOT_COVERED: NOT_COVERED,
  STARTS_OFF: STARTS_OFF,
  NEVER_SOLD: NEVER_SOLD,
  coverage: coverage
};
