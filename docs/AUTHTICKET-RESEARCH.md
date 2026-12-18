# Fortnite AuthTicket / Game Session Token Research

Research for Voyage (Rust server) on how open-source Fortnite private-server projects solve the
`No AuthTicket registered for login request: UniqueId:[INVALID]` problem.

- **Date:** 2026-12-18
- **Target:** real Fortnite 28.30 client joining a Rust-hosted game server
- **Method:** cloned and grepped 20+ public repos, pulled raw sources, read public Fortnite client logs,
  decoded the JWTs found in them.

Evidence markers used below: **[Verified]** = read directly in source/logs, **[Inferred]** = follows
from evidence but was not directly observed, **[Unknown]** = no public evidence found.

---

## 1. TL;DR

1. The client puts **two different JWTs** in the connect URL when it travels to a game server:
   - `AuthTicket` — an **EG1 OAuth token** (the server logs it as `TicketType[EG1Token]`).
   - `UserSessionIdToken` — the **GameSessionToken** JWT, minted by
     `POST /fortnite/api/gamesession/{v}/account/{accountId}/token/{sessionId}`.
2. The game server's online subsystem resolves the player's `UniqueId` from those tokens and
   registers the AuthTicket against the game session. When it cannot resolve them you get
   `UniqueId:[INVALID]` and `No AuthTicket registered for login request`, and the join fails.
3. **No public backend implements the `gamesession` endpoint.** 20+ projects checked (LawinServer,
   Reload, Reboot, NeoServer, Embeddium, Neonite, Neodyme, Versa, blessedNite, GhostBackend, Core,
   Nova, Erbium, ...). They only implement the matchmaking session endpoints and return a static or
   random connection key.
4. The working gameservers solve it on the **server binary side**, not the backend side. Core
   (PongooDev) is the clearest public example: it hooks `AFortGameSession::ValidatePlayer` to always
   return `ValidatedPlayer` and hooks `UNetConnection::SendChallengeControlMessage` to force the
   challenge response code to `1`.
5. For Voyage: implement the GameSessionToken endpoint in Rust with the exact claim shape below,
   keep AuthTicket/UserSessionIdToken as validatable JWTs, serve the matchmaking session endpoints
   consistently, and if the engine still rejects the ticket, apply Core's two hooks (or the
   equivalent) on the game-server side.

---

## 2. The failing symptom, in real logs

