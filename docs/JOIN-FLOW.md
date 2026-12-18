# Fortnite client → game server join flow

Engine-source checklist for reaching the in-game map, derived from the Unreal Engine 5.4
source tree at `C:\Users\joey.koch\ProjectReaper\ue-source`.

This document is written to drive a server implementation (Rust). Every step states its
direction, the message/RPC, the fields and wire types, and the engine reference.

---

## 0. How to read this document

### 0.1 Verification tags

| Tag | Meaning |
|---|---|
| `[S]` | Verified directly in a file present in this checkout, with `file:line`. |
| `[H]` | Only a header declaration, doc comment, or enum is present. |
| `[U]` | Unknown: a Fortnite-specific value/behaviour, or something no source in this checkout answers. |
| `[F]` | Fortnite-specific note, inferred where the engine code has a Fortnite hook or where the SDK dump is the only evidence. |

### 0.2 What this checkout contains

The checkout now includes the previously missing join-flow implementations and the `Core`
module, so the steps that were header-only in the first revision are readable:

- `Engine/Private/World.cpp` — `UWorld::NotifyControlMessage`, `WelcomePlayer`, `PreLoginComplete`
- `Engine/Private/PendingNetGame.cpp` — `UPendingNetGame::SendInitialJoin`, `NotifyControlMessage`, `SendJoin`
- `Engine/Private/DataChannel.cpp` — `UControlChannel::ReceivedBunch`
- `Engine/Private/GameModeBase.cpp`, `GameMode.cpp`
- `Engine/Private/PlayerController.cpp`, `Controller.cpp`, `Pawn.cpp`, `LevelActor.cpp` (`SpawnPlayActor`)
- `Engine/Private/OnlineReplStructs.cpp` (`FUniqueNetIdRepl` wire format)
- `Engine/Private/UnrealEngine.cpp` (`UEngine::TickWorldTravel`)
- `Core/Public/Misc/NetworkGuid.h`, `Core/Private/Serialization/Archive.cpp`,
  `Core/Private/Containers/String.cpp.inl`, `Core/Private/Misc/Guid.cpp`

Still absent (marked `[H]`/`[U]` where they matter):

- `OnlineSubsystemUtils` (`UIpNetDriver`, `UIpConnection`) — the UDP socket/connection creation layer.
- Fortnite's own game code and online subsystem (authentication, matchmaking, playlist data).
- Anything not shipped in the engine source (Fortnite backend protocol).

The task brief describes the tree as UE 5.4. The code uses 5.x-only types (e.g.
`FEngineNetworkCustomVersion::JitterInHeader`, `UE_DEPRECATED(5.3, ...)`).

### 0.3 Scope caveat

This is the **engine-level** flow. Fortnite adds layers the engine source cannot answer
(custom GameMode/PlayerController classes, backend/matchmaking, playlist data, encryption
policy, custom RPCs). Those are collected in section 8 and marked `[U]`/`[F]`.

---

## 1. Sequence overview

```
client                                        server
------                                        ------
                                                 listen socket bound (IpNetDriver, not in checkout)
stateless handshake  (section 2.1)
  InitialPacket        ------------------->      verify version + SessionID
                       <-------------------      Challenge (timestamp + HMAC cookie)
  Response             ------------------->      regenerate cookie, compare
                       <-------------------      Ack (initial packet sequences)
                                                 create UNetConnection + control channel 0
control-channel login (section 2.2)
  NMT_Hello (0)        ------------------->      uint8 IsLittleEndian, uint32 NetworkVersion,
                                                 FString EncryptionToken, uint16 NetworkFeatures
                       <-------------------      NMT_Challenge (3) : FString
  NMT_Login (5)        ------------------->      FString ClientResponse("0"), FString URL,
                                                 FUniqueNetIdRepl PlayerId, FString PlatformName
                                                 GameMode::PreLogin / PreLoginAsync
                       <-------------------      NMT_Welcome (1) : FString map, FString game, FString redirect
                                                 (+ optional NMT_NetPing)
  (loads the map)
  NMT_Netspeed (4)     ------------------->      int32 rate -> clamp(1800, MaxClientRate)
  NMT_Join (9)         ------------------->      (no parameters)
                                                 SpawnPlayActor -> Login -> PostLogin
                                                 HandleStartingNewPlayer -> RestartPlayer -> Possess
                       <-------------------      actor channels: GameState, PlayerState,
                                                 PlayerController, Pawn + ClientRestart
  ServerAcknowledgePossession(Pawn)  ------>     (server RPC)
                                                 GameMode::StartMatch -> GameState replication
```

---

## 2. Numbered checklist

### 2.1 Transport prerequisites

#### Step 1 — Server is listening `[H]`

- **Direction:** n/a (server setup).
- **Message:** none.
- **Meaning:** `UEngine::LoadMap` calls `UWorld::Listen`, which creates the game NetDriver and calls
  `UNetDriver::InitListen`. `UIpNetDriver` (not in checkout) binds the socket.
- **Source:** `NetDriver.h:102-106`.
- **What is verified in the checkout:** channel definitions load from config and the control
  channel must be defined (`NetDriver.cpp:675-716`, assertion at `:714`). The UDP bind itself is
  in `OnlineSubsystemUtils`, absent. `[H]`

#### Step 2 — Client sends the stateless handshake InitialPacket `[S]`

- **Direction:** client → server.
- **Message:** stateless handshake packet, `EHandshakePacketType::InitialPacket` (not an NMT message).
- **Wire layout** for `EHandshakeVersion::Latest` (`NetCLUpgradeMessage = 4`), written by
  `BeginHandshakePacket` + `SendInitialPacket`:
  - optional `MagicHeader` — 0-32 bits, config `net.MagicHeader` (`cpp:235-238`, `cpp:661-664`)
  - `SessionID` — 2 bits (`header:533`, `cpp:666-670`)
  - `ClientID` — 3 bits (`header:536`, `cpp:666-670`)
  - `bHandshakePacket` — 1 bit, value 1 (`cpp:658`, `cpp:672`)
  - `bRestartHandshake` — 1 bit, value 0 for a fresh connect (`cpp:659`, `cpp:673`)
  - `MinVersion` — `uint8` (`cpp:675-685`)
  - `CurVersion` — `uint8`
  - `HandshakePacketType` — `uint8` (`0 = InitialPacket`)
  - `SentHandshakePacketCount` — `uint8`
  - `NetworkVersion` — `uint32` (`cpp:687-697`, `FNetworkVersion::GetLocalNetworkVersion()`)
  - `NetworkFeatures` — `uint16` (`EEngineNetworkRuntimeFeatures`, `cpp:690-696`)
  - `SecretIdPad` — 1 bit, zero (`cpp:481-484`)
  - `PacketSizeFiller` — 28 bytes of zero (`cpp:482-487`)
  - random padding, then a 1-bit terminator (`cpp:777-828`)
- **Source:** `StatelessConnectHandlerComponent.cpp:465-496`, `:651-698`, `:214-218`;
  `StatelessConnectHandlerComponent.h:29-41`.
- **Server validation:** a fresh connect is `HandshakePacketType == InitialPacket && Timestamp == 0.0`
  (`cpp:1321-1322`); version check `cpp:1642-1724`; SessionID check `cpp:1302-1304`.
- **Version-dependent header:** `SessionID`/`ClientID` only for `version >= SessionClientId`
  (`cpp:666-670`); `MinVersion`/`CurVersion`/`HandshakePacketType`/`SentHandshakePacketCount`
  only for `version >= Randomized` (`cpp:675-685`); `NetworkVersion`/`NetworkFeatures` only for
  `version >= NetCLVersion` (`cpp:687-697`). The parser uses the remote's `CurVersion`
  (`cpp:1519-1539`). Net-compat breaks at `SessionClientId` (`header:43-44`).
