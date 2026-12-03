// The only script of the customer site. It adds the CSRF token (from <meta name="md-csrf">,
// filled in by the portal) to every htmx request. Nothing else.
(function () {
  "use strict";
  var meta = document.querySelector('meta[name="md-csrf"]');
  document.body.addEventListener("htmx:configRequest", function (evt) {
    var token = meta ? meta.getAttribute("content") : "";
    if (token) {
      evt.detail.headers["X-CSRF-Token"] = token;
    }
  });
})();
