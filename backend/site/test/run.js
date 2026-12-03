"use strict";
// Runs every *.test.js in this directory:  node backend/site/test/run.js
// (`node test/*.js` would run only the first file; the glob is expanded by the shell.)
var fs = require("fs");
var path = require("path");
var h = require("./harness.js");

fs.readdirSync(__dirname).filter(function (f) { return /\.test\.js$/.test(f); }).sort().forEach(function (f) {
  require(path.join(__dirname, f));
});

h.results.failures.forEach(function (f) { console.error("FAIL " + f); });
console.log(h.results.passed + " passed, " + h.results.failed + " failed");
process.exit(h.results.failed === 0 ? 0 : 1);