- **Implementation note:** `BaseRandomDataLengthBytes = 16`, variance 8 bytes
  (`cpp:312-315`). Constants: `BASE_PACKET_SIZE_BITS 82`, `HANDSHAKE_PACKET_SIZE_BITS = 82 + 225`
  (`cpp:214-218`).

#### Step 3 — Server replies with the handshake Challenge `[S]`

- **Direction:** server → client.
- **Message:** handshake packet, `EHandshakePacketType::Challenge`.
- **Wire:** same common header as step 2 (type `Challenge = 1`), then:
  - `ActiveSecret` id — 1 bit (`cpp:515`)
  - `Timestamp` — 8 bytes (`double`, `FArchive::operator<<`) (`cpp:517`)
  - `Cookie` — 20 bytes (`COOKIE_BYTE_SIZE`, `header:21`, `cpp:519`)
  - random padding + terminator (`cpp:777-828`)
- **Cookie algorithm:** `Cookie = HMAC-SHA1(key = HandshakeSecret[SecretId] (64 bytes),
  data = FMemoryWriter(double Timestamp, FString ClientAddressToString))`
  (`cpp:1726-1737`; `ClientAddress->ToString(true)` at `cpp:1731`).
- **Source:** `StatelessConnectHandlerComponent.cpp:498-530`, `:1726-1737`.
- **Implementation note:** no server connection state is stored. Two 64-byte secrets rotate
  every `15 + rand(0,5)` seconds, with the previous secret accepted for the same period
  (`cpp:221-228`, `cpp:1739-1770`, `cpp:1852-1861`). `MAX_COOKIE_LIFETIME = (15+5) * 2 = 40 s`
  (`cpp:224-228`).

#### Step 4 — Client replies with the handshake Response `[S]`

- **Direction:** client → server.
- **Message:** handshake packet, `EHandshakePacketType::Response`.
- **Wire:** common header (type `Response = 2`), then:
  - `SecretId` — 1 bit
  - `Timestamp` — 8 bytes (`double`)
  - `Cookie` — 20 bytes
  - (restart response only: `OrigCookie` — another 20 bytes)
  - random padding + terminator
- **Source:** `StatelessConnectHandlerComponent.cpp:532-581`.

#### Step 5 — Server verifies the cookie and sends the Ack `[S]`

- **Direction:** server → client.
- **Message:** handshake packet, `EHandshakePacketType::Ack`.
- **Server checks** (`cpp:1331-1381`):
  - `0 <= now - Timestamp < MAX_COOKIE_LIFETIME` (`cpp:1336-1338`)
  - secret-id/timestamp ordering (`cpp:1339`)
  - regenerate the cookie from the source address and compare 20 bytes (`cpp:1344-1348`)
  - on success store `AuthorisedCookie`, `LastChallengeSuccessAddress`, `ClientID`
    (`cpp:1363-1379`)
- **Ack wire:** common header (type `Ack = 3`), then:
  - unused secret bit — 1 bit (`cpp:600`)
  - `Timestamp` — 8 bytes, value `-1.0` (`cpp:597`, `cpp:602`)
  - `Cookie` — 20 bytes (`cpp:603`)
  - padding + terminator
- **Source:** `StatelessConnectHandlerComponent.cpp:583-611`, `:1331-1381`.
- **Client handling:** on Ack it extracts the initial packet sequence numbers from the cookie
  bytes and calls `ServerConn->InitSequence(ServerSequence, ClientSequence)`
  (`cpp:1013-1036`, `:1022-1027`), then marks the handler Initialized.
- **Retries:** the client resends every `net.HandshakeResendInterval` (default 1 s)
  (`cpp:241-248`, `:1796-1844`).

#### Step 6 — Server creates the `UNetConnection` and initial channels `[H]`

- **Direction:** n/a (server internal).
- **Message:** none.
- **Flow:** the transport driver (`UIpNetDriver::TickDispatch`, not in checkout) asks
  `FNetworkNotify::NotifyAcceptingConnection` whether to accept (`NetworkDelegates.h:58-63`),
  creates the connection, then calls `UNetDriver::AddClientConnection`
  (`NetDriver.cpp:6338-6398`).
- **What is verified in the checkout:**
  - `UWorld::NotifyAcceptingConnection` returns `Accept` when the server is up, `Ignore` while
    switching levels, `Reject` on a client (`World.cpp:6108-6129`).
  - `UWorld::NotifyAcceptedConnection` only logs/profiles the new connection (`World.cpp:6131-6137`).
  - `UWorld::NotifyAcceptingChannel` accepts only channel types configured `bClientOpen`
    server-side / `bServerOpen` client-side (`World.cpp:6139-6177`).
  - `AddClientConnection` registers the connection in `ClientConnections` and
    `MappedClientConnections` (`NetDriver.cpp:6347-6353`), then calls
    `CreateInitialServerChannels` (`NetDriver.cpp:6377`, implementation `:7577-7589`).
  - Control messages require `Conn->Channels[0]` to exist and not be closing
    (`DataChannel.h:111-119`).
- **Channel definitions:** `FChannelDefinition` from config; `bInitialServer` entries open per
  client (`NetDriver.cpp:7581-7587`), `bInitialClient` entries on the client (`:7563-7575`).
- **Source:** `World.cpp:6108-6177`; `NetDriver.h:85-89`, `:996-999`;
  `NetworkDelegates.h:52-86`; `NetDriver.cpp:6338-6398`, `:7563-7589`.
- **Still `[H]`:** the `UIpConnection`/`UIpNetDriver` creation itself.

---

### 2.2 Control-channel login handshake

Control messages share one format: a `uint8` message type, then the parameters in declaration
order, written into a bunch on channel 0 (`DataChannel.h:94-138`, especially `:114-118`).
`UControlChannel::ReceivedBunch` reads the type and dispatches each message
(`DataChannel.cpp:1708-1999`, dispatch to `NotifyControlMessage` at `:1887-1891`).
`FControlChannelOutBunch` forbids serializing `FName` and `UObject*` on the control channel
(`DataBunch.h:192-209`).

#### Step 7 — Client → Server: `NMT_Hello` (0) `[S]`

- **Direction:** client → server.
- **Message:** `NMT_Hello` (control channel message type 0).
- **Wire parameters, in order** (`DataChannel.h:153`):

  | # | Type | Meaning | Evidence |
  |---|---|---|---|
  | 1 | `uint8` | `IsLittleEndian` (`uint8(PLATFORM_LITTLE_ENDIAN)`, 0/1) | send `PendingNetGame.cpp:117-118`, `:151`; receive `World.cpp:6349`, `:6357` |
  | 2 | `uint32` | `LocalNetworkVersion` (`FNetworkVersion::GetLocalNetworkVersion()`) | `PendingNetGame.cpp:146,151`; `World.cpp:6350-6351,6357` |
  | 3 | `FString` | `EncryptionToken` (from `?EncryptionToken=` URL option when `net.AllowEncryption != 0`) | `PendingNetGame.cpp:120-126,151`; `World.cpp:6352,6357` |
  | 4 | `uint16` | `LocalNetworkFeatures` (`EEngineNetworkRuntimeFeatures`) | `PendingNetGame.cpp:150-151`; `World.cpp:6354-6357` |

- **Sent by:** `UPendingNetGame::SendInitialJoin` (`PendingNetGame.cpp:109-164`), after the
  stateless handshake (`PendingNetGame.cpp:94-107`).
