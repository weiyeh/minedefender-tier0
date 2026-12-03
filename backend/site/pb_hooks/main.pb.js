/// <reference path="../pb_data/types.d.ts" />
// MineDefender customer site: route table. Thin on purpose.
//
// A PocketBase handler runs in an isolated scope: variables declared outside it are not
// visible inside, so every handler below is a self-contained literal that `require`s
// lib/adapter.js (the shared code) itself. Do not turn this list into a loop over a shared
// variable: it would silently stop working.
//
// 1. routerUse is the global authentication middleware: X-MD-Site-Token on everything except
//    GET /api/health. It also covers PocketBase's own routes (/_/, /api/collections/...).
// 2. The routes of contract section 4. Registering the catch-all `GET /{path...}` means
//    PocketBase's built-in pb_public static route is NOT added (it is only added when that
//    exact pattern is free), so pb_public is served only through GET /assets/{file}.

routerUse((e) => {
  return require(`${__hooks}/lib/adapter.js`).guard(e)
})

routerAdd("GET", "/{$}", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("page.index", e)
})

routerAdd("GET", "/assets/{file}", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("page.asset", e)
})

routerAdd("GET", "/api/md/status", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.status", e)
})

routerAdd("GET", "/api/md/switchboard", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.switchboard.get", e)
})

routerAdd("PUT", "/api/md/switchboard/{class}", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.switchboard.put", e)
})

routerAdd("GET", "/api/md/notices", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.notices.get", e)
})

routerAdd("POST", "/api/md/notices/{id}/{action}", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.notices.act", e)
})

routerAdd("GET", "/api/md/activity", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.activity.get", e)
})

routerAdd("POST", "/api/md/activity/{seq}/undo", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.activity.undo", e)
})

routerAdd("GET", "/api/md/tracker", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.tracker", e)
})

routerAdd("GET", "/api/md/coverage", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.coverage", e)
})

routerAdd("GET", "/api/md/preferences", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.prefs.get", e)
})

routerAdd("PUT", "/api/md/preferences", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.prefs.put", e)
})

routerAdd("GET", "/api/md/devices", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.devices.list", e)
})

routerAdd("POST", "/api/md/devices", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.devices.create", e)
})

routerAdd("DELETE", "/api/md/devices/{id}", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.devices.delete", e)
})

routerAdd("GET", "/api/md/export", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("api.export", e)
})

routerAdd("GET", "/ui/status", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.status", e)
})

routerAdd("GET", "/ui/notices", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.notices.get", e)
})

routerAdd("POST", "/ui/notices/{id}/{action}", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.notices.act", e)
})

routerAdd("GET", "/ui/switchboard", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.switchboard.get", e)
})

routerAdd("PUT", "/ui/switchboard/{class}", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.switchboard.put", e)
})

routerAdd("GET", "/ui/activity", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.activity.get", e)
})

routerAdd("POST", "/ui/activity/{seq}/undo", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.activity.undo", e)
})

routerAdd("GET", "/ui/tracker", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.tracker", e)
})

routerAdd("GET", "/ui/devices", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.devices.get", e)
})

routerAdd("POST", "/ui/devices", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.devices.create", e)
})

routerAdd("DELETE", "/ui/devices/{id}", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.devices.delete", e)
})

routerAdd("GET", "/ui/preferences", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.preferences.get", e)
})

routerAdd("PUT", "/ui/preferences", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("ui.preferences.put", e)
})

routerAdd("GET", "/{path...}", (e) => {
  return require(`${__hooks}/lib/adapter.js`).handle("page.notfound", e)
})
