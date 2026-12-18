# Route decision: getting a fully functional Fortnite 28.30 setup

> Decided 2026-12-18. Scope: this repo's stack (LawinServer backend, Erbium, Voyage).
> Inputs: `gameserver/rust/docs/{JOIN-FLOW,SDK-JOIN-MAP,AUTHTICKET-RESEARCH,CLIENT-CAPTURE-NOTES,SUPPORT}.md`,
> `gameserver/rust/README.md`, `CENTRAL-BACKEND.md`, `Rust gameserver plan Fortnite 28.x (export).md`,
> the crate tree under `gameserver/rust/crates`, and the backend/Erbium sources in this repo.

---

## DECISION

**Route D (hybrid), sequenced: Erbium + LawinServer V1 is the playable path now; Voyage is the
long-term server, fed by reference captures from the Erbium sessions. The client-side patch is a
shared enabler, not a separate route.**

Order of work:

1. **Fix the Play failure on the Erbium stack** (island-code resolution + reservation beacon host
   connection, matchmaking error #3). Target: playable match.
2. **Capture a working Erbium session both directions.** This is the reference data Voyage is
   missing.
3. **Finish Voyage against the real client** (backend GameSessionToken endpoint, client-side auth
   bypass only if still needed, post-handshake packet decode from the step-2 capture), then cut
   the backend over to Voyage.

---

## Why this route

The state of play separates two different problems that look like one:

- **The Play failure is a stack-integration problem, not a protocol problem.**
  Matchmaking error #3 is "island code resolution + reservation beacon host connection failed".
  Both values come from the backend's session JSON
  (`backend/src/routes/matchmaking.js:42-62`: `serverAddress`/`serverPort` from
  `[GameServer]`, `BEACONPORT_i = port - 1` with the comment "Rust beacon on 7776",
  `ISLANDCODE_s` a hard-coded hex string) and from the matchmaker `Play` payload
  (`backend/src/matchmaker/matchmaker.js:77-80`). If the beacon port in that JSON is not the
  port the hosting game process actually listens on, the client cannot connect to the
  reservation beacon no matter how correct the rest of the stack is.
- **The `UniqueId:[INVALID]` AuthTicket failure is a client-side gate.**
  `AUTHTICKET-RESEARCH.md` §1-2: the client puts `AuthTicket`/`UserSessionIdToken` in the connect
  URL, the server-side OSS resolves the UniqueId. No public backend implements the
  `gamesession` endpoint; every working community server either runs in-game (Erbium/GhostGS/
  Nova) or patches the server binary (Core hooks `AFortGameSession::ValidatePlayer` and
  `UNetConnection::SendChallengeControlMessage`). This gate applies to *any* out-of-process
  server, Voyage included - so route (c) does not avoid the client patch, it only postpones it.

Consequences:

- Erbium already runs **inside** the game process, so the AuthTicket gate and the entire
  replication/spawn pipeline are Erbium's problem, not ours. Erbium's README: full support
  3.4-19.40, partial 20.00-30.00 - 28.30 is in the partial range, and it is the only public
  gameserver with any Chapter 5 support.
- Voyage's biggest remaining unknown is the post-handshake packet family
  (`CLIENT-CAPTURE-NOTES.md` §7-10: the family under the stateless prefix cannot be decoded
  without a capture where the server answers post-handshake traffic). The Erbium session is
  exactly that capture, in plaintext, on the same client build.
- The backend fixes for the beacon/island issue are shared: the same session JSON contract is
  used by the Erbium stack and later by Voyage.

Route (a) alone never reaches "fully functional" as a product (it depends on a third-party DLL
patch and stops at partial C5 support). Route (c) alone is weeks-to-months with two unsolved
unknowns (client auth gate, packet family) and no live join validated yet - `SUPPORT.md` shows
28.30 at 35%, "join not yet". Route (b) alone is not a server at all. The hybrid gets a
playable match in days and converts every hour of Erbium work into de-risking data for Voyage.

---

## Route evaluation

| Route | Effort | Risk | Legality / practicality | Time to playable |
|---|---|---|---|---|
| (a) Push Erbium + backend, fix island/beacon in backend or host | Low-medium: backend JSON + port alignment + Erbium config | Medium: Erbium is a binary/DLL patch, partial 28.30 support, version drift | Grey (client/DLL patch, EULA); standard community-server practice; keep local, do not redistribute Epic assets | **Days** |
| (b) Patch client/DLL (`AFortGameSession::ValidatePlayer`, `SendChallengeControlMessage`, ErbiumClient hooks) | Medium: needs MinHook-style DLL and version-matched offsets | Medium-high: offsets per build, crash surface, anti-tamper | Grey, same as above; proven by Core/Erbium | Not a route alone - enabler |
| (c) Voyage as the server, real client against it | High: backend gamesession endpoint, client auth bypass, packet-family decode, full Fortnite gates | High: two open unknowns, no live join yet, 79 tests green but unvalidated against the real client past stateless | Clean-room server (MIT), but still needs the client patch for the auth gate | **Weeks-months** |
| (d) Hybrid: Erbium now -> capture -> Voyage | Medium overall, staged | Staged: playable milestone first, unknowns retired with real data | Grey short-term, clean-room long-term | **Days to playable, weeks to Voyage** |

---

## Execution plan

### Phase 1 - Playable match on the Erbium stack

Goal: client presses Play, loads the island, gets a pawn, no matchmaking error #3.

1. **Use LawinServer V1 (`backend/`) as the backend.** V3 has parental-gate issues
   (`backends/v3.log.err`), Reload is unproven. V1 is the stack that already gets a stable lobby.
   - Config: `backend/Config/config.ini` `[GameServer] ip=<LAN IPv4 or 127.0.0.1>`, `port=7777`.
   - Verify: backend dashboard `http://127.0.0.1:3551/dashboard` shows the client logged in.
2. **Align the beacon port with reality.** The backend currently advertises `BEACONPORT_i = 7776`
   by assumption (`matchmaking.js:61`). While hosting:
   - `netstat -ano | findstr UDP` (or Resource Monitor) to list the ports the game process
     actually has open; check the Erbium log for the beacon host's `ListenPort`.
   - Set `BEACONPORT_i` to the real listening port (likely the `OnlineBeaconHost` default,
     commonly 15000, or `[OnlineBeacon] ListenPort` in the game config - measure, do not assume).
   - If Erbium does not host the reservation beacon at all, enable/verify
     `ReservationBeaconHost` in the Erbium configuration before touching the client.
   - File: `backend/src/routes/matchmaking.js` (the `BEACONPORT_i` line) and, if the bot
     path is used, the same value wherever the session JSON is duplicated
     (`backends/LawinServer-V3`, `backends/Reload-Backend` if you switch).
   - Verify: client log no longer contains "reservation beacon" connection failure; the
     backend window shows beacon traffic.
3. **Make the island code resolvable.**
   - `ISLANDCODE_s` in the session and `islandCode`/`worldId` in the matchmaker `Play` payload
     must agree and be a code the 28.30 client accepts (`matchmaking.js:62`,
     `matchmaker.js:79-80`).
   - Start from the value used by a working Erbium setup for this build, or a real playlist
     island code; keep both places in sync via one constant.
   - Verify: no "Failed to resolve island code from game mode" in the client log.
4. **Client patch: install ErbiumClient for 28.30.**
   - Built artifacts: `gameserver/Erbium/x64/Release/Erbium.dll`, `ErbiumClient.dll`.
   - Launch the same way the launcher does (`launcher/`, ProjectReaper.exe) and confirm the
     DLLs load in the client log (`Erbium` strings present).
   - If the 28.30 layout is unsupported, adjust `Erbium/Public/Configuration.h` (version
     pin) and rebuild with the existing `.sln`.
5. **Launch and verify.**
   - `backend\start.bat` -> launcher -> Play.
   - Success criteria: map loads, `Possess` completes, pawn controllable, no error #3.
   - If it fails: client log (`%LOCALAPPDATA%\FortniteGame\Saved\Logs`), backend window,
     netstat ports. The failure is almost always one of the two values from step 2/3.

### Phase 2 - Reference capture (de-risks Voyage)

Goal: both directions of a working post-handshake session, plaintext, 28.30.

1. Point the backend `[GameServer]` at a capture proxy instead of the game: run
   `voyage-server 0.0.0.0:<proxy> --forward 127.0.0.1:7777 --capture erbium-ref.log`
   (`crates/server/src/bin/voyage-server.rs` proxy mode records both directions), or use
   `pktmon`/Wireshark on loopback as was already done for `pktmon-7777`.
2. Play one full match through the proxy.
3. Verify: `cargo run -q -p ue-net --bin decode_capture -- --family-scan ..\..\captures\erbium-ref.log`
   finds the `FNetPacketNotify` header at a consistent offset, or the diff against the client-only
   captures shows what the client was waiting for. This directly answers
   `CLIENT-CAPTURE-NOTES.md` §10 items 1-2.

### Phase 3 - Voyage against the real client

Goal: Voyage replaces Erbium as the server on 7777; Erbium stays as fallback.

1. **Backend GameSessionToken endpoint** (`AUTHTICKET-RESEARCH.md` §8 steps 0-2):
   - Instrument every HTTP request from the client while joining (method, path, account, session).
   - Implement `POST /fortnite/api/gamesession/{v1,v2}/account/:accountId/token/:sessionId`
     returning `{ "token": "<JWT>" }` with the claims of §4.2
     (`tokenType: "gameSession"`, `account.id`, `gameSession.id`, `gameSession.dsIp`, `iss`, `iat`, `exp`).
   - Complete the session endpoints: real 32-byte base64 AES key from
     `/fortnite/api/game/v2/matchmaking/account/:accountId/session/:sessionId` (not `"none"`),
     `/players` POST/DELETE returning `publicPlayers/privatePlayers/openPublicPlayers/openPrivatePlayers`,
     `join` -> 204, `start`/`stop` -> 204.
   - Files: `backend/src/routes/matchmaking.js` plus the new route module, or a small Rust
     service fronting the backend if you want the endpoint in Voyage's language.
   - Verify: client log passes `QueryUserSessionIdTokens ... Completed`; connect URL contains
     `AuthTicket=` and `UserSessionIdToken=`.
2. **Client-side auth bypass only if the gate persists** (route b, shared enabler):
   - Prefer the server-side equivalent first: point the client's OSS at our backend, accept
     our `eg1~` tokens, publish the JWK if the client fetches keys.
   - If it still reports INVALID, add a minimal client-side hook (ErbiumClient-style DLL with
     MinHook, `minhook.lib` already in `gameserver/Erbium/ErbiumClient`) that forces the
     challenge response accepted, behind a config flag - same mechanism as Core's
     `ValidatePlayer`/`SendChallengeControlMessage` bypass.
   - Verify: server log shows `UniqueId:[MCP:<accountId>]`, `Registering AuthTicket ... TicketType[EG1Token]`.
3. **Post-handshake decode + login flow** in Voyage using the Phase 2 capture:
   - `crates/ue-net` packet/bunch decode fixes; `crates/server/src/lib.rs` `SessionManager`
     (`handle_datagram` at :1355, `poll_transmit` at :1301) drives Hello -> Challenge -> Login ->
     Welcome -> Join.
   - Add ticket parsing to the login path (currently no `AuthTicket` handling in
     `crates/`): parse `AuthTicket`/`UserSessionIdToken` from the login URL options, verify the
     JWT, require `tokenType == "gameSession"`, check `gameSession.id` and `dsIp`.
   - Verify each step with `cargo test` (79 tests are the regression net) and the client log
     checkpoints: control channel open -> map load -> `NMT_Join` -> `ClientRestart` ->
     `ServerAcknowledgePossession`.
4. **Cut over:** `[GameServer] port=7777` to Voyage, Erbium disabled, backend unchanged.
   Verify: full match on Voyage; Erbium remains one config line away as fallback.

---

## Risk and failure modes

| Symptom | Likely cause | Fix |
|---|---|---|
| Error #3 persists after port change | Firewall blocks UDP beacon; beacon host not started before Play | Open UDP ports, start hosting before Play, recheck netstat |
| Island code still unresolved | Session `ISLANDCODE_s` and `Play` payload disagree | One shared constant, restart backend |
| Erbium crashes/features missing on 28.30 | Partial C5 support in Erbium | Configuration.h version pin, rebuild; accept partial feature set for the playable milestone |
| Client still sends INVALID UniqueId to Voyage | Client-side gate | Phase 3 step 2 client hook |
| Voyage packet family still undecodable | Transform/compression unknown | Phase 2 capture is plaintext both directions; diff and fix `ue-net` |
| Backend mismatch between players | Central backend model (`CENTRAL-BACKEND.md`) | One backend PC, remote launcher mode, port 80 free (disable PeerDistSvc) |

## Explicitly not doing

- Chasing LawinServer V3's parental gate - V1 is stable and is the playable path.
- Building the full Voyage auth story before the backend `gamesession` endpoint - the endpoint
  is the documented contract, the bypass is the fallback.
- Patching the client before measuring the beacon port - the current failure is most likely a
  wrong port number, not a client gate.
- Redistributing Epic assets or the patched DLLs - local use only.