- **Server handling** (`World.cpp:6347-6435`):
  1. Receive the four fields (`:6357`).
  2. Compatibility check: `FNetworkVersion::IsNetworkCompatible` and
     `AreNetworkRuntimeFeaturesCompatible` (`:6359`).
  3. If incompatible: send `NMT_Upgrade` (2: `uint32 NetworkVersion`, `uint16 NetworkFeatures`),
     flush, close with `Upgrade` (`:6374-6376`; message type `DataChannel.h:155`).
  4. If compatible and `EncryptionToken` empty:
     - if encryption is required and gameplay did not override it, send
       `NMT_Failure` ("Encryption token missing") and close (`:6393-6408`);
     - otherwise send `NMT_Challenge` (`:6397`).
  5. If `EncryptionToken` is non-empty: execute `FNetDelegates::OnReceivedNetworkEncryptionToken`,
     whose completion callback sends the challenge (`:6413-6416`); with no delegate, fail and
     close (`:6418-6429`).
  6. `IsLittleEndian` is received but not acted on inside this handler; endianness is checked
     separately by the control channel (`UControlChannel::CheckEndianess`,
     `DataChannel.cpp:1665-1705`, called at `:1715`).
- **Precondition:** `UNetConnection::IsClientMsgTypeValid` must accept the type
  (`World.cpp:6336-6343`; implementation `NetConnection.cpp:5211-5236`).

#### Step 8 — Server → Client: `NMT_Challenge` (3) `[S]`

- **Direction:** server → client.
- **Message:** `NMT_Challenge` (type 3).
- **Wire parameter:** `FString Challenge` (`DataChannel.h:156`).
- **Generation:** `Challenge = FString::Printf(TEXT("%08X"), FPlatformTime::Cycles())` —
  8 uppercase hex digits (`NetConnection.cpp:5557`).
- **State change:** after sending, the server sets the expected next client message to
  `NMT_Login` (`NetConnection.cpp:5558`) and flushes (`:5560`).
- **Source:** `NetConnection.h:1511-1515`; `NetConnection.cpp:5553-5566`; server call site
  `World.cpp:6397`.
- **Encryption variant:** `SendChallengeControlMessage(const FEncryptionKeyResponse&)` waits for
  the game's key response. On success it enables encryption (first sending `NMT_EncryptionAck`
  (21, no params) from the server, `NetConnection.cpp:826-850`) and then sends the challenge. On
  failure it sends `NMT_Failure` (6, `FString`) and closes (`NetConnection.cpp:5568-5592`).
- **Client handling** (`PendingNetGame.cpp:282-344`):
  - stores the challenge string in `Connection->Challenge` (`:285`);
  - builds the login URL (see step 9);
  - sets `Connection->ClientResponse = TEXT("0")` (`:331`) and sends `NMT_Login` (`:335`).

#### Step 9 — Client → Server: `NMT_Login` (5) `[S]`

- **Direction:** client → server.
- **Message:** `NMT_Login` (type 5).
- **Wire parameters, in order** (`DataChannel.h:158`), as sent on the client:

  | # | Type | Value | Evidence |
  |---|---|---|---|
  | 1 | `FString` | `Connection->ClientResponse`, literal `"0"` | `PendingNetGame.cpp:331,335`; received into `Connection->ClientResponse` `World.cpp:6467` |
  | 2 | `FString` | login URL (options/portal only) | `PendingNetGame.cpp:332,335`; received into `Connection->RequestURL` `World.cpp:6462,6467` |
  | 3 | `FUniqueNetIdRepl` | `Connection->PlayerId` = `LocalPlayer->GetPreferredUniqueNetId()` | `PendingNetGame.cpp:318,335`; received into `UniqueIdRepl` `World.cpp:6460,6467` |
  | 4 | `FString` | online platform name (`GameInstance::GetOnlinePlatformName()`) | `PendingNetGame.cpp:321-333,335`; received into `OnlinePlatformName` `World.cpp:6461,6467` |

- **What the login URL contains** (`PendingNetGame.cpp:287-332`):
  - starts from the pending `URL` with `Host` emptied, `Port` set to the protocol default,
    `Map` emptied (`:287-290`);
  - removes any `game=` option (`:292-298`);
  - adds `Name=<nickname>` if the local player has one (`:303-308`);
  - appends `LocalPlayer->GetGameLoginOptions()` verbatim (`:310-315`); the base
    implementation returns an empty string (`LocalPlayer.h:495`). Any auth-ticket parameters a
    game wants would live in this game-specific string.
  - serialized with `PartialURL.ToString()` (`:332`).
- **Auth ticket `[U]` `[F]`:** a whole-checkout search for `AuthTicket` returns **zero matches**
  in `ue-source` (and none in the Fortnite SDK dump either). The engine has no named auth-ticket
  field, does not parse one, and does not validate one. The only engine-side authentication
  hooks are `AGameModeBase::PreLogin` → `UOnlineEngineInterface::IsCompatibleUniqueNetId` and
  `GameSession->ApproveLogin(Options)` (`GameModeBase.cpp:674-688`), and the same
  `ApproveLogin` in `Login` (`GameModeBase.cpp:705`). The options string is opaque to the
  engine; Fortnite's ticket/pretext is game/backend-specific and unknown here.
- **Server handling** (`World.cpp:6457-6535`):
  - `Bunch.ArMaxSerializeSize += 16 MiB` "to accommodate extremely large Fortnite join URL's",
    then restored after the read (`World.cpp:6464-6470`). `[F]` This is a Fortnite-motivated
    engine change: the join URL is expected to be very large.
  - Only the part after the URL's `?`/`#` is used (`:6474-6477`, `:6505-6507`).
  - It parses the URL (`FURL InURL`, `:6486`; invalid URL → `Bunch.SetError()` `:6488-6495`),
    forces the server-computed `SplitscreenCount` option (`:6497-6503`; clients cannot spoof it),
    stores `Connection->PlayerId = UniqueIdRepl` (`:6510`) and the platform name (`:6513`),
    then calls `AGameModeBase::PreLoginAsync` with the options after `?` (`:6516-6526`).
  - `ClientResponse` is received into the connection but **not compared** with
    `Connection->Challenge` anywhere in `World.cpp`. `NetDriver.h:145` still describes the flow
    as "verifies challenge data", but the 5.4 implementation in this checkout does not do it in
    `NotifyControlMessage`. The challenge is effectively a legacy token the client must be sent
    (it waits for `NMT_Challenge` before sending login), not a server-side check.

#### Step 10 — Server: `PreLogin` `[S]`

- **Direction:** server internal.
- **Calls:** `AGameModeBase::PreLoginAsync(Options, Address, UniqueId, OnComplete)`
  (`World.cpp:6521`), default implementation calls `PreLogin` (`GameModeBase.cpp:690-695`).
  `PreLogin` checks the unique-id type, calls `GameSession->ApproveLogin(Options)`, and
  broadcasts `GameModePreLoginEvent` (`GameModeBase.cpp:674-688`).
- **Completion:** `UWorld::PreLoginComplete` (`World.cpp:6731-6740`) calls
  `PreLoginCheckError` then `WelcomePlayer`.
- **On rejection:** `PreLoginCheckError` sends `NMT_Failure` (`FString`) and closes with
  `PreLoginFailure` (`World.cpp:6706-6729`, send at `:6719`).
- **Async caveat:** `PreLoginAsync` must call `OnComplete` or the connection hangs/times out
  (`GameModeBase.h:297-303`).

#### Step 11 — Server → Client: `NMT_Welcome` (1) `[S]`

- **Direction:** server → client.
- **Message:** `NMT_Welcome` (type 1).
- **Wire parameters, in order** (`DataChannel.h:154`): `FString Map`, `FString Game`,
  `FString Redirect`.
- **Server construction** (`UWorld::WelcomePlayer`, `World.cpp:6179-6243`):
  - `Map`: if a seamless travel is in progress, the destination map name, else
    `CurrentLevel->GetOutermost()->GetName()` (`:6189-6199`); a `GameInstance` may rewrite it
    via `ModifyClientTravelLevelURL` (`:6201-6204`).
  - `Game`: `AuthorityGameMode->GetClass()->GetPathName()` (`:6210`).
  - `Redirect`: filled by `AGameModeBase::GameWelcomePlayer(Connection, RedirectURL)` (`:6211`);
    the base implementation is empty (`GameModeBase.cpp:669-672`).
  - Send at `:6214`, flush `:6238`, reset `QueuedBits` `:6241`, set
    `EClientLoginState::Welcomed` `:6242`.
  - Optional `NMT_NetPing` messages are sent between Welcome and flush when the server is
    configured with ping addresses (`World.cpp:6216-6235`).
