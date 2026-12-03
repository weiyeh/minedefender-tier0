/// <reference path="../pb_data/types.d.ts" />
// Creates the two collections the customer site owns. Every API rule is null (locked:
// superuser only), so the raw collections API answers nothing useful even if it were
// reached; the hooks (pb_hooks/lib/store.js) are the only way in, through $app.
//
//   preferences  one row: display_name, default_device, notify_new_class
//   devices      one row per device the customer lists: name, kind, added_at
//
// Values are validated by pb_hooks/lib/validate.js before they are stored; the field limits
// here are a second fence. added_at is an RFC 3339 string written by the hook.
migrate((app) => {
  const preferences = new Collection({
    type: "base",
    name: "preferences",
    listRule: null,
    viewRule: null,
    createRule: null,
    updateRule: null,
    deleteRule: null,
    fields: [
      { type: "text", name: "display_name", max: 64 },
      { type: "text", name: "default_device", max: 16 },
      { type: "bool", name: "notify_new_class" },
    ],
  })
  app.save(preferences)

  const devices = new Collection({
    type: "base",
    name: "devices",
    listRule: null,
    viewRule: null,
    createRule: null,
    updateRule: null,
    deleteRule: null,
    fields: [
      { type: "text", name: "name", required: true, max: 64 },
      { type: "text", name: "kind", required: true, max: 16 },
      { type: "text", name: "added_at", required: true, max: 40 },
    ],
  })
  app.save(devices)
}, (app) => {
  app.delete(app.findCollectionByNameOrId("devices"))
  app.delete(app.findCollectionByNameOrId("preferences"))
})
