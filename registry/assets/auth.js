// The pages of accounts of the Rythme packages: passkeys (WebAuthn) and a button that
// shows a password as it is typed. No build step, no library. Everything here is an
// extra: without this script the forms still work, with passwords.
(function () {
  "use strict";

  // Show / hide a password.
  document.querySelectorAll("button[data-reveal]").forEach(function (button) {
    var field = document.getElementById(button.getAttribute("data-reveal"));
    if (!field) return;
    button.hidden = false;
    button.addEventListener("click", function () {
      var show = field.type === "password";
      field.type = show ? "text" : "password";
      button.setAttribute("aria-pressed", String(show));
      button.textContent = button.getAttribute(show ? "data-hide" : "data-show");
      field.focus();
    });
  });

  if (!window.PublicKeyCredential || !navigator.credentials) return;

  var main = document.querySelector("main") || document.body;
  function message(name) {
    return main.getAttribute("data-msg-" + name) || "";
  }

  // Passkeys work here: show what needs them, hide what says they do not.
  document.querySelectorAll("[data-passkey-only], [data-passkey-login], [data-passkey-signup]").forEach(function (el) {
    el.hidden = false;
  });
  document.querySelectorAll("[data-passkey-missing]").forEach(function (el) {
    el.hidden = true;
  });

  // Base64url, as the server speaks it.
  function encode(buffer) {
    var bytes = new Uint8Array(buffer);
    var text = "";
    for (var i = 0; i < bytes.length; i++) text += String.fromCharCode(bytes[i]);
    return btoa(text).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  }
  function decode(text) {
    var base64 = text.replace(/-/g, "+").replace(/_/g, "/");
    while (base64.length % 4) base64 += "=";
    var raw = atob(base64);
    var bytes = new Uint8Array(raw.length);
    for (var i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
    return bytes.buffer;
  }

  function post(url, body) {
    return fetch(url, {
      method: "POST",
      credentials: "same-origin",
      headers: { "content-type": "application/json", accept: "application/json" },
      body: JSON.stringify(body || {}),
    }).then(function (response) {
      return response
        .json()
        .catch(function () {
          return {};
        })
        .then(function (data) {
          if (!response.ok) {
            var error = new Error(data.error || message("failed"));
            error.data = data;
            throw error;
          }
          return data;
        });
    });
  }

  function statusOf(el) {
    var box = el.closest("form, div, section");
    return (box && box.querySelector("[data-passkey-status]")) || document.querySelector("[data-passkey-status]");
  }
  function say(el, text, bad) {
    var status = statusOf(el);
    if (!status) return;
    status.textContent = text;
    status.hidden = !text;
    status.classList.toggle("passkey-status--bad", !!bad);
  }
  // What went wrong, in words: a cancelled ceremony is not an error.
  function failure(el, error) {
    if (error && error.name === "AbortError") return;
    if (error && error.name === "NotAllowedError") {
      say(el, message("cancelled"), false);
      return;
    }
    say(el, (error && error.message) || message("failed"), true);
  }

  // The answer of an authenticator, as JSON.
  function credentialJSON(credential) {
    var r = credential.response;
    var out = { id: credential.id, rawId: encode(credential.rawId), type: credential.type, response: { clientDataJSON: encode(r.clientDataJSON) } };
    if (r.attestationObject) {
      out.response.attestationObject = encode(r.attestationObject);
      out.response.transports = typeof r.getTransports === "function" ? r.getTransports() : [];
    } else {
      out.response.authenticatorData = encode(r.authenticatorData);
      out.response.signature = encode(r.signature);
      out.response.userHandle = r.userHandle ? encode(r.userHandle) : null;
    }
    return out;
  }

  function creationOptions(o) {
    return {
      challenge: decode(o.challenge),
      rp: o.rp,
      user: { id: decode(o.user.id), name: o.user.name, displayName: o.user.displayName },
      pubKeyCredParams: o.pubKeyCredParams,
      timeout: o.timeout,
      attestation: o.attestation,
      authenticatorSelection: o.authenticatorSelection,
      excludeCredentials: (o.excludeCredentials || []).map(function (c) {
        return { type: c.type, id: decode(c.id), transports: c.transports };
      }),
      hints: o.hints,
    };
  }

  function requestOptions(o) {
    return { challenge: decode(o.challenge), rpId: o.rpId, timeout: o.timeout, userVerification: o.userVerification, allowCredentials: [] };
  }

  function nextValue() {
    var next = document.querySelector("input[name=next]");
    return next ? next.value : "";
  }

  // ----- logging in -----
  var loginButton = document.querySelector("[data-passkey-login]");
  if (loginButton) {
    var conditional = null;

    // Starts a login; its controller aborts it.
    var login = function (mediation) {
      var controller = new AbortController();
      var options = null;
      post(loginButton.getAttribute("data-options"))
        .then(function (o) {
          options = o;
          var request = { publicKey: requestOptions(o), signal: controller.signal };
          if (mediation) request.mediation = mediation;
          return navigator.credentials.get(request);
        })
        .then(function (credential) {
          if (!credential) return null;
          say(loginButton, message("wait"), false);
          return post(loginButton.getAttribute("data-verify"), { credential: credentialJSON(credential), next: nextValue() }).catch(function (error) {
            // A passkey the site no longer knows: the password manager may forget it.
            var unknown = error.data && error.data.unknownCredential;
            if (unknown && typeof PublicKeyCredential.signalUnknownCredential === "function") {
              PublicKeyCredential.signalUnknownCredential({ rpId: options.rpId, credentialId: unknown }).catch(function () {});
            }
            throw error;
          });
        })
        .then(function (result) {
          if (result && result.redirect) location.assign(result.redirect);
        })
        .catch(function (error) {
          // The autofill waits in the background: when it gives up (no passkey here,
          // or the button took over), it has nothing to say.
          if (mediation === "conditional" && (!error || error.name === "NotAllowedError" || error.name === "AbortError")) return;
          failure(loginButton, error);
        })
        .finally(function () {
          if (conditional === controller) conditional = null;
        });
      return controller;
    };

    loginButton.addEventListener("click", function () {
      // The autofill request waits in the background: it gives way to this one.
      if (conditional) conditional.abort();
      conditional = null;
      say(loginButton, "", false);
      login();
    });

    // Passkeys offered in the autofill of the e-mail field, where browsers can.
    if (typeof PublicKeyCredential.isConditionalMediationAvailable === "function") {
      PublicKeyCredential.isConditionalMediationAvailable().then(function (available) {
        if (available) conditional = login("conditional");
      });
    }
  }

  // ----- adding a passkey to the account -----
  var register = document.querySelector("form[data-passkey-register]");
  if (register) {
    register.addEventListener("submit", function (event) {
      event.preventDefault();
      var button = register.querySelector("button[type=submit]");
      var name = register.querySelector("input[name=name]");
      button.disabled = true;
      say(register, message("wait"), false);
      post(register.getAttribute("data-options"))
        .then(function (options) {
          return navigator.credentials.create({ publicKey: creationOptions(options) });
        })
        .then(function (credential) {
          return post(register.getAttribute("data-verify"), { credential: credentialJSON(credential), name: name ? name.value : "" });
        })
        .then(function (result) {
          if (result.redirect) location.assign(result.redirect);
        })
        .catch(function (error) {
          failure(register, error);
        })
        .finally(function () {
          button.disabled = false;
        });
    });
  }

  // ----- creating an account with a passkey -----
  var signupButton = document.querySelector("[data-passkey-signup]");
  if (signupButton) {
    signupButton.addEventListener("click", function () {
      var form = signupButton.closest("form");
      var name = form.querySelector("input[name=name]");
      var email = form.querySelector("input[name=email]");
      if (!name.reportValidity() || !email.reportValidity()) return;
      signupButton.disabled = true;
      say(signupButton, message("wait"), false);
      post(signupButton.getAttribute("data-options"), { name: name.value, email: email.value })
        .then(function (options) {
          return navigator.credentials.create({ publicKey: creationOptions(options) });
        })
        .then(function (credential) {
          return post(signupButton.getAttribute("data-verify"), { credential: credentialJSON(credential) });
        })
        .then(function (result) {
          if (result.redirect) location.assign(result.redirect);
        })
        .catch(function (error) {
          failure(signupButton, error);
        })
        .finally(function () {
          signupButton.disabled = false;
        });
    });
  }

  // ----- telling the password manager what the account still has (Signal API) -----
  var signal = document.querySelector("[data-passkey-signal][data-user-id]");
  if (signal) {
    var rpId = signal.getAttribute("data-rp-id");
    var userId = signal.getAttribute("data-user-id");
    if (typeof PublicKeyCredential.signalAllAcceptedCredentials === "function") {
      var ids = signal.getAttribute("data-credentials");
      PublicKeyCredential.signalAllAcceptedCredentials({ rpId: rpId, userId: userId, allAcceptedCredentialIds: ids ? ids.split(",") : [] }).catch(function () {});
    }
    if (typeof PublicKeyCredential.signalCurrentUserDetails === "function") {
      PublicKeyCredential.signalCurrentUserDetails({
        rpId: rpId,
        userId: userId,
        name: signal.getAttribute("data-name"),
        displayName: signal.getAttribute("data-display-name"),
      }).catch(function () {});
    }
  }
})();
