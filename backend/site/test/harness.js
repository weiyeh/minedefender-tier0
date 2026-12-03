"use strict";
// Minimal test harness (plain assert, no npm). Defines the PocketBase global __hooks so the
// lib modules load under node.
var path = require("path");
var assert = require("assert");

global.__hooks = path.join(__dirname, "..", "pb_hooks");

var results = { passed: 0, failed: 0, failures: [] };

function test(name, fn) {
  try {
    fn();
    results.passed++;
  } catch (e) {
    results.failed++;
    results.failures.push(name + ": " + (e && e.message ? e.message : e));
  }
}

function lib(name) {
  return require(path.join(__hooks, "lib", name + ".js"));
}

module.exports = { test: test, assert: assert, lib: lib, results: results };