- **Client handling** (`PendingNetGame.cpp:345-384`):
  - `FNetControlMessage<NMT_Welcome>::Receive(Bunch, URL.Map, GameName, RedirectURL)` (`:351`)
    captures the map string directly into the pending URL.
  - Re-parses it as `FURL TempURL(&DefaultURL, *URL.Map, TRAVEL_Partial)`; replaces `URL.Map`
    with the parsed map, sets `URL.RedirectURL`, appends parsed options
    (`PendingNetGame.cpp:357-364`).
  - Adds `game=<GameName>` as a URL option (`:366-369`).
  - Sends `NMT_Netspeed` (`:372`) and sets `bSuccessfullyConnected = true` (`:376`).

#### Step 12 — Client: load the map, then send `NMT_Join` `[S]`

- **Direction:** client internal.
- **Map load** (`UEngine::TickWorldTravel`, `UnrealEngine.cpp:14890-14939`):
  - conditions: `bSuccessfullyConnected && !bSentJoinRequest && !bLoadedMapSuccessfully &&
    !DelayPendingNetGameTravel()` (`:14898`);
  - validates the map name (`MakeSureMapNameIsValid`, `:14905`);
  - `LoadMap(Context, PendingNetGame->URL, PendingNetGame, Error)` (`:14915`);
  - `PendingNetGame->LoadMapCompleted(...)` (`:14919`, implementation `PendingNetGame.cpp:188-197`).
  - Once loaded and `!DelayCompletionOfPendingNetGameTravel()`, calls `TravelCompleted`
    (`UnrealEngine.cpp:14933-14938`).
- **Join send:** `UPendingNetGame::TravelCompleted` calls `SendJoin()` (`PendingNetGame.cpp:206-207`);
  `SendJoin` sets `bSentJoinRequest = true` and sends `NMT_Join`
  (`PendingNetGame.cpp:546-552`).
- **Delaying hooks:** `UGameInstance::DelayPendingNetGameTravel` /
  `DelayCompletionOfPendingNetGameTravel` (`GameInstance.h:584-595`).

#### Step 13 — Client → Server: `NMT_Netspeed` (4) `[S]`

- **Direction:** client → server.
- **Message:** `NMT_Netspeed` (type 4).
- **Wire parameter:** `int32 Rate` (`DataChannel.h:157`).
- **Client send:** `FNetControlMessage<NMT_Netspeed>::Send(Connection, Connection->CurrentNetSpeed)`
  immediately after `NMT_Welcome` (`PendingNetGame.cpp:371-372`).
- **Server handling** (`World.cpp:6437-6448`):
  `Connection->CurrentNetSpeed = FMath::Clamp(Rate, 1800, NetDriver->MaxClientRate)`
  (`:6443`), logged at `:6444`.
- **Driver defaults:** `MaxInternetClientRate = 10000`, `MaxClientRate = 15000`
  (`NetDriver.cpp:494-497`; members `NetDriver.h:873,877`).

#### Step 14 — Client → Server: `NMT_Join` (9) `[S]`

- **Direction:** client → server.
- **Message:** `NMT_Join` (type 9).
- **Wire parameters:** **none** (`DataChannel.h:160`). There is no join string in UE 5.4.
  Everything the client says about the join was already sent in `NMT_Login`'s URL.
- **Sent by:** `UPendingNetGame::SendJoin` (`PendingNetGame.cpp:546-552`), tracked by
  `bSentJoinRequest` (`PendingNetGame.h:77`).
- **Preconditions:** server sent `NMT_Welcome` (`EClientLoginState::Welcomed`,
  `NetConnection.h:119`), the client loaded the map and completed travel
  (`UnrealEngine.cpp:14933-14938`).

#### Step 15 — Server: process `NMT_Join` `[S]`

`UWorld::NotifyControlMessage` case `NMT_Join` (`World.cpp:6536-6599`):

1. Only acts if `Connection->PlayerController == NULL` (`:6538`).
2. Rebuilds `FURL InURL(NULL, *Connection->RequestURL, TRAVEL_Absolute)` from the URL stored at
   login (`:6544`); invalid URL → `Bunch.SetError()` (`:6546-6551`).
3. `Connection->PlayerController = SpawnPlayActor(Connection, ROLE_AutonomousProxy, InURL,
   Connection->PlayerId, ErrorMsg)` (`:6553`).
4. On failure: `SendCloseReason(JoinFailure)`, `NMT_Failure(ErrorMsg)`, flush, close
   (`:6554-6564`).
5. On success: `SetClientLoginState(EClientLoginState::ReceivedJoin)` (`:6571`); if a seamless
   travel is in progress or the client has not loaded the current world, `ClientTravel` to the
   right map (`:6573-6592`); reset `QueuedBits` (`:6595`).

#### Step 16 — `SpawnPlayActor` → `Login` → `PostLogin` `[S]`

`UWorld::SpawnPlayActor` (`LevelActor.cpp:1027-1066`):

1. Builds the option string from `InURL.Op` as `?opt1?opt2...` (`:1032-1037`).
2. `GameMode->Login(NewPlayer, RemoteRole, *InURL.Portal, Options, UniqueId, Error)` (`:1042`);
   null result → return (`:1043-1047`).
3. Sets `NetPlayerIndex` (`:1052`), `SetRole(ROLE_Authority)` (`:1053`),
   `SetReplicates(RemoteRole != ROLE_None)` (`:1054`), `SetAutonomousProxy(true)` for
   `ROLE_AutonomousProxy` (`:1055-1058`), `SetPlayer(NewPlayer)` (`:1059`).
4. Calls `GameMode->PostLogin(NewPlayerController)` (`:1060`).

`AGameModeBase::Login` (`GameModeBase.cpp:697-729`):
- null `GameSession` → error (`:699-703`);
- `GameSession->ApproveLogin(Options)` (`:705-709`);
- `SpawnPlayerController(RemoteRole, Options)` (`:711`, `:731-742` →
  `SpawnPlayerControllerCommon` `:756-775`, which spawns the PC actor);
- `InitNewPlayer(PC, UniqueId, Options, Portal)` (`:721`, implementation `:777-814`:
  requires a `PlayerState` (`:782-785`), `GameSession->RegisterPlayer` (`:788`),
  `UpdatePlayerStartSpot` (`:792`), spectator handling (`:798-802`), player name (`:805-811`)).

`AGameModeBase::PostLogin` (`GameModeBase.cpp:1006-1041`):
1. `GenericPlayerInitialization(NewPlayer)` (`:1010`, implementation `:978-1004`:
   `InitializeHUDForPlayer` → `ClientSetHUD` (`:894-898`), mute list/voice
   (`:986-991`), `ReplicateStreamingStatus` → `ClientUpdateMultipleLevelsStreamingStatus` +
   `ClientFlushLevelStreaming` (`:911-976`), cinematic mode).
2. `NewPlayer->ClientCapBandwidth(NewPlayer->Player->CurrentNetSpeed)` (`:1016`).
3. `MustSpectate` → `ClientGotoState(NAME_Spectating)` (`:1018-1021`).
4. `GameSession->PostLogin` (`:1032-1035`).
5. `DispatchPostLogin` (`:1037`, implementation `:1043-1052`: `K2_PostLogin`, event,
   `OnPostLogin`).
6. `HandleStartingNewPlayer(NewPlayer)` (`:1040`).

