"use strict";
// What the site itself stores: the preferences (one row) and the device names.
// Uses the PocketBase globals $app and Record, only inside functions, so the module loads
// under node too (the tests replace it with a fake).
//
// Collections are created by pb_migrations/1794960000_create_site_collections.js with every
// API rule locked (superuser only): these hooks are the only way in.

var DEFAULT_PREFS = { display_name: "", default_device: "", notify_new_class: true };

function prefsRecord() {
  var rows = $app.findRecordsByFilter("preferences", "id != ''", "id", 1, 0);
  return rows.length > 0 ? rows[0] : null;
}

function recordToPrefs(r) {
  return {
    display_name: r.getString("display_name"),
    default_device: r.getString("default_device"),
    notify_new_class: r.getBool("notify_new_class")
  };
}

function getPreferences() {
  var r = prefsRecord();
  if (r === null) {
    return { display_name: DEFAULT_PREFS.display_name, default_device: DEFAULT_PREFS.default_device, notify_new_class: DEFAULT_PREFS.notify_new_class };
  }
  return recordToPrefs(r);
}

// `p` is a complete, validated preferences object. Returns the stored object.
function setPreferences(p) {
  var r = prefsRecord();
  if (r === null) {
    r = new Record($app.findCollectionByNameOrId("preferences"));
  }
  r.set("display_name", p.display_name);
  r.set("default_device", p.default_device);
  r.set("notify_new_class", p.notify_new_class);
  $app.save(r);
  return recordToPrefs(r);
}

function recordToDevice(r) {
  return { id: r.id, name: r.getString("name"), kind: r.getString("kind"), added_at: r.getString("added_at") };
}

function listDevices() {
  var rows = $app.findRecordsByFilter("devices", "id != ''", "added_at,id", 100, 0);
  var out = [];
  for (var i = 0; i < rows.length; i++) {
    out.push(recordToDevice(rows[i]));
  }
  return out;
}

function countDevices() {
  return $app.countRecords("devices");
}

// `d` is { name, kind }, validated. Returns the created device.
function createDevice(d) {
  var r = new Record($app.findCollectionByNameOrId("devices"));
  r.set("name", d.name);
  r.set("kind", d.kind);
  r.set("added_at", new Date().toISOString());
  $app.save(r);
  return recordToDevice(r);
}

// True when a device was deleted, false when the id is unknown.
function deleteDevice(id) {
  var rows = $app.findRecordsByFilter("devices", "id = {:id}", "", 1, 0, { id: id });
  if (rows.length === 0) {
    return false;
  }
  $app.delete(rows[0]);
  return true;
}

module.exports = {
  getPreferences: getPreferences,
  setPreferences: setPreferences,
  listDevices: listDevices,
  countDevices: countDevices,
  createDevice: createDevice,
  deleteDevice: deleteDevice
};
