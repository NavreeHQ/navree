# Sessions, step-up, impersonation and other sign-ins

## Sessions

- A session is a refresh-token family. Access tokens carry `sid` (the
  session) and `auth_time` (last sign-in or step-up confirmation, Unix seconds).
- `GET /api/auth/sessions` -> `{data: [{id, ip, user_agent, device,
  last_used_at, authenticated_at, expires_at, current, impersonator_id,
  platform}]}`; `DELETE /api/auth/sessions/{id}` -> 204 (404 for unknown or
  someone else's). Access tokens of an ended session live until they expire.

## Step-up

- `#[recent_auth(minutes = N)]` (1..=10080): 403 `reauthentication_required`
  unless `auth_time` is at most N minutes old (impersonation sessions never
  pass).
- `POST /api/auth/confirm` `{password}` or `{code}` (TOTP) -> `{access_token,
  token_type, expires_in, auth_time}`; the session remembers it, refreshed
  tokens keep the new `auth_time`. Wrong password/code: 400 field error,
  counted by the login / two-factor throttles.
- With passkeys on: `POST /api/auth/confirm/options` `{}` -> `{publicKey}`
  (`userVerification: "required"`, 120 s, one use, this user and session);
  `POST /api/auth/confirm/passkey` `{credential}` answers like `/confirm`.
  Refused: 403 `confirmation_refused` (audited `auth.confirmation_refused`).

## Confirming one action

- `ConfirmAction::new("payments.approve").field("payment", id)
  .field("amount_paise", amount)`: its `digest()` covers the name and every
  field. The challenge is derived from it.
- The handler builds the action from its own record and calls
  `auth.confirm_action(&claims, &action, ConfirmProof::Passkey(credential),
  &meta)`; a confirmation of another amount, record, session or user, a
  replay, no UV or past 120 s is 403 `confirmation_refused`. Password and
  code proofs are accepted too (they prove the person, not the action).
  `confirm_action` approves that action only: it is not a step-up, the
  session's `authenticated_at` and `#[recent_auth]` stay as they were. Only
  `POST /api/auth/confirm` and `/confirm/passkey` step up.
- Challenge: `auth.confirmation_options(user_id, sid, &action)`, or a page's
  `confirm` ticket posted to `POST /api/auth/confirm/options {ticket}`.

## Tickets for results posted back

- `dyn navree::contracts::CallTickets` (registered by `AuthModule`):
  `issue(&TicketRequest::new(TicketHolder::of(principal), feature, "POST",
  path).binding(digest))` while the page is built (writes nothing);
  `redeem(&ticket, &TicketCheck::new(holder, feature).at("POST", path))` in
  the route the result goes to. Once only (cache `add`), 5 min by default,
  at most 1 h. Forged, expired, used, another session, feature or route:
  `TicketError`; `AuthError::from(e)` is 422 `invalid_ticket`.

## Native apps

- Passkey origins: web origins and `https://<rp_id>` (Apple apps) in
  `auth.passkeys.origins`; Android apps' `android:apk-key-hash:<b64url
  SHA-256>` there or derived from `auth.apps.android.<name>.fingerprints`.
  Compared exactly.
- `auth.apps` (`paths`, `exclude`, `apple.<name>{team_id, bundle_id}`,
  `android.<name>{package, fingerprints}`, each with `links` and
  `credentials`) serves `/.well-known/apple-app-site-association` and
  `/.well-known/assetlinks.json` (application/json, no redirect, 404 when
  not configured).
- Sign-in hand-over (feature `session`; an app of `auth.apps` with
  `callback`, an https universal link or App Link; `custom_scheme = true`
  for a scheme, which never reuses a browser's sign-in): the app opens the
  system's sign-in session at `GET /auth/app/sign-in?platform=apple|android|windows
  &app=<bundle id|package|Windows id>&code_challenge=<b64url SHA-256(verifier)>
  &code_challenge_method=S256&state=..`; after the sign-in pages (`next` =
  `/auth/app/finish?attempt=<random>`; a sign-in page of your own keeps the
  whole `next`) the browser is sent to `<callback>?code=..&state=..`
  (60 s, one use); the app posts `{platform, app, code, code_verifier}` to
  `POST /api/auth/app/exchange` with `X-XSRF-TOKEN` -> 200 user and its own
  session cookie. Wrong verifier, another app, used, expired, no S256
  challenge, unknown app or callback: 400 `invalid_hand_over`. The browser
  is signed out after unless it was signed in before or
  `auth.apps.keep_browser_signed_in`.
  - Only a sign-in that came back with the hand-over's own `attempt` is
    handed over: a sign-in made in that browser for anything else while the
    hand-over waits ends it with 400 `invalid_hand_over`. Opening
    `GET /auth/app/sign-in` signs nobody out.
  - A browser already signed in when the hand-over began gets the
    framework's own page ("<app> wants to sign in as <person>", Continue or
    Cancel), answered with `POST /auth/app/confirm` (session CSRF token plus a
    one-time value); Cancel sends the callback `error=access_denied&state=..`.
    For a custom-scheme app the page says "sign in again": Continue signs the
    browser out first.
  - An app whose callback is not `https` (`custom_scheme`, every Windows
    app) gets no code without the person's word: whoever holds the scheme
    can start a hand-over itself, with a challenge of its own. After the
    sign-in, `/auth/app/finish` answers 200 with the page ("The Windows app
    <id> wants to sign in as <person> ... Continue only if you opened <id>
    yourself"); the code leaves on Continue (`POST /auth/app/confirm`), for
    the sign-in the page was shown for and no other. A test that drives
    such a hand-over posts that form before it expects the callback.
  - The app's session keeps the sign-in time of the browser session the code
    came from (`#[recent_auth]` sees it). After a sign-in made for the
    hand-over it ends as a "remember me" sign-in made then would; after a
    confirmed browser it ends when that browser session was due to end as the
    hand-over finished (at the latest as a "remember me" one would; signing
    the browser out later doesn't end it), and the code is refused once that
    browser session has ended. The exchange asks the sign-in policies as
    `SignInMethod::AppHandOver { platform, app }` (single sign-on lets it
    through); a code issued before an upgrade is refused.
  - With an `https` `app.url`, an `https` callback on another host fails the
    boot; the callback's scheme is read in any case (`HTTPS://` is https).
    `auth.apps.callback_page = true` (off by default) has the site answer
    `GET` on each https callback's path with an empty `no-store`,
    `no-referrer` page, for a browser the system did not hand to the app;
    leave it off when the app serves that path itself.
  - A Windows app: `[auth.apps.windows.<name>]` with `package_family_name`
    (a packaged build's id) and/or `app_id` (an unpackaged build's), and a
    required `callback` on the app's own scheme, written as it is sent
    (`com.example.orders:/signed-in`: lower-case scheme of 2 to 39
    characters, no user, query or fragment; never `https`, `http`, loopback
    or a scheme a browser or Windows opens itself). `platform=windows`, `app`
    = the build's id (a package family name in any case of its letters, an
    `app_id` to the letter); a code works for the id that started it, and
    policies and the audit trail get the id as the settings write it. Always treated
    as a custom-scheme app: the browser's own sign-in is never handed over.
    No association file, no passkey origin.
  - Only the browser's own navigation finishes a hand-over: `GET
    /auth/app/finish` asked by a script's `fetch`, the toolkit's runtime, a
    native client, a prefetch or a frame changes nothing and answers 403.
    `AuthPages` sends the browser there itself; a sign-in page of your own
    that posts by script must `location.assign(next)`, never fetch it.
- A platform sign-in in the app answering `two_factor_required` (navree-social's
  native session route): finish on `GET /sign-in/two-factor?next=..` inside
  the app, or `POST /api/auth/session/2fa/verify {code}`.
- With the facade's `auth` and `notify`: push devices end with their
  session (sign-out, `DELETE /sessions/{id}`, logout all at once; revoked or
  expired sessions before the next push, `AuthLiveSessions`).

## Impersonation

```toml
[auth.impersonation]
enabled = true            # needs AccessModule
ttl_secs = 3600           # fixed, refreshing doesn't extend it
permission = "users.impersonate"
```

- `POST /api/auth/impersonate/{user}` `{reason}` -> the user + tokens +
  `impersonator_id`. Token: `act: {sub: <admin>}`, no `auth_time`.
- Refused: yourself, platform admins, users holding the permission, nested.
- `Actor { user_id, impersonator_id }`, `actor.real_user_id()`.
- Audit: every entry of the session has `impersonator_id`
  (`GET /api/audit?impersonator_id=`); `auth.impersonation_started` (reason)
  and `auth.impersonation_ended`.
- Built-in routes refusing it: `PATCH /me`, `PATCH /me/password`, `2fa/*`
  (not verify), `confirm`, `DELETE /sessions/{id}`, `impersonate`, passkey
  registration and removal.
- `DELETE /api/auth/impersonate` ends it (400 when not impersonating).

## Passwordless

- Magic links: `POST /api/auth/magic-link {email}` -> 202 always; mail links
  `{auth.magic_link.url}?token=..`; `POST /api/auth/magic-link/verify
  {token}` -> login response (or 2FA challenge). Single use, 15 minutes.
  Signing in this way marks an unverified address verified and ends nothing:
  an account someone else registered with the address keeps their password
  and sessions (until a password reset), their passkeys, connected providers
  and app tokens (until each is removed), and their two-factor, which stops
  the owner at every sign-in until an administrator clears it.
- Codes: `POST /api/auth/otp {email}`, `POST /api/auth/otp/verify {email,
  code}`; 6 digits, 10 minutes, burned after `auth.otp.max_attempts` (5),
  counted by the login throttle.
- Passkeys (`auth.passkeys.{enabled, rp_id, origins}`): register options ->
  `navigator.credentials.create` -> `/passkeys/register {name, credential}`;
  login options `{email?}` -> `navigator.credentials.get` ->
  `/passkeys/login {credential}`. ES256 and Ed25519, `attestation: "none"`.
  A user-verifying passkey skips the TOTP challenge.
- Tests: `navree::auth::testing::VirtualAuthenticator::new(rp_id, origin)`;
  `.create(&options["publicKey"])`, `.get(&options["publicKey"])`.

## Browser sign-in (sessions on the cookie)

Features `session` and `ui` of the facade, with `SessionModule` in the app. A
browser signs in through the same steps as a token client (the sign-in
policies, the login and two-factor throttles, two-factor authentication, the
audit trail), but it gets a server-side session bound to its navree-session
session, never a token. Signing in gives the session a new id and CSRF token;
signing out, ending the session from another device (`DELETE
/auth/sessions/{id}`), changing or resetting the password and offboarding end
it on the server at once, for a copied cookie too. `SessionStrategy` reads the
user back on every request (`AuthVia::Session`, the same `AccessClaims` as a
token, so `.authenticated()`, `#[recent_auth]` and `#[not_while_impersonating]`
hold for both).

- `AuthService::sign_in_session(&session, email, password, remember, &meta)`
  answers `SessionSignIn::SignedIn(user)` or `TwoFactorRequired` (the session
  keeps the challenge); `verify_two_factor_session` finishes it.
  `login_with_magic_link_session`, `login_with_code_session` and
  `login_with_passkey_session` are the same for a mailed link, a mailed code
  and a passkey; `sign_in_to_session` is the hook for flows of your own.
  `sign_out_session`, `change_password_session`, `confirm_session`,
  `session_user` and `two_factor_setup_required` complete them.
- `AuthPages::new().app_name("..")` (feature `ui`) is the pages: `/sign-in`,
  `/sign-in/two-factor`, `/forgot-password`, `/reset-password`, `POST
  /sign-out`, the setup page `/account/two-factor` and, when on,
  `/sign-in/link`, `/sign-in/code` and `/sign-in/passkey`, and, with passkeys on,
  `/account/passkeys`, where a signed-in person adds, names and removes their
  passkeys through the JSON routes under `/api/auth/passkeys` (not while
  impersonating). A user whom a
  `TwoFactorPolicy` requires to set two-factor up reaches the setup routes and
  signing out only (403 `two_factor_required` on a route that needs a sign-in;
  a `#[public]` route and the toolkit's files are served to them as to a guest);
  the pages send them to the setup page after signing in.
- In a Navree Native app the sign-in page starts the system's own sheet where
  the client says it can and the site is set up for it: the passkey link
  carries the `passkey` device call (the client lists `passkey` and
  `passkey_options`, which an Android build of 1.5.0 or earlier does not;
  `auth.passkeys` is on; an app of its family under `auth.apps` has
  `credentials`; for an Apple app `https://<rp_id>` is among
  `auth.passkeys.origins`), and a button stands for Sign in with Apple or with
  Google (the client lists `platform_sign_in`; navree-social with its
  `session` feature takes that provider from an app). The passkey call's routes
  are `POST /sign-in/passkey/native/options` and `POST
  /sign-in/passkey/native`: the result needs the ticket the page sealed for
  the session (422 `invalid_ticket` otherwise, and once), the assertion must
  answer the challenge that session asked for, and it is then checked by the
  code `login_with_passkey_session` runs. That challenge is kept with a mark
  of its session: `POST /sign-in/passkey/verify` and `POST
  /api/auth/passkeys/login` name no session and refuse an assertion over it
  (their own challenges belong to no session, as before), and a sign-in by
  another way forgets one left waiting. A module of your own adds a provider's sheet
  with `ProviderSheets`. The sign-in page is a screen of the app only where it
  gives it a call; every other native client gets it in its web view, as
  before, and so are the other pages. An app whose build opens `/sign-in` in
  the system's sign-in session never asks for the page and is offered no call.
- What the pages say and show, as typed options (no markup, no CSS):
  `words(AuthWords::new().sign_in(title, lead).email_label("Work email"))`
  gives each page's title and the line under it and the fields' labels (the
  pages' own English by default; text, escaped); `form_style(AuthForm::Plain)`
  draws the form with no card (the line under the title as quiet text);
  `app_name_line(false)` drops the line with the app's name over the title
  (the panel keeps the name); `links_as(ButtonVariant::Ghost)` draws the
  links under a form as full-width buttons to the same places;
  `layout(|l| l.aside_end().aside_inset().aside_inverse().brand(..))` hands
  every page's `AuthLayout` to a function of yours; `setup_sign_out()` puts a
  Sign out button on the set-up page that posts to `POST /sign-out` with the
  session's token. None of them changes a route, a check or an answer, and
  an app that uses none of them gets the pages it always got.
- `POST /api/auth/session/login`, `/session/2fa/verify`,
  `/session/magic-link/verify` and `/session/otp/verify` are the JSON routes of
  a single-page app on the cookie (no token; the `X-XSRF-TOKEN` header).
  `POST /api/auth/logout` signs a browser out, `GET /api/auth/me` reads the user.
- Impersonation in the browser: `POST /api/auth/impersonate/{user}` from a
  signed-in browser calls `impersonate_session` (the session becomes the
  user's, with `act` and no `auth_time`, ending after
  `auth.impersonation.ttl_secs`); `DELETE /api/auth/impersonate` or `POST
  /impersonate/stop` calls `stop_impersonating_session` and the browser is the
  administrator again. Signing out while impersonating ends both sign-ins.
- Settings: `session.secure`, `session.host_prefix` (cookie `__Host-navree_session`),
  `auth.session.lifetime_hours`, `auth.session.remember_days`,
  `auth.password_reset.url`.

## Platform administrators

```toml
[auth.platform]
enabled = true
roles = ["platform-admin"]   # navree-access roles
```

`POST /api/auth/platform/login` -> always a challenge (403
`two_factor_required` without 2FA); `POST /api/auth/platform/2fa/verify` ->
tokens of type `platform` (8-hour sessions, own throttle, role re-checked at
refresh). Guard routes with `PlatformAdmin(user)` or `platform_session()`.

## Trusted token exchange

```toml
[auth.trusted_issuers.legacy]
issuer = "https://legacy.example.com"
jwks_url = "https://legacy.example.com/.well-known/jwks.json"  # or public_key (PEM or JWK)
audience = "navree-app"
enabled = true
```

`POST /api/auth/exchange {token}`: RS256/ES256/EdDSA, `aud`, `exp`/`iat`
(lifetime <= 300 s), single-use `jti`, `email` of a registered user. Every
refusal is 401 "Invalid token"; the reason is in `auth.token_exchange_failed`.