`AGameMode::PostLogin` override (`GameMode.cpp:91-118`) updates player counts
(`NumPlayers`/`NumSpectators`/`NumTravellingPlayers`), saves the player's network address in the
PlayerState (`:110-112`), and tries to match a reconnecting player to an inactive PlayerState
(`FindInactivePlayer`, `:115`) before calling `Super::PostLogin` (`:117`).

#### Step 17 — `HandleStartingNewPlayer` → `RestartPlayer` → possession `[S]`

- **Base path** (`GameModeBase.cpp`):
  - `HandleStartingNewPlayer_Implementation` (`:1071-1079`): if not `bStartPlayersAsSpectators`,
    not `MustSpectate`, and `PlayerCanRestart` → `RestartPlayer`.
  - `PlayerCanRestart` (`:1206-1215`) ends with `Player->CanRestartPlayer()`
    (`PlayerController.h:2002-2004`).
  - `RestartPlayer` (`:1244-1265`) → `FindPlayerStart` (`:1152+`) →
    `RestartPlayerAtPlayerStart` (`:1267-1316`):
    - `SpawnDefaultPawnFor` (`:1298`, implementation `:1217-1226` →
      `SpawnDefaultPawnAtTransform` `:1228-1240`);
    - `NewPlayer->SetPawn(NewPawn)` (`:1301`);
    - `FinishRestartPlayer` (`:1314`).
  - `FinishRestartPlayer` (`:1365-1387`): `NewPlayer->Possess(NewPlayer->GetPawn())` (`:1367`),
    `ClientSetRotation(Pawn rotation, true)` (`:1377`), `SetControlRotation` (`:1381`),
    `SetPlayerDefaults` (`:1383`), `K2_OnRestartPlayer` (`:1385`).
- **GameMode path** (`GameMode.cpp`):
  - `HandleStartingNewPlayer_Implementation` (`:526-546`): if the match is in progress and
    `PlayerCanRestart` → `RestartPlayer`; else if `WaitingToStart` and `ReadyToStartMatch` →
    `StartMatch`.
  - `PlayerCanRestart_Implementation` (`:548-556`) requires `IsMatchInProgress()`.
- **Possession** (`Controller.cpp`):
  - `AController::Possess` (`:304-338`) → `OnPossess` (`:340-368`):
    `InPawn->PossessedBy(this)` (`:361`), `SetPawn` (`:362`), `SetControlRotation` (`:365`),
    `Pawn->DispatchRestart(false)` (`:367`).
  - `APawn::PossessedBy` (`Pawn.cpp:636`); `DispatchRestart` (`Pawn.cpp:503-516`) calls
    `Restart()` or, with `bCallClientRestart`, `PawnClientRestart()` (`:466-495`, which sets up
    input and camera on the local controller).
- **PlayerController override** (`PlayerController.cpp`):
  - `APlayerController::OnPossess` (`:832-886`): `PawnToPossess->PossessedBy(this)` (`:849`),
    `SetControlRotation` (`:852`), `SetPawn` (`:854`), `Pawn->DispatchRestart(false)`
    (`:872-875`), `ClientRestart(GetPawn())` (`:877`), `ChangeState(NAME_Playing)` (`:879`),
    camera management (`:880-884`).
  - `ClientRestart` is a Reliable Client RPC (`PlayerController.h:1163-1168`); implementation
    `PlayerController.cpp:783-828`.

#### Step 18 — Client receives the PlayerController channel and binds it `[S]`

- **Direction:** server → client (actor replication).
- **Mechanism:** the PlayerController is replicated as an actor; the connection's owning actor
  is `OwningActor` (`NetConnection.h:309-311`), and `UPlayer::PlayerController` is the
  controller slot (`Player.h:23`).
- **Actor-channel bunch layout** (`ActorChannel.h:52-75`): spawn info (actor class, location,
  rotation), NetGUID assignments, content chunks (`NetGUID ObjRef` per replicating object),
  properties, RPCs, end tag.
- **Client bind:** `UNetConnection::HandleClientPlayer` (`NetConnection.h:998`;
  `NetConnection.cpp:4711-4801`):
  - destroys/swaps the placeholder local PC (`:4722-4742`);
  - `PC->SetRole(ROLE_AutonomousProxy)` (`:4747`), `PC->NetConnection = NetConnection`
    (`:4748`), `PC->SetPlayer(LocalPlayer)` (`:4749`);
  - `SetConnectionState(USOCK_Open)` (`:4752`), `PlayerController = PC; OwningActor = PC`
    (`:4753-4754`);
  - sends `ServerUpdateMultipleLevelsVisibility` for already-loaded sublevels (`:4766-4786`);
  - sends split-screen `SendSplitJoin` for extra local players (`:4788-4798`).
- **GameState/PlayerState:** both are actor-replicated too (`GameStateBase.h:27-55`;
  `PlayerState.h:36-56`). The PlayerState is spawned server-side in
  `APlayerController::PostInitializeComponents` → `InitPlayerState`
  (`PlayerController.cpp:1028-1036`; `Controller.cpp:585-628`), and `ClientInitialize` just
  sets the owner on the client (`PlayerState.cpp:185-188`).

#### Step 19 — Client `ClientRestart` and the possession ack `[S]`

- **Server → Client:** `ClientRestart(APawn*)` (`PlayerController.h:1168`) → implementation
  `PlayerController.cpp:783-828`:
  - `ResetIgnoreInputFlags`, `AcknowledgedPawn = NULL`, `SetPawn(NewPawn)` (`:787-790`);
  - tear-off pawn path (`:791-797`);
  - null pawn → `ServerCheckClientPossessionReliable()` (`:799-804`);
  - `AcknowledgePossession(GetPawn())` (`:808`);
  - set `Pawn->Controller = this` and notify if changed (`:810-816`);
  - `GetPawn()->DispatchRestart(true)` (`:817`) → `PawnClientRestart` (`Pawn.cpp:466-495`);
  - `ChangeState(NAME_Playing)` + camera on non-authority (`:819-827`).
- **Client → Server:** `AcknowledgePossession(APawn*)` (`PlayerController.h:1982`;
  `PlayerController.cpp:888-899`) sets `AcknowledgedPawn`, recalculates eye height and calls
  `ServerAcknowledgePossession(P)` (`:897`).
- **`ServerAcknowledgePossession`** is a Reliable Server, WithValidation RPC
  (`PlayerController.h:1461-1463`); implementation `PlayerController.cpp:1282-1298`
  (sets server `AcknowledgedPawn`, optional prediction reset), validation `:1300-1308`.
- **Other server RPCs:** `ServerRestartPlayer` (`PlayerController.h:1484-1486`;
  `PlayerController.cpp:3269+`), `ServerCheckClientPossession*`
  (`PlayerController.h:1495-1501`).

#### Step 20 — Match start / client begins play `[S]`

- **Server:** `AGameMode::StartMatch` (`GameMode.cpp:186-201`, calls
  `SetMatchState(InProgress)` at `:200`; `SetMatchState` implementation `:327`); `HandleMatchHasStarted` (`GameMode.cpp:203-225`) restarts players
  without pawns (`:207-215`), blocks until streaming completes (`:218`), then
  `NotifyBeginPlay`/`NotifyMatchStarted` (`:220-224`).
- **Match states:** `EnteringMap`, `WaitingToStart`, `InProgress`, `WaitingPostMatch`,
  `LeavingMap`, `Aborted` (`GameMode.h:16-27`).
- **Client notification:** `AGameStateBase::HandleBeginPlay` sets `bReplicatedHasBegunPlay`
  (`GameStateBase.cpp:223-229`); on the client `OnRep_ReplicatedHasBegunPlay`
  (`GameStateBase.cpp:214-221`) calls `NotifyBeginPlay`/`NotifyMatchStarted`.
- **Time sync:** `ReplicatedWorldTimeSecondsDouble` and
  `OnRep_ReplicatedWorldTimeSecondsDouble` (`GameStateBase.h:150-160`).
