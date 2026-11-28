// Registers, names and removes the signed-in person's passkeys: asks the server for the
// challenge, lets the browser and the authenticator answer it, and posts the answer back, all
// through the JSON routes `AuthPages` does not own (`{api}/auth/passkeys/...`). The page is
// `AuthPages`' passkeys page; every call carries the session's CSRF token as `X-XSRF-TOKEN`,
// and a refusal shows one plain message. Nothing here is a check: the server holds the rules.
(() => {
  "use strict";
  const form = document.getElementById("passkey-add");
  const failure = document.getElementById("passkeys-error");
  if (!form || !failure) return;
  const base = form.getAttribute("data-base") || "";
  const button = form.querySelector("button");

  const show = (text) => {
    failure.textContent = text;
    failure.hidden = false;
  };
  const cookie = (name) => {
    for (const part of document.cookie.split(";")) {
      const at = part.indexOf("=");
      if (at > 0 && part.slice(0, at).trim() === name) {
        try {
          return decodeURIComponent(part.slice(at + 1).trim());
        } catch {
          return "";
        }
      }
    }
    return "";
  };
  const call = async (method, url, body) => {
    const response = await fetch(url, {
      method,
      credentials: "same-origin",
      headers: {
        "content-type": "application/json",
        accept: "application/json",
        "x-xsrf-token": cookie("XSRF-TOKEN"),
      },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    if (!response.ok) throw new Error("refused");
    return response.status === 204 ? {} : response.json().catch(() => ({}));
  };

  if (!window.PublicKeyCredential || !PublicKeyCredential.parseCreationOptionsFromJSON) {
    show("This browser can't use passkeys.");
    form.querySelectorAll("input, button").forEach((control) => (control.disabled = true));
    return;
  }

  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    failure.hidden = true;
    button.disabled = true;
    try {
      const options = await call("POST", base + "/register/options", {});
      const credential = await navigator.credentials.create({
        publicKey: PublicKeyCredential.parseCreationOptionsFromJSON(options.publicKey),
      });
      const name = form.elements.name.value.trim();
      await call("POST", base + "/register", { name: name || null, credential: credential.toJSON() });
      location.reload();
    } catch {
      show("The passkey could not be added. Try again, or use another device.");
      button.disabled = false;
    }
  });

  document.addEventListener("click", async (event) => {
    const remove = event.target instanceof Element ? event.target.closest("[data-passkey-remove]") : null;
    if (!remove) return;
    failure.hidden = true;
    remove.disabled = true;
    try {
      await call("DELETE", base + "/" + encodeURIComponent(remove.getAttribute("data-id") || ""));
      location.reload();
    } catch {
      show("The passkey could not be removed. Try again.");
      remove.disabled = false;
    }
  });
})();