Public Fortnite client logs (from Epic's own forum attachments) contain the exact warning:

Failed attempt (no `AuthTicket` / `UserSessionIdToken` in the login URL yet):

```
LogOnlineGame: Client adding GameAccountId/AuthTicket for local player to login url.
  FortGameOptions=[ASID={9B44B1F4-4B6E-31DB-646B-4F802AF49B5C}?Platform=WIN?AnalyticsPlat=Windows?bIsFirstServerJoin=1]
LogOnlineGame: Server received AuthTicket from client for player: UniqueId:[INVALID] Platform=[WIN] Analytics=[Windows]
LogOnlineGame: Warning: No AuthTicket registered for login request: UniqueId:[INVALID]
```

Successful attempt (same client later, tokens present):

```
LogOnlineGame: Client adding GameAccountId/AuthTicket for local player to login url.
  FortGameOptions=[UserSessionIdToken=<EdDSA JWT>?ASID={...}?Platform=WIN?AnalyticsPlat=Windows?bIsFirstServerJoin=1]
LogOnlineGame: Server received AuthTicket from client for player: UniqueId:[MCP:7205bac380af4510b72188891085413c] Platform=[WIN] Analytics=[Windows]
LogOnlineGame: Registering AuthTicket for player with session: UniqueId:[MCP:7205bac380af4510b72188891085413c] TicketType[EG1Token]
```

Later travels show both parameters:

```
FortGameOptions=[AuthTicket=<Redacted>?UserSessionIdToken=<EdDSA JWT>?ASID={...}?Platform=WIN?...]
```

Source log: <https://assets-unreal2-epic-prod-us2.s3.dualstack.us-east-1.amazonaws.com/original/4X/2/e/5/2e5fad0b7a32888c35c6fe03833aae2588af00be.log>
(linked from the UE issue "Major - Join In Progress Has Multiple Issues").

**Reading [Verified]:**

- `UniqueId:[INVALID]` means the online subsystem could not derive an account identity from the tokens.
- `AuthTicket` is classified as `EG1Token` when it is accepted, i.e. it is expected to be an
  `eg1~`-style OAuth JWT, not an opaque blob.
- The warning also occurs transiently at client startup on *real* Epic servers, before the OAuth login
  has completed. It is only fatal when it persists on the actual match join.
- `UserSessionIdToken` and `AuthTicket` are separate URL options with separate sources.

---

## 3. The client join sequence

From the real client log (state graph) and the HTTP requests logged around it **[Verified]**:

```
FindSession              GET  /fortnite/api/matchmaking/session/{sessionId}
QuerySessionEncryptionKey GET /fortnite/api/game/v2/matchmaking/account/{accountId}/session/{sessionId}
QueryUserSessionIdTokens  POST /fortnite/api/gamesession/{v}/account/{accountId}/token/{sessionId}
ConnectToReservationBeacon  (log: "Going into new session provided by MMS, no reservation needed.")
RefreshAuthToken
JoinSession              POST /fortnite/api/matchmaking/session/{sessionId}/join?accountId=...&sessionKey=...
DownloadContent
TravelToSession          -> connect URL with Name/GameAccountId/AuthTicket/UserSessionIdToken/...
```

Concrete logged URLs:

```
GET  https://<mcp>/fortnite/api/matchmaking/session/5307088e4bf941fa872e918de78cbf84
POST https://<mcp>/fortnite/api/matchmaking/session/5307088e4bf941fa872e918de78cbf84/join?accountId=7205bac380af4510b72188891085413c&sessionKey=3E543FF1157D4D1BA31CD0007E119C8D
```

The `gamesession` call is the only one whose URL is not printed in the log (only the state node name
`QueryUserSessionIdTokens` is). Its path comes from the community endpoint documentation in §4.

---

## 4. The GameSessionToken

### 4.1 Endpoint [Verified from docs, not implemented in any public backend]

Documented in the FortniteEndpointsDocumentation "APIs found" discussion (v24.10, March 2023):

```
POST https://<HOST>/fortnite/api/gamesession/v1/account/:accountId/token/:sessionId
```

Response:

```json
{ "token": "<JWT>" }
```

Source: <https://github.com/LeleDerGrasshalmi/FortniteEndpointsDocumentation/discussions/59>

The brief for this task reports `v2` for the 28.30 client. I found no public capture of the exact
version string for 28.30. **Serve `v1` and `v2` (and log which one the client hits).**

### 4.2 JWT shape

Header (both the 24.10 capture and the 34.x real log):

```json
{ "kid": "0eb842bf-ddd7-45e2-9e69-d17ca7e5218b", "typ": "JWT", "alg": "EdDSA" }
```

Payload, v24.10 capture (screenshot decoded):

```json
{
  "iss": "fnmcp",
  "env": "prod-live",
  "tokenType": "gameSession",
  "exp": 1680124534,
  "nonce": "",
  "iat": 1680106534,
  "account": { "idp": "epicgames", "id": "<accountId>", "plf": "other" },
  "gameSession": { "dsIp": "18.156.252.22", "id": "<sessionId>" }
}
```

Payload, from the real log in §2 (decoded with base64url, June 2025 build) **[Verified]**:

```json
{
  "productId": "prod-fn",
  "iss": "fnmcp",
  "env": "prod",
  "nonce": "ZYtipLsmXFKZ6XHWZc9zzCIb1rqQh7vn",
  "fnAppId": "Fortnite",
  "organizationId": "o-aa83a0a9bc45e98c80c1b1c9d92e9e",
  "productUserId": "0002af2554674a7e87e79ecc68c6e19c",
  "organizationUserId": "0001ab9594964677938cd62d956fe8fd",
  "deploymentId": "62a9473a2dca46b29ccf17577fcf42d7",
  "sandboxId": "fn",
  "tokenType": "gameSession",
  "exp": 1749670158,
  "iat": 1749583758,
  "account": { "idp": "epicgames", "id": "7205bac380af4510b72188891085413c", "plf": "other" },
  "gameSession": { "dsIp": "20.185.226.165", "id": "5307088e4bf941fa872e918de78cbf84" },
  "jti": "blP1x7542uEGzlxcJp6qHIvQ14O0XGTW"
}
```

Observations:

- It is a **JWT, not opaque**. EdDSA/Ed25519, stable `kid` across years of builds.
- `account.id` is the player's account id; `gameSession.id` is the matchmaking session id;
  `gameSession.dsIp` is the dedicated server IP the client was assigned to.
- `iat`/`exp`: 5 h in the 24.10 capture, 24 h in the 2025 log. Treat it as short-lived and compute it.
- `nonce` is per-issue; `jti` is unique per token.

### 4.3 Related backend error codes [Verified]

From Epic's error list (`EpicGames/Errors.md`):

```
errors.com.epicgames.fortnite.gamesession.account_id_mismatch   AccountId token mismatch
errors.com.epicgames.fortnite.gamesession.account_not_found     Account is not in game session
errors.com.epicgames.fortnite.gamesession.not_found             Game session not found
```

Source: <https://github.com/LeleDerGrasshalmi/FortniteEndpointsDocumentation/blob/main/EpicGames/Errors.md>

These confirm the backend validates: token account == path account, account is a member of the
session, session exists.

---

## 5. How the game server validates it

### 5.1 What the real server does [Verified from logs, internals Unknown]

- Receives `AuthTicket` and `UserSessionIdToken` in the connect URL.
- Resolves `UniqueId` to `MCP:<accountId>`.
- Registers the AuthTicket against the session: `TicketType[EG1Token]`.

The OSS is the MCP subsystem, which is configured to talk to the backend via
`[OnlineSubsystemMcp.BaseServiceMcp]`. Whether the DS verifies the EG1 token locally against a public
key or calls the backend (`/account/api/oauth/verify` etc.) is **not observable in public logs**.
No public project implements the server-side verification path; what they do is bypass it.

### 5.2 The bypass that public gameservers use: Core

Core (PongooDev) is a C++ DLL gameserver that runs inside the Fortnite server process and hooks the
validation functions directly.

`Core/FortniteGame/Private/FortGameSession.cpp` [Verified]:

```cpp
EFortPlayerValidationType AFortGameSession::ValidatePlayer(AFortGameSession* This, const FUniqueNetIdRepl* UniqueId, bool bIsLocalPlayer, FText* ReturnReason) {
    FCoreConfig& Config = ConfigurationManager::GetConfig();

    if (Config.bUseGameSessions && !Config.bSkipSessionValidation) {
        return ValidatePlayerOG(This, UniqueId, bIsLocalPlayer, ReturnReason);
    }
    else {
        return EFortPlayerValidationType::ValidatedPlayer;
    }
}
```

`Core/Engine/Source/Runtime/Engine/Private/NetConnection.cpp` [Verified]:

```cpp
void UNetConnection::SendChallengeControlMessage(UNetConnection* This, void* Response)
{
    FCoreConfig& Config = ConfigurationManager::GetConfig();
    if (Config.bUseGameSessions && !Config.bSkipSessionValidation)
        return SendChallengeControlMessageOG(This, Response);

    if (Response)
    {
        uint8& ResponseCode = *(uint8*)Response;
        if (ResponseCode != 1)
        {
            ResponseCode = 1;   // force "accepted" on the auth challenge
        }
    }

    return SendChallengeControlMessageOG(This, Response);
}
```

Config (README) [Verified]:

| Option | Default | Purpose |
| --- | ---: | --- |
| `-bUseGameSessions` | off | Uses the game-session validation and assignment path. |
| `-bSkipSessionValidation` | off | Skips session validation when game sessions are enabled. |

By default (both off) Core always validates the player and always answers the challenge
successfully. That is precisely the AuthTicket check being neutralised.

Sources:
- <https://github.com/PongooDev/Core/blob/main/Core/FortniteGame/Private/FortGameSession.cpp>
- <https://github.com/PongooDev/Core/blob/main/Core/Engine/Source/Runtime/Engine/Private/NetConnection.cpp>
- <https://github.com/PongooDev/Core/blob/main/README.md>

Context from an independent reverse-engineering log (Limbo, OT6.5): `AFortGameSession::ValidatePlayer`
wants a matchmaking reservation and kicks with "No reservation in game.. kicking" otherwise.
<https://github.com/ArielS-gif/Limbo/blob/main/docs/DEVLOG.md>

### 5.3 What the server session API looks like (Core-Backend)

`src/services/matchmaking/sessions.js` implements the OSS session API the DS itself calls
[Verified]:

- `POST /fortnite/api/matchmaking/session` create, `PUT` update, heartbeat, `start`, `stop`, `DELETE`.
- `POST /fortnite/api/matchmaking/session/:id/players` and `DELETE .../players` register/unregister
  players on the session. The reply must contain `publicPlayers`, `privatePlayers`,
  `openPublicPlayers`, `openPrivatePlayers` or the server drops the player.
- `GET /fortnite/api/game/v2/matchmaking/account/:accountId/session/:sessionId` returns the AES key:

```js
// The AES key the client and server encrypt their connection with (FAESHandlerComponent wants 32 bytes).
key(id, accountId) {
  const session = this.get(id);
  if (!session) return undefined;
  if (!session.keys[accountId]) {
    session.keys[accountId] = crypto.randomBytes(32).toString("base64");
    persist();
  }
  return session.keys[accountId];
}
```

Source: <https://github.com/PongooDev/Core-Backend/blob/main/src/services/matchmaking/sessions.js>

This matters for Voyage: returning `"key": "none"` (as Lawin/Reload do) is not a 32-byte AES key and
can break the encrypted connection even if the AuthTicket path succeeds.

---

## 6. Project-by-project findings

### LawinServer (V1) - Node.js
- Repo: <https://github.com/Lawin0129/LawinServer>
- Matchmaking routes in `structure/matchmaking.js`:
  - `GET /fortnite/api/matchmaking/session/findPlayer/*` -> 200 empty
  - `GET /fortnite/api/game/v2/matchmakingservice/ticket/player/*` -> `{serviceUrl: "ws://127.0.0.1", ticketType: "mms-player", payload: "69=", signature: "420="}`
  - `GET /fortnite/api/game/v2/matchmaking/account/:accountId/session/:sessionId` -> `{accountId, sessionId, key: "AOJEv8uTFmUh7XM2328kq9rlAzeQ5xzWzPIiyKn2s7s="}`
  - `GET /fortnite/api/matchmaking/session/:session_id` -> session JSON with `serverAddress`, `serverPort`, `attributes.SESSIONKEY_s`, `BEACONPORT_i`
- OAuth tokens are HS256 JWTs signed with `global.JWT_SECRET`, handed out as `eg1~<jwt>`.
- **No `gamesession` endpoint. No AuthTicket handling.**

### LawinServerV2 - Node.js
- Repo: <https://github.com/Lawin0129/LawinServerV2>
- `routes/matchmaking.js`: same endpoints; `account/session` returns `"key": "none"`;
  `POST /fortnite/api/matchmaking/session/*/join` -> 204; `matchMakingRequest` -> `[]`.
- `tokenManager/tokenCreation.js`: HS256 access/refresh/client tokens. Access claims include
  `sub`, `iai`, `dn`, `clsvc: "fortnite"`, `t: "s"`, `am`, `jti`; token is stored as `eg1~${jwt}`.
- **No `gamesession` endpoint. No AuthTicket handling.**

### Reload-Backend - Node.js
- Repo: <https://github.com/Project-Reload/Reload-Backend>
- `routes/matchmaking.js`: ticket endpoint returns the matchmaker WS URL and
  `payload: <matchmakingId>`, `signature: "account"`; `account/session` -> `"key": "none"`;
  `join` -> 204.
- `matchmaker/matchmaker.js`: WS status sequence `Connecting -> Waiting -> Queued ->
  SessionAssignment {matchId} -> Play {matchId, sessionId, joinDelaySec}`.
- `tokenManager/tokenCreation.js` is identical in shape to LawinServerV2.
- **No `gamesession` endpoint. No AuthTicket handling.**

### Reboot / Reboot-Launcher - C#/Dart + bundled Lawin backend
- Repos: <https://github.com/Milxnor/Project-Reboot-3.0>, <https://github.com/Auties00/Reboot-Launcher>
- `auth_backend` is a bundled LawinServer; `CloudStorage/DefaultEngine.ini` only redirects XMPP
  (`[OnlineSubsystemMcp.Xmpp] ServerAddr="ws://127.0.0.1"`, port 8080).
- Grep for `AuthTicket|gamesession|ValidatePlayer` in Project-Reboot-3.0: none.
- **No AuthTicket flow.**

### Project Nova / NovaServices.Matchmaker / Sinum
- Repos: <https://github.com/projectnovafn/Nova>, <https://github.com/projectnovafn/NovaServices.Matchmaker>, <https://github.com/projectnovafn/Sinum>
- Nova is a detour framework over the Fortnite server binary. Relevant files:
  `MatchmakingServiceDedicatedServer.cpp` (receives match assignment over WS),
  `FortGameSessionDedicated.cpp` (`HandleMatchAssignment` sets playlist/max players),
  `OnlineSubsystemMcp.cpp` (thin wrappers over the real binary's functions).
- `MatchmakingServiceDedicatedServerPatch.cpp` detours `HandleWebSocketMessage` and
  `HandleWebSocketError` (error -> `RequestExit(true)`), and NOPs `Finalize`.
- Grep for `AuthTicket|RegisterAuth|Challenge`: none.
- Sinum is only a URL redirector.
- **No AuthTicket code. The DS side is handled by the binary plus detours.**

### Erbium - C++ in-game gameserver
- Repo: <https://github.com/plooshi/Erbium>
- Grep across the repo for `AuthTicket|RegisterAuth|ValidatePlayer|Challenge`: none in the gameserver.
  It relies on running inside the game and on client-side patches (`ErbiumClient`).
- Companion Rust/Tauri launcher: <https://github.com/andr1ww/Erbium.Launcher> (launches with
  `-AUTH_LOGIN`, `-AUTH_PASSWORD`, `-epicapp`, `-epicenv`, `-EpicPortal`; server mode uses
  `-log -nullrhi -nosound -nosplash`).
- **No AuthTicket implementation; auth is effectively handled by the in-game setup/patches.**

### GhostGS - Erbium fork
- Repo: <https://github.com/GhostPLG/GhostGS>
- Fork of Erbium at `f59521d`. Grep: no AuthTicket/Challenge changes.
- **Same as Erbium.**

### Core / CoreV2 - C++ gameserver
- Repo: <https://github.com/PongooDev/Core>
- Hooks `AFortGameSession::ValidatePlayer` and `UNetConnection::SendChallengeControlMessage`
  (see §5.2). Also hooks `AGameSession::RegisterPlayer`, `ApproveLogin`, `KickPlayer`, etc.
- **This is the only public project found that explicitly deals with the login validation that produces the INVALID AuthTicket failure.**

### Core-Backend - Node.js
- Repo: <https://github.com/PongooDev/Core-Backend>
- Implements the OSS session API, per-account AES connection keys, MMS tickets for players and
  dedicated servers, and the matchmaker WS. Comments cite real client addresses and behaviour.
- Grep for lowercase `gamesession`: **no matches**. The `gamesession` token service is not implemented.
- **Closest public matchmaking implementation; still no GameSessionToken endpoint.**

### NeoServer - TypeScript
- Repo: <https://github.com/rxngx/NeoServer>
- Matchmaker WS (port 3553) with the same Connecting/Queued/SessionAssignment/Play states; HTTP
  ticket endpoint returns a signed JWT. `GET /fortnite/api/v1/matchmaking/session/:sessionId`.
- **No `gamesession` endpoint.**

### Embeddium - C++ DLL backend
- Repo: <https://github.com/ApfelTeeSaft/Embeddium>
- Claims full endpoint coverage (OAuth, MCP, XMPP, matchmaking ticket/session, party).
- Grep for `gamesession|GameSessionToken|AuthTicket`: none.
- **No GameSessionToken.**

### NeoServer / Neodyme / Versa / blessedNite / LawlessBackend / Neonite
- Repos: <https://github.com/Aorux01/Neodyme>, <https://github.com/Ducki67/Versa>,
  <https://github.com/wrxqed/blessedNite-backend>, <https://github.com/DanIIII64/LawlessBackend>,
  <https://github.com/NeoniteDev/neonite>
- All are Lawin-lineage backends. Grep for `gamesession/v|GameSessionToken|AuthTicket`: none.

### GhostPLG/ogfn-backend - TypeScript (repo now unreachable; code captured from search index)
- URL: <https://github.com/GhostPLG/ogfn-backend> (404 at time of writing)
- It is a backend + a local "GameServer adapter" (not an Unreal server). Its README says the
  port-7777 service validates a signed ticket and registers sessions/join.
- Join ticket is HMAC-SHA256 over a base64url JSON payload:

```js
signTicket(sessionId, accountId, expiresAt) {
  const payload = Buffer.from(JSON.stringify({ sid: sessionId, sub: accountId, exp: expiresAt })).toString('base64url');
  const signature = createHmac('sha256', this.config.matchmaking.sessionKey).update(payload).digest('base64url');
  return `${payload}.${signature}`;
}
```

```js
function verifyJoinTicket(token, sessionKey, sessionId) {
  const [payload, signature, extra] = token.split('.');
  if (!payload || !signature || extra) return null;
  const expected = createHmac('sha256', sessionKey).update(payload).digest();
  const actual = Buffer.from(signature, 'base64url');
  if (actual.length !== expected.length || !timingSafeEqual(actual, expected)) return null;
  const decoded = JSON.parse(Buffer.from(payload, 'base64url').toString('utf8'));
  if (decoded.sid !== sessionId || decoded.exp <= Date.now()) return null;
  return decoded;
}
```

- The matchmaker registers `{sessionId, players:[{accountId, joinTicket}]}` with the adapter via
  `POST /internal/sessions` (bearer `internalSecret`), and the backend forwards the ticket to
  `POST /sessions/:sessionId/join` on the adapter during the Fortnite join call.
- **This is a parallel design, not the engine's AuthTicket flow.** It does not produce an
  `EG1Token` or a `gameSession` JWT, so it does not by itself satisfy a real UE server's OSS.

### Other reviewed, nothing relevant
- `iamunknown177/ogfn` - backend/launcher; only `/matchmaking/session/create|join|list`.
- `forevershy/Velocity-OGFN` - Lawin-style backend.
- `Ducki67/AthenaOG` - early-build backend.
- `2M4U/Fortnite-WebSocket-Client`, `Paperego68/Fortnite-Matchmaker`, `Liqutch/fn-matchmaker` -
  client-side matchmaking tools; no AuthTicket code.

### No Rust Fortnite backend/gameserver found
Searched widely; the only Rust in this ecosystem is launcher tooling (Erbium.Launcher, Tauri).
There is no public Rust implementation of the AuthTicket or GameSessionToken path to copy from.

---

## 7. Answers to the core questions

**Is the token opaque?**
No. Both relevant values are JWTs. `AuthTicket` is an EG1 OAuth JWT (`eg1~...` in private
backends; Epic can also issue non-JWT session-id tokens, but the server labels the accepted one
`EG1Token`). `UserSessionIdToken` is the `gameSession` JWT of §4.2.

**Is it the OAuth access token?**
`AuthTicket` is an EG1 OAuth token [Verified by `TicketType[EG1Token]`]. `UserSessionIdToken` is not;
it is a separate, shorter-lived token bound to the matchmaking session and the DS IP.

**Is it a JWT?**
Yes for both, in the observed flows.

**Does the game server call back to the backend to validate?**
[Unknown]. The OSS is MCP-based and points at a backend, but the exact verification call is not
visible in public sources. What is verified is that public gameservers avoid the question entirely by
forcing validation to succeed (Core), or by running inside the game with client patches
(Erbium/GhostGS/Nova).

---

## 8. Recommended approach for Voyage

### Step 0 - Instrument first
Log every HTTP request at the proxy/backend (method, path, account id, session id) while a 28.30 client
joins. You need to see the exact `gamesession` path version (`v1`/`v2`/other) and whether the client
sends an `Authorization` header. Also capture the connect URL options on the server side
(`Name=`, `GameAccountId=`, `AuthTicket=`, `UserSessionIdToken=`). Everything below is written to work
for both v1 and v2.

### Step 1 - Implement the GameSessionToken endpoint in Rust
Route:

```
POST /fortnite/api/gamesession/{version}/account/{accountId}/token/{sessionId}
Authorization: Bearer eg1~<access token>
-> 200 {"token": "<JWT>"}
```

Rules:
- Verify the bearer token with the same code path as the rest of the backend; derive the caller's
  account id from `sub`.
- Reject `accountId != caller` with `errors.com.epicgames.fortnite.gamesession.account_id_mismatch`.
- Reject unknown/expired session with `...gamesession.not_found`.
- Reject an account that is not registered on that session with `...gamesession.account_not_found`.
- Mint the JWT with the claims observed in §4.2. Minimum viable claim set for the engine to resolve
  the player: `account.id`, `gameSession.id`, `gameSession.dsIp`, `tokenType: "gameSession"`,
  `iss`, `exp`, `iat`. Include the rest to match Epic's shape.

Rust sketch (axum + jsonwebtoken):

```rust
use axum::{extract::{Path, State}, http::HeaderMap, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Serialize)]
struct AccountClaim<'a> { idp: &'a str, id: &'a str, plf: &'a str }

#[derive(Serialize)]
struct SessionClaim<'a> { #[serde(rename = "dsIp")] ds_ip: &'a str, id: &'a str }

#[derive(Serialize)]
struct GameSessionClaims<'a> {
    iss: &'a str, env: &'a str, #[serde(rename = "tokenType")] token_type: &'a str,
    exp: i64, iat: i64, nonce: String,
    account: AccountClaim<'a>, #[serde(rename = "gameSession")] game_session: SessionClaim<'a>,
    jti: String,
}

pub async fn game_session_token(
    State(st): State<AppState>,
    Path((account_id, session_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let caller = st.verify_bearer(&headers)?;             // eg1~ access token -> account id
    if caller.account_id != account_id {
        return Err(ApiError::epic(401, "errors.com.epicgames.fortnite.gamesession.account_id_mismatch"));
    }
    let session = st.sessions.get(&session_id)
        .ok_or_else(|| ApiError::epic(404, "errors.com.epicgames.fortnite.gamesession.not_found"))?;
    if !session.players.contains(&account_id) {
        return Err(ApiError::epic(403, "errors.com.epicgames.fortnite.gamesession.account_not_found"));
    }

    let now = chrono::Utc::now().timestamp();
    let claims = GameSessionClaims {
        iss: "fnmcp", env: "prod-live", token_type: "gameSession",
        iat: now, exp: now + 24 * 3600,
        nonce: random_hex(16),
        account: AccountClaim { idp: "epicgames", id: &account_id, plf: "other" },
        game_session: SessionClaim { ds_ip: &session.server_address, id: &session_id },
        jti: random_hex(16),
    };
    let mut header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
    header.kid = Some(st.config.jwt_kid.clone());
    let token = jsonwebtoken::encode(&header, &claims, &st.jwt_encoding_key)?;
    Ok(Json(json!({ "token": token })))
}
```

Notes:
- HS256 with your existing `JWT_SECRET` is the least work and matches what Lawin/Reload do for EG1.
  If the DS insists on EdDSA/Ed25519 with a `kid`, sign with an Ed25519 key instead and publish the
  matching public key (Step 3).
- `dsIp` must be the address the client will actually connect to (the game server's), not `127.0.0.1`
  if the client is on another machine.
- Keep `exp` short (Epic used 5 h to 24 h). The token is single-match scoped by `gameSession.id`.

### Step 2 - Complete the matchmaking session endpoints
Implement these against one session store (they are the contract the DS and client share):

| Method | Path | Response |
| --- | --- | --- |
| GET | `/fortnite/api/matchmaking/session/{id}` | session JSON: `serverAddress`, `serverPort`, `attributes.SESSIONKEY_s`, `BEACONPORT_i`, `buildUniqueId`, `maxPublicPlayers`, ... |
| GET | `/fortnite/api/game/v2/matchmaking/account/{accountId}/session/{sessionId}` | `{accountId, sessionId, key: <32-byte base64 AES key>}` |
| POST | `/fortnite/api/matchmaking/session/{id}/join?accountId=&sessionKey=` | `204` |
| POST | `/fortnite/api/matchmaking/session/{id}/players` | `{publicPlayers, privatePlayers, openPublicPlayers, openPrivatePlayers}` |
| DELETE | `/fortnite/api/matchmaking/session/{id}/players` | same |
| POST | `/fortnite/api/matchmaking/session/{id}/{start,stop}` | `204` |

Do not return `"key": "none"` for a client that will encrypt its connection: return a real 32-byte
AES key and give the DS the same value (Core-Backend's `sessions.key()`).

### Step 3 - Make the DS trust Voyage's tokens
Ordered by effort:

1. Point the DS's `[OnlineSubsystemMcp.BaseServiceMcp]` at the Rust backend (http/https, host:port).
2. Implement the endpoints the OSS uses for identity: `/account/api/oauth/verify` (accept your
   `eg1~` tokens) and, if it fetches keys, `/account/api/publickeys/{kid}` returning your public key
   as JWK. Log 404s from the DS to discover what it asks for.
3. If the DS still reports `UniqueId:[INVALID]` or kicks on reservation, patch the DS the way Core
   does:
   - `AFortGameSession::ValidatePlayer` -> return `ValidatedPlayer` (EFortPlayerValidationType 0/valid).
   - `UNetConnection::SendChallengeControlMessage` -> force the response code byte to `1`.
   Both are proven public implementations (§5.2). This is the only approach I found that is verified
   to work in the wild without a matchmaker reservation.

### Step 4 - If Voyage itself terminates the client connection
Keep a ticket registry in the Rust server:
- Parse `AuthTicket` / `UserSessionIdToken` from the login options.
- Verify the JWT signature and expiry, require `tokenType == "gameSession"`, and check
  `gameSession.id` matches the session you assigned and `gameSession.dsIp` matches this server.
- Map `account.id` -> player, single-use with a short TTL.
- Never accept an unverified ticket when the server is reachable from the internet. Core's bypass is
  for a locally-hosted game server; a public rust server needs the check.

### Step 5 - Verification checklist
Client log should progress past:
```
QueryUserSessionIdTokens ... Completed
```
and the connect URL should contain both `AuthTicket=` and `UserSessionIdToken=`.
Server log should show:
```
Server received AuthTicket from client for player: UniqueId:[MCP:<accountId>] ...
Registering AuthTicket for player with session: ... TicketType[EG1Token]
```
instead of `UniqueId:[INVALID]` / `No AuthTicket registered for login request`.

Test matrix: missing token, expired token, wrong signature, wrong `account.id`, wrong
`gameSession.id`, wrong `dsIp`, missing session, account not on session.

### Step 6 - Failure-mode table

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| `UniqueId:[INVALID]` persists on join | `gamesession` token missing/malformed or not parseable | Step 1 + Step 3 |
| Warning then "Network Connection Lost" | Auth challenge not accepted / no reservation | Step 3.3 |
| Connects then drops after encryption | session key `none` or different keys on client and DS | Step 2 (`key` endpoint) |
| `Player ... is not part of session` | DS never registered the player via `/players` | Step 2 player routes |
| Client stuck at `QueryUserSessionIdTokens` | endpoint 404 or non-JSON | Step 1 |

---

## 9. Open questions / uncertainty

- Exact `gamesession` version used by 28.30 (`v1` vs `v2`) - needs a live capture. Serve both.
- Whether the DS verifies the `gameSession` JWT locally or via the MCP backend - not publicly documented.
- Whether the DS checks `dsIp` and `gameSession.id` - the claims exist, so assume yes until tested.
- No public code implements the full Epic-side validation; everything working relies on bypasses or
  in-game patching. Voyage will be the first implementation to do it properly in Rust if you follow
  Steps 1-3.

---

## 10. Source URLs

- Epic client log with both failure and success: <https://assets-unreal2-epic-prod-us2.s3.dualstack.us-east-1.amazonaws.com/original/4X/2/e/5/2e5fad0b7a32888c35c6fe03833aae2588af00be.log>
- UE forum issue with joining logs: <https://forums.unrealengine.com/t/major-50-of-players-receive-a-network-error-after-successful-matchmaking/2608577>
- GameSessionToken endpoint + JWT screenshot: <https://github.com/LeleDerGrasshalmi/FortniteEndpointsDocumentation/discussions/59>
- Epic error codes (gamesession): <https://github.com/LeleDerGrasshalmi/FortniteEndpointsDocumentation/blob/main/EpicGames/Errors.md>
- Core gameserver: <https://github.com/PongooDev/Core>
  - <https://github.com/PongooDev/Core/blob/main/Core/FortniteGame/Private/FortGameSession.cpp>
  - <https://github.com/PongooDev/Core/blob/main/Core/Engine/Source/Runtime/Engine/Private/NetConnection.cpp>
- Core-Backend: <https://github.com/PongooDev/Core-Backend>
  - <https://github.com/PongooDev/Core-Backend/blob/main/src/services/matchmaking/sessions.js>
  - <https://github.com/PongooDev/Core-Backend/blob/main/src/matchmaking/service.js>
  - <https://github.com/PongooDev/Core-Backend/blob/main/src/services/matchmaking/ticket.js>
- LawinServer: <https://github.com/Lawin0129/LawinServer>
- LawinServerV2: <https://github.com/Lawin0129/LawinServerV2>
- Reload-Backend: <https://github.com/Project-Reload/Reload-Backend>
- Reboot: <https://github.com/Milxnor/Project-Reboot-3.0>, <https://github.com/Auties00/Reboot-Launcher>
- Project Nova: <https://github.com/projectnovafn/Nova>
- NovaServices.Matchmaker: <https://github.com/projectnovafn/NovaServices.Matchmaker>
- Sinum: <https://github.com/projectnovafn/Sinum>
- Erbium: <https://github.com/plooshi/Erbium>
- GhostGS: <https://github.com/GhostPLG/GhostGS>
- Erbium.Launcher (Rust): <https://github.com/andr1ww/Erbium.Launcher>
- NeoServer: <https://github.com/rxngx/NeoServer>
- Embeddium: <https://github.com/ApfelTeeSaft/Embeddium>
- Neodyme: <https://github.com/Aorux01/Neodyme>
- Versa: <https://github.com/Ducki67/Versa>
- blessedNite: <https://github.com/wrxqed/blessedNite-backend>
- LawlessBackend: <https://github.com/DanIIII64/LawlessBackend>
- Neonite: <https://github.com/NeoniteDev/neonite>
- Ghost ogfn-backend (unreachable at time of writing): <https://github.com/GhostPLG/ogfn-backend>
- Limbo reverse-engineering notes (ValidatePlayer reservation kick): <https://github.com/ArielS-gif/Limbo/blob/main/docs/DEVLOG.md>
- awesome-ogfn project list: <https://github.com/Twin1dev/awesome-ogfn>