- **GameState replicated at join:** `GameModeClass` (`GameStateBase.h:42-43`),
  `SpectatorClass` (`:50-51`), `PlayerArray` (`:54-55`).
- **Fortnite:** the match may not start on join (lobby / aircraft / warmup phases), and the
  in-game map may be entered long after the join handshake. `[U]`

---

## 3. Ordering constraints

| Client sends | Server must already have sent / done | Source |
|---|---|---|
| stateless InitialPacket | server listening | `NetDriver.h:102-106` |
| stateless Response | Challenge (matching timestamp/cookie) | `StatelessConnectHandlerComponent.cpp:1331-1381` |
| `NMT_Hello` | stateless Ack, `UNetConnection` created, control channel 0 open | `NetDriver.cpp:6338-6398,7577-7589`; `DataChannel.h:111-119` |
| `NMT_Login` | `NMT_Challenge`; `ExpectedClientLoginMsgType == NMT_Login` | `NetConnection.cpp:5558`; `World.cpp:6336-6343` |
| `NMT_Netspeed` | `NMT_Welcome` | `PendingNetGame.cpp:371-372` |
| `NMT_Join` | `NMT_Welcome`, map loaded, travel completed | `PendingNetGame.cpp:546-552`; `UnrealEngine.cpp:14933-14938` |
| (server spawns PC) | `NMT_Join`, `ClientLoginState == Welcomed` | `World.cpp:6536-6571`; `NetConnection.h:119-120` |
| `ServerAcknowledgePossession` | `ClientRestart` / pawn possessed | `PlayerController.cpp:783-828,888-899` |

No requirement was found that `NMT_Netspeed` must arrive before `NMT_Join`: the server handles
them independently (`World.cpp:6437-6448`, `:6536-6599`). `ExpectedClientLoginMsgType` only
constrains the sequence assignments that exist in this checkout (`NMT_Login` after
`NMT_Challenge`, `NetConnection.cpp:5558`).

---

## 4. Control message wire reference

### 4.1 The NMT message table `[S]`

From `DataChannel.h:153-199`. The message index is a `uint8` at the start of the control-channel
bunch payload. Parameter types are serialized in order (`DataChannel.h:70-88`).

| Id | Name | Parameters (in order) |
|---|---|---|
| 0 | Hello | `uint8`, `uint32`, `FString`, `uint16` |
| 1 | Welcome | `FString`, `FString`, `FString` |
| 2 | Upgrade | `uint32`, `uint16` |
| 3 | Challenge | `FString` |
| 4 | Netspeed | `int32` |
| 5 | Login | `FString`, `FString`, `FUniqueNetIdRepl`, `FString` |
| 6 | Failure | `FString` |
| 9 | Join | (none) |
| 10 | JoinSplit | `FString`, `FUniqueNetIdRepl` |
| 12 | Skip | `FGuid` |
| 13 | Abort | `FGuid` |
| 15 | PCSwap | `int32` |
| 16 | ActorChannelFailure | `int32` |
| 17 | DebugText | `FString` |
| 18 | NetGUIDAssign | `FNetworkGUID`, `FString` |
| 19 | SecurityViolation | `FString` |
| 20 | GameSpecific | `uint8`, `FString` |
| 21 | EncryptionAck | (none) |
| 22 | DestructionInfo | (none) |
| 23 | CloseReason | `FString` |
| 24 | NetPing | `ENetPingControlMessage`, `FString` |
| 25 | BeaconWelcome | (none) |
| 26 | BeaconJoin | `FString`, `FUniqueNetIdRepl` |
| 27 | BeaconAssignGUID | `FNetworkGUID` |
| 28 | BeaconNetGUIDAck | `FString` |
| 29 | IrisProtocolMismatch | `uint64` |
| 30 | IrisNetRefHandleError | `uint32`, `uint64` |

Ids 7, 8, 11 and 14 are not defined. Unknown registered types are eaten by
`UControlChannel::ReceivedBunch` (`DataChannel.cpp:1894-1979`); an unregistered type closes the
connection (`:1970-1978`).

### 4.2 Serialization primitives `[S]`

| Type | Encoding | Source |
|---|---|---|
| `uint8`, `uint16`, `uint32`, `int32`, `uint64` | `FArchive` fixed-width integer serialization; platform-endianness (little-endian on Windows/x64) | `Archive.h:1401,1461`; `Archive.cpp:1282-1285`; `String.cpp.inl:1752` asserts little-endian |
| packed int | 7 data bits per byte, low bit = "more" flag | `FArchive::SerializeIntPacked` `Archive.cpp:1287-1327` |
| packed int64 | same scheme, up to 10 bytes | `FArchive::SerializeIntPacked64` `Archive.cpp:1329-1369` |
| `FString` | `int32` length, then characters; length is the count including the NUL terminator; negative length = UTF-16 (UCS2), positive = ANSI; empty strings are still length-prefixed | `String.cpp.inl:1754-1928` (load `:1763-1871`, save `:1876-1913`) |
| `FGuid` | 4 x `uint32` (`A`, `B`, `C`, `D`) | `Guid.cpp:544-547` |
| `FNetworkGUID` | `uint64 ObjectId` via `SerializeIntPacked64`; low bit = static NetGUID | `NetworkGuid.h:11-45`, `:69-72`, `:111-119` |
| `FUniqueNetIdRepl` | flag byte with type hash in the top 5 bits; V1 encoded/unencoded or V2 account id | `OnlineReplStructs.cpp:27-47`, `:104-312` |

`FUniqueNetIdRepl` detail (`OnlineReplStructs.cpp`):

- One `uint8` header: bits 0-2 are `IsEncoded`/`IsEmpty`/`IsPadded`, bits 3-7 are the type hash
  (`EUniqueIdEncodingFlags`, `:27-47`; `TypeHash_Other = 31`, `TypeHash_V2 = 30`, `:49-52`).
- Empty/invalid: only the header byte, with `IsEncoded | IsEmpty` (`:115-136`).
- V1 encoded: optional `FString` type name when type hash is 31, then `uint8 EncodedSize`, then
  `EncodedSize` bytes of hex-decoded id (`:138-228`, `:314-393`).
- V1 unencoded: optional type name, then the id as `FString` (`:395-445`).
- V2: header, then `EOnlineServices` (enum, `Ar <<`), then `TArray<uint8>`
  (`:230-246`, `:447-457`).

### 4.3 Bunch framing on a connection `[S]`

Read order in `UNetConnection::ReceivedPacket` (`NetConnection.cpp:3170-3403`):

1. `bControl` — 1 bit (`:3186`)
2. if `bControl`: `bOpen` — 1 bit (`:3188`)
3. if `bControl`: `bClose` — 1 bit (`:3189`)
4. if `bClose`: `CloseReason` — `ReadInt(EChannelCloseReason::MAX)` (`:3198`)
5. `bIsReplicationPaused` — 1 bit, deprecated but still on the wire (`:3204`)
6. `bReliable` — 1 bit (`:3206`)
7. `ChIndex` — `SerializeIntPacked` (`:3215-3227`; packed format `Archive.cpp:1287-1327`)
8. `bHasPackageMapExports` — 1 bit (`:3283`)
9. `bHasMustBeMappedGUIDs` — 1 bit (`:3284`)
10. `bPartial` — 1 bit (`:3285`)
11. if reliable: `ChSequence` — `ReadInt(MAX_CHSEQUENCE)` (`:3297`)
12. if partial: `bPartialInitial` 1 bit, `bPartialFinal` 1 bit (`:3310-3311`)
13. if open or reliable: channel name via `UPackageMap::StaticSerializeName` (`:3334`)
14. `BunchDataBits` — `ReadInt(MaxPacket * 8)` (`:3365`)
15. bunch payload (`:3393`)

Control messages are bunches on `ChIndex 0` with channel name `NAME_Control`
(`DataChannel.h:111-118`; `NetConnection.cpp:3318-3326` legacy channel-type mapping,
`:3334` name serialization).

### 4.4 Packet header `[S]`

`FNetPacketNotify::WriteHeader`/`ReadHeader` (`NetPacketNotify.cpp:201-251`):

- Packed `uint32` (`NetPacketNotify.cpp:169-197`):
  - bits 0-3: `HistoryWordCount - 1` (4 bits)
  - bits 4-17: `AckedSeq` (14 bits)
  - bits 18-31: `Seq` (14 bits)
- Ack history: `HistoryWordCount` words of `SequenceHistoryT` bits (`NetPacketNotify.h:41-44`,
  `NetPacketNotify.cpp:227,246`).
- UE 5.4 (`FEngineNetworkCustomVersion::JitterInHeader`) adds, after the header:
  `bHasPacketInfoPayload` 1 bit, and if set, `PacketJitterClockTimeMS` serialized with
  `SerializeInt(MaxJitterClockTimeValue + 1)` (`NetConnection.cpp:2876-2907`).
- Then bunches follow (`NetConnection.cpp:3170`).

---

## 5. Connection state machine

### 5.1 `EClientLoginState` (server-side per connection) `[S]`

From `NetConnection.h:113-122`:

| Value | Name | Meaning |
|---|---|---|
| 0 | Invalid | not a client or uninitialized |
| 1 | LoggingIn | client is logging in |
| 2 | Welcomed | told client to load map; expects `NMT_Join` |
| 3 | ReceivedJoin | `NMT_Join` received and a PlayerController has been created |
| 4 | CleanedUp | connection abandoned/terminated |

Transitions go through `SetClientLoginState` (`NetConnection.cpp:5162-5186`), which enables
Iris replication on `ReceivedJoin` (`:5174-5183`). The verified transition in this checkout:
`Welcomed` at `World.cpp:6242`, `ReceivedJoin` at `World.cpp:6571`, `CleanedUp` at
`NetConnection.cpp:1343`.

### 5.2 `ExpectedClientLoginMsgType` `[S]`

Tracks the next expected control message (`NetConnection.h:438`), set via
`SetExpectedClientLoginMsgType` (`NetConnection.cpp:5189-5209`), validated by
`IsClientMsgTypeValid` (`:5211-5236`). The only verified assignment is `NMT_Login` after
`NMT_Challenge` (`NetConnection.cpp:5558`). The initial value is set outside the files read
here; the server rejects any mismatch while `ClientLoginState == LoggingIn`
(`NetConnection.cpp:5214-5222`).

### 5.3 `EConnectionState` `[S]`

`USOCK_Invalid`, `USOCK_Closed`, `USOCK_Pending`, `USOCK_Open` (`NetConnection.h:92-98`).
The client connection becomes `USOCK_Open` when the PlayerController is bound
(`NetConnection.cpp:4752`).

---

## 6. Minimal server checklist (implementation order)

1. Bind UDP, load channel definitions, ensure control channel index 0. `[H]` socket layer;
   `[S]` `NetDriver.cpp:675-716`
2. Implement the stateless handshake (Initial → Challenge → Response → Ack), HMAC-SHA1 cookies,
   rotating secrets. `[S]` `StatelessConnectHandlerComponent.cpp:465-611,1726-1770`
3. Create a connection object per verified address, open the control channel(s)
   (`bInitialServer`). `[H]` `UIpNetDriver`; `[S]` `NetDriver.cpp:6338-6398,7577-7589`
4. Parse control bunches: `uint8` message type + parameters. `[S]` `DataChannel.h:94-138`;
   `DataChannel.cpp:1708-1999`
5. Receive `NMT_Hello`, compatibility-check, reply `NMT_Challenge`. `[S]`
   `World.cpp:6347-6435`; `NetConnection.cpp:5553-5566`
6. Receive `NMT_Login`, normalize the URL, run `PreLogin`. `[S]` `World.cpp:6457-6535`;
   `GameModeBase.cpp:674-695`
7. Send `NMT_Welcome(map, game, redirect)`, mark the connection `Welcomed`. `[S]`
   `World.cpp:6179-6243`
8. Accept `NMT_Netspeed` and clamp the rate. `[S]` `World.cpp:6437-6448`
9. Receive `NMT_Join`, spawn the PlayerController and run the login chain. `[S]`
   `World.cpp:6536-6599`; `LevelActor.cpp:1027-1066`; `GameModeBase.cpp:697-729,1006-1041,1071-1079,1244-1387`
10. Replicate GameState, PlayerState, PlayerController, Pawn; send `ClientRestart(Pawn)`.
    `[S]` `PlayerController.cpp:783-828,832-886`
11. Receive `ServerAcknowledgePossession(Pawn)`. `[S]` `PlayerController.cpp:888-899,1282-1308`
12. Start the match and replicate GameState begun-play/time. `[S]` `GameMode.cpp:186-225`;
    `GameStateBase.cpp:214-229`

---

## 7. What the engine flow does *not* include

- **No join payload.** `NMT_Join` is zero-parameter (`DataChannel.h:160`). There is no join
  string in UE 5.4. The control channel reads messages until the bunch ends
  (`DataChannel.cpp:1729`), so any extra bytes would be interpreted as another message type.
- **No map download in the control flow.** `NMT_Welcome` carries a redirect URL; package
  downloading is a separate system (`FURL::RedirectURL`, `EngineBaseTypes.h:713-715`).
- **No challenge verification in the login handler.** The challenge is generated and sent
  (`NetConnection.cpp:5553-5566`), the client stores it and replies with a constant `"0"`
  (`PendingNetGame.cpp:285,331`), and `World.cpp:6457-6535` never compares them. (Game code or
  an encryption component could still inspect `ClientResponse`; the engine handler does not.)
- **No auth-ticket handling.** See step 9. `AuthTicket` appears nowhere in the checkout.
- **No encryption in the base flow.** `NMT_EncryptionAck` only appears when an encryption
  PacketHandler component is active (`NetConnection.cpp:826-850`; `NetworkDelegates.h:88-159`;
  encryption components exist under `Engine/Source/Runtime/PacketHandlers/EncryptionComponents`).
- **No authentication.** `PreLogin`/`Login` are game overrides (`GameModeBase.cpp:674-729`).
  Fortnite's authentication lives in its backend/session services, not the engine.

### 7.1 Named functions from the task brief and where they were found

| Function | Status |
|---|---|
| `UWorld::NotifyControlMessage` | **Found** `World.cpp:6260-6704` (server cases `Hello` `:6347`, `Netspeed` `:6437`, `Login` `:6457`, `Join` `:6536`, `JoinSplit` `:6600`, `PCSwap` `:6661`). |
| `UNetConnection::SendLogin` | **Not found in this checkout.** Neither declaration nor definition appears here; this checkout's `NetConnection.cpp` does not contain every function of the upstream file (the base `InitRemoteConnection` implementation is likewise absent). The client-side login send that *is* present is `FNetControlMessage<NMT_Login>::Send(...)` in `UPendingNetGame::NotifyControlMessage`, `PendingNetGame.cpp:335`. |
| `UWorld::WelcomePlayer` | **Found** `World.cpp:6179-6243`. |
| `AGameModeBase::GameWelcomePlayer` | **Found** `GameModeBase.cpp:669-672` (empty base implementation; fills the redirect URL in game subclasses). |
| `UPendingNetGame::NotifyControlMessage` | **Found** `PendingNetGame.cpp:225-419`. |
| `UPendingNetGame::SendInitialJoin` | **Found** `PendingNetGame.cpp:109-164`. |
| `UPendingNetGame::SendJoin` | **Found** `PendingNetGame.cpp:546-552`. |
| `UWorld::SpawnPlayActor` | **Found** `LevelActor.cpp:1021-1066`. |
| `AGameModeBase::Login` / `PostLogin` / `HandleStartingNewPlayer` / `RestartPlayer` | **Found** `GameModeBase.cpp:697-729`, `:1006-1041`, `:1071-1079`, `:1244-1387`. |
| `UControlChannel::ReceivedBunch` | **Found** `DataChannel.cpp:1708-1999`. |

## 8. Fortnite-specific unknowns

Marked `[U]` unless noted.

1. **Map string and game name in `NMT_Welcome`.** The engine sends the server's current level
   package name and the GameMode class path (`World.cpp:6198-6214`). Which map the Fortnite
   client is sent, and what its `Game` field contains, is server-side game code: `[F]` `[U]`.
   (The SDK dump in this repo is headers-only and does not reveal the live protocol.)
2. **The join URL contents.** The engine explicitly enlarges the string limit for "extremely
   large Fortnite join URL's" (`World.cpp:6464-6465`) `[F]`, but what Fortnite packs into it
   (playlist, session id, matchmaking info, tickets) is `[U]`.
3. **Auth ticket.** No `AuthTicket` symbol exists in `ue-source` or the SDK dump. How Fortnite
   authenticates a joining client (ticket, token, backend session) is `[U]` `[F]`.
4. **Challenge response.** The stock UE client sends `"0"` (`PendingNetGame.cpp:331`). Whether
   the Fortnite client sends something different, and whether a Fortnite server would check it,
   is `[U]` `[F]`.
5. **Encryption policy.** Whether Fortnite requires an encryption PacketHandler, and when
   `NMT_EncryptionAck` is sent/expected (`NetConnection.cpp:826-850,5568-5592`). `[U]`
6. **Custom GameMode/PlayerController classes and RPCs.** Fortnite uses its own subclasses
   (`AFortGameModeAthena`, `AFortPlayerControllerZone`, …). The SDK dump references e.g.
   `FortPlayerControllerZone::ClientOnPawnSpawned` and
   `PlayerController::ClientRestart/ClientGotoState/ServerAcknowledgePossession`
   (`sdk-28.30/dump/Engine_classes.h`, `sdk-28.30/dump/FortniteGame_classes.h`). The SDK is not
   engine source and does not reveal the wire protocol or call order. `[U]`
7. **Replication-system choice.** Whether Fortnite uses Iris (`UE_WITH_IRIS`) or the legacy
   `FObjectReplicator` path. UE 5.4 supports both (`NetConnection.cpp:5174-5183`;
   `ActorChannel.h:52-75`). `[U]`
8. **Version / CL compatibility.** The engine network version, checksum, handshake version and
   network features Fortnite's build uses (`FNetworkVersion::GetLocalNetworkVersion`,
   `StatelessConnectHandlerComponent.cpp:689,1688`). `[U]`
9. **Matchmaking/session layer.** How the client obtains the game server address, playlist,
   MMR and session token before `NMT_Hello`. Fortnite backend, not engine. `[U]`
10. **Post-join game-specific messages.** `NMT_GameSpecific` (20, `uint8 + FString`) is a generic
    hook (`DataChannel.h:169`; `DataChannel.cpp:1796-1816`; `GameInstance.h:545-550`), and
    Fortnite may add more control messages above id 30. Content unknown. `[U]`

---

## 9. Source index

| Topic | File:line |
|---|---|
| NMT message ids and parameter types | `Engine/Source/Runtime/Engine/Public/Net/DataChannel.h:153-199` |
| Control message send/receive mechanics | `Engine/Source/Runtime/Engine/Public/Net/DataChannel.h:33-138` |
| Control channel dispatch | `Engine/Source/Runtime/Engine/Private/DataChannel.cpp:1708-1999` |
| High-level handshake narrative | `Engine/Source/Runtime/Engine/Classes/Engine/NetDriver.h:126-158` |
| Server `NotifyControlMessage` (Hello/Login/Netspeed/Join) | `Engine/Source/Runtime/Engine/Private/World.cpp:6260-6704` |
| `WelcomePlayer` / `NMT_Welcome` | `Engine/Source/Runtime/Engine/Private/World.cpp:6179-6243` |
| `PreLoginComplete` / failure | `Engine/Source/Runtime/Engine/Private/World.cpp:6706-6740` |
| Client pending-net-game handlers | `Engine/Source/Runtime/Engine/Private/PendingNetGame.cpp:109-419,546-552` |
| Client map load / travel completion | `Engine/Source/Runtime/Engine/Private/UnrealEngine.cpp:14890-14939` |
| `SpawnPlayActor` | `Engine/Source/Runtime/Engine/Private/LevelActor.cpp:1021-1066` |
| GameModeBase login API | `Engine/Source/Runtime/Engine/Private/GameModeBase.cpp:669-814,894-1004,1006-1079,1096-1387` |
| GameMode match state | `Engine/Source/Runtime/Engine/Private/GameMode.cpp:91-118,132-225,526-556` |
| PlayerController possession / restart | `Engine/Source/Runtime/Engine/Private/PlayerController.cpp:764-899,1282-1308,1814-1821` |
| Controller possess | `Engine/Source/Runtime/Engine/Private/Controller.cpp:304-403,585-628` |
| Pawn restart | `Engine/Source/Runtime/Engine/Private/Pawn.cpp:466-516,636,859` |
| GameState begin-play replication | `Engine/Source/Runtime/Engine/Private/GameStateBase.cpp:214-229` |
| PlayerState init | `Engine/Source/Runtime/Engine/Private/PlayerState.cpp:185-188` |
| Unique net id serialization | `Engine/Source/Runtime/Engine/Private/OnlineReplStructs.cpp:27-312` |
| FURL fields | `Engine/Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h:690-822` |
| NetConnection state and members | `Engine/Source/Runtime/Engine/Classes/Engine/NetConnection.h:92-122,309-438,1277-1327,1511-1515` |
| Challenge generation | `Engine/Source/Runtime/Engine/Private/NetConnection.cpp:5553-5592` |
| Login-state helpers | `Engine/Source/Runtime/Engine/Private/NetConnection.cpp:5162-5236` |
| Client binds PlayerController | `Engine/Source/Runtime/Engine/Private/NetConnection.cpp:4711-4801` |
| Bunch parse order | `Engine/Source/Runtime/Engine/Private/NetConnection.cpp:3170-3403` |
| Channel creation | `Engine/Source/Runtime/Engine/Private/NetConnection.cpp:4204-4250` |
| Connection add / initial channels | `Engine/Source/Runtime/Engine/Private/NetDriver.cpp:6338-6398,7563-7589` |
| Channel definitions | `Engine/Source/Runtime/Engine/Private/NetDriver.cpp:675-716` |
| Net-rate defaults | `Engine/Source/Runtime/Engine/Private/NetDriver.cpp:494-497` |
| Connectionless handler setup | `Engine/Source/Runtime/Engine/Private/NetDriver.cpp:1926-1955` |
| Stateless handshake protocol | `Engine/Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp:35-198,465-698,1266-1580,1726-1794` |
| Handshake enums and constants | `Engine/Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h:21-70,533-536` |
| Packet header | `Engine/Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp:169-251` |
| Actor channel layout | `Engine/Source/Runtime/Engine/Classes/Engine/ActorChannel.h:46-75` |
| Bunch flags | `Engine/Source/Runtime/Engine/Public/Net/DataBunch.h:22-48,120-142,192-209` |
| Packed integer serialization | `Engine/Source/Runtime/Core/Private/Serialization/Archive.cpp:1287-1369` |
| FString serialization | `Engine/Source/Runtime/Core/Private/Containers/String.cpp.inl:1754-1928` |
| FGuid serialization | `Engine/Source/Runtime/Core/Private/Misc/Guid.cpp:544-547` |
| FNetworkGUID | `Engine/Source/Runtime/Core/Public/Misc/NetworkGuid.h:11-119` |
