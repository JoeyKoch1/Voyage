# SDK Join Map — Fortnite 28.30

> Source dump: `C:\Users\joey.koch\ProjectReaper\sdk-28.30\dump` (Dumper-7 style C++ headers: `Engine_classes.h`, `Engine_struct.h`, `FortniteGame_classes.h`, `FortniteGame_struct.h`, `OnlineSubsystemUtils_*`, `Lobby_*`, `MeshNetwork_*`, …)
> Purpose: everything a game-server implementation needs to know about the **login → reservation → join → possession → spawn** path in 28.30.
> Generated: 2026-12-18

## How to read this document

- **Offsets are absolute and in hex**, exactly as printed by the dumper (`// 0xabc(0x10)` = offset `0xabc`, size `0x10`). They are offsets on the *final* class, not relative to the declaring base.
- **Direction** comes from the RPC flags: `NetServer` = client → server, `NetClient` = server → client, `NetMulticast` = server → all clients.
- **Reliability**: a flag list containing `NetReliable` means reliable; otherwise unreliable. `NetValidate` means the RPC has a validation function on the server side.
- **Rep hint** column: `OnRep_*` means the dump shows a RepNotify handler for that property (strong evidence it is replicated). A dash **does not** mean "not replicated" — Dumper-7 does not print replication flags, only surviving members and functions.
- Classes are `A*` (actors) or `U*` (UObjects) as usual.
- The dump is **sparse**: Dumper-7 only emits members that survive; large stretches are `char pad_…` filler. Anything not listed here simply isn't exposed by the dump.

---

## 1. Join path at a glance (28.30)

The names and enums below are all present in the dump; the sequence is reconstructed from them.

1. **Matchmaking / MMS** (`UFortMatchmakingV2`, `AFortGameSessionDedicatedAthena`, `EMatchmakingV2State`):
   client obtains a session id + server address from the matchmaking service (`CallingMatchmakingService` → `FindingSessionId` → `ConnectToReservationBeaconForArbitratedWorldParty` → `JoinSession` → `Fork_ServerInitAndContent` → `WaitingForReadyToTravelToSession` → `AttemptToTravel`).
2. **Reservation beacon** (`AFortPartyBeaconClient` ↔ `AFortPartyBeaconHost` hosted by `AFortGameSession::ReservationBeaconHost`):
   the party reserves seats with `FPartyReservation` / `FPlayerReservation` payloads (optionally `FEmptyServerReservation` for an empty/private server). Server answers with `EPartyReservationResult`.
3. **Lobby beacon** (optional, `ALobbyBeaconClient` ↔ `ALobbyBeaconHost`/`ALobbyBeaconState`):
   `ServerLoginPlayer(SessionId, UniqueId, UrlString)` → `ClientLoginComplete(UniqueId, bWasSuccessful)` → `ClientJoinGame()`; join progress is tracked in `ELobbyBeaconJoinState` (`LobbyBeaconClient::LobbyJoinServerState` @ `0x331`).
4. **Client travel** to the game server (`APlayerController::ClientTravelInternal`, `ClientTravel`).
5. **UNetDriver accepts the connection** (`UNetDriver::ClientConnections` @ `0xc8`); `UNetConnection::PlayerId` (`FUniqueNetIdRepl`) is populated by the native login handshake.
6. **PostLogin → PlayerController/PlayerState/Pawn creation** (`AGameModeBase::PlayerControllerClass` @ `0x2b0`, `PlayerStateClass` @ `0x2b8`, `DefaultPawnClass` @ `0x2c8`, `GameSession` @ `0x2e8`; `AGameModeBase::RestartPlayer` / `SpawnDefaultPawnFor`).
7. **Possession handshake**:
   `ServerRestartPlayer` (client→server) → spawn pawn → `Possess` → `ClientRestart(APawn)` (server→client) → `ServerAcknowledgePossession(APawn)` (client→server).
8. **Fortnite readiness gates**:
   `ServerNotifyLoadedWorld` → `ServerSetClientHasFinishedLoading` / `ServerClientPawnLoaded` → `OnRep_bHasServerFinishedLoading` → `ClientOnPawnSpawned` → `ServerReadyToStartMatch` → `AFortPlayerState` flags (`bIsReadyToContinue`, `bHasFinishedLoading`, `bHasStartedPlaying`) → match intro (`ServerSetInAircraft`).

> **Important:** the actual UE login handshake (`Login`, `Welcome`, `NetSpeed`, encryption challenge, etc.) is native and **not present in this dump**. A server implementation must reproduce standard UE net-protocol behaviour for this build independently of the SDK dump.

---

## 2. Engine networking core

### 2.1 UNetConnection

`Engine.NetConnection` — size `0x1e00`, inherited `0x48` from `UPlayer`.

| Member | Type | Offset | Size | Rep hint |
|---|---|---|---|---|
| `Children` | `TArray<UChildConnection*>` | `0x48` | `0x10` | — |
| `Driver` | `UNetDriver*` | `0x58` | `0x08` | — |
| `PackageMapClass` | `UPackageMap*` | `0x60` | `0x08` | — |
| `PackageMap` | `UPackageMap*` | `0x68` | `0x08` | — |
| `OpenChannels` | `TArray<UChannel*>` | `0x70` | `0x10` | — |
| `SentTemporaries` | `TArray<AActor*>` | `0x80` | `0x10` | — |
| `ViewTarget` | `AActor*` | `0x90` | `0x08` | — |
| `OwningActor` | `AActor*` | `0x98` | `0x08` | — |
| `MaxPacket` | `int32_t` | `0xa0` | `0x04` | — |
| `InternalAck` | `char : 1` | `0xa4` | `0x01` | — |
| `PlayerId` | `FUniqueNetIdRepl` | `0x160` | `0x30` | — |
| `LastReceiveTime` | `double` | `0x1d8` | `0x08` | — |
| `DefaultMaxChannelSize` | `int32_t` | `0x13b8` | `0x04` | — |
| `ChannelsToTick` | `TArray<UChannel*>` | `0x16f0` | `0x10` | — |

**RPCs exposed by the dump:** none. The connection-level login RPCs are native and stripped.

### 2.2 UNetDriver

`Engine.NetDriver` — size `0x7d8`, inherited `0x28` from `UObject`.

| Member | Type | Offset | Size | Rep hint |
|---|---|---|---|---|
| `NetConnectionClassName` | `FString` | `0x30` | `0x10` | config |
| `ReplicationDriverClassName` | `FString` | `0x40` | `0x10` | config |
| `ReplicationBridgeClassName` | `FString` | `0x50` | `0x10` | config |
| `ReplicationSystemConfig` | `FNetDriverReplicationSystemConfig` | `0x60` | `0x10` | config |
| `MaxDownloadSize` | `int32_t` | `0x70` | `0x04` | config |
| `bClampListenServerTickRate` | `char : 1` | `0x74` | `0x01` | config |
| `NetServerMaxTickRate` | `int32_t` | `0x78` | `0x04` | config |
| `MaxNetTickRate` | `int32_t` | `0x98` | `0x04` | config |
| `MaxInternetClientRate` | `int32_t` | `0x9c` | `0x04` | config |
| `MaxClientRate` | `int32_t` | `0xa0` | `0x04` | config |
| `ServerTravelPause` | `float` | `0xa4` | `0x04` | — |
| `SpawnPrioritySeconds` | `float` | `0xa8` | `0x04` | — |
| `RelevantTimeout` | `float` | `0xac` | `0x04` | — |
| `KeepAliveTime` | `float` | `0xb0` | `0x04` | — |
| **`InitialConnectTimeout`** | `float` | **`0xb4`** | `0x04` | — |
| **`ConnectionTimeout`** | `float` | **`0xb8`** | `0x04` | — |
| `TimeoutMultiplierForUnoptimizedBuilds` | `float` | `0xbc` | `0x04` | — |
| `ServerConnection` | `UNetConnection*` | `0xc0` | `0x08` | — |
| **`ClientConnections`** | `TArray<UNetConnection*>` | **`0xc8`** | `0x10` | — |
| `RecentlyDisconnectedTrackingTime` | `int32_t` | `0x138` | `0x04` | — |
| **`World`** | `UWorld*` | **`0x178`** | `0x08` | — |
| `WorldPackage` | `UPackage*` | `0x180` | `0x08` | — |
| `NetConnectionClass` | `ClassPtrProperty` | `0x1a8` | `0x08` | config |
| `ReplicationDriverClass` | `ClassPtrProperty` | `0x1b0` | `0x08` | config |
| `ReplicationBridgeClass` | `ClassPtrProperty` | `0x1b8` | `0x08` | config |
| `NetDriverName` | `FName` | `0x1d0` | `0x04` | — |
| `ChannelDefinitions` | `TArray<FChannelDefinition>` | `0x1d8` | `0x10` | — |
| `ChannelDefinitionMap` | `TMap<FName, FChannelDefinition>` | `0x1e8` | `0x50` | — |
| `ActorChannelPool` | `TArray<UChannel*>` | `0x238` | `0x10` | — |
| `bNoTimeouts` | `char : 1` | `0x261` | `0x01` | config |
| `ReplicationDriver` | `UReplicationDriver*` | `0x740` | `0x08` | — |

**RPCs exposed by the dump:** none.

### 2.3 UWorld

`Engine.World` — size `0x8f0`, inherited `0x28` from `UObject`.

| Member | Type | Offset | Size | Rep hint |
|---|---|---|---|---|
| `PersistentLevel` | `ULevel*` | `0x30` | `0x08` | — |
| **`NetDriver`** | `UNetDriver*` | **`0x38`** | `0x08` | — |
| `NetworkManager` | `AGameNetworkManager*` | `0x58` | `0x08` | — |
| `StreamingLevels` | `TArray<ULevelStreaming*>` | `0x88` | `0x10` | — |
| **`AuthorityGameMode`** | `AGameModeBase*` | **`0x150`** | `0x08` | — |
| **`GameState`** | `AGameStateBase*` | **`0x158`** | `0x08` | — |
| `Levels` | `TArray<ULevel*>` | `0x170` | `0x10` | — |
| `LevelCollections` | `TArray<FLevelCollection>` | `0x180` | `0x10` | — |
| **`OwningGameInstance`** | `UGameInstance*` | **`0x1d0`** | `0x08` | — |
| `WorldComposition` | `UWorldComposition*` | `0x720` | `0x08` | — |
| `ContentBundleManager` | `UContentBundleManager*` | `0x728` | `0x08` | — |

Non-RPC helpers: `K2_GetWorldSettings()`, `GetDataLayerManager()`, `HandleTimelineScrubbed()`.

### 2.4 UPendingNetGame

`Engine.PendingNetGame` — size `0xc0`, inherited `0x28` from `UObject`.

| Member | Type | Offset | Size |
|---|---|---|---|
| `NetDriver` | `UNetDriver*` | `0x30` | `0x08` |
| `DemoNetDriver` | `UDemoNetDriver*` | `0x38` | `0x08` |

---

## 3. Game mode & session

### 3.1 AGameModeBase

`Engine.GameModeBase` — size `0x330`, inherited `0x290` from `AInfo`.

| Member | Type | Offset | Size | Rep hint |
|---|---|---|---|---|
| `OptionsString` | `FString` | `0x290` | `0x10` | — |
| **`GameSessionClass`** | `AGameSession*` | **`0x2a0`** | `0x08` | class default |
| `GameStateClass` | `AGameStateBase*` | `0x2a8` | `0x08` | class default |
| **`PlayerControllerClass`** | `APlayerController*` | **`0x2b0`** | `0x08` | class default |
| **`PlayerStateClass`** | `APlayerState*` | **`0x2b8`** | `0x08` | class default |
| `HUDClass` | `AHUD*` | `0x2c0` | `0x08` | class default |
| **`DefaultPawnClass`** | `APawn*` | **`0x2c8`** | `0x08` | class default |
| `SpectatorClass` | `ASpectatorPawn*` | `0x2d0` | `0x08` | class default |
| `ReplaySpectatorPlayerControllerClass` | `APlayerController*` | `0x2d8` | `0x08` | class default |
| `ServerStatReplicatorClass` | `AServerStatReplicator*` | `0x2e0` | `0x08` | class default |
| **`GameSession`** | `AGameSession*` | **`0x2e8`** | `0x08` | — |
| `GameState` | `AGameStateBase*` | `0x2f0` | `0x08` | — |
| `ServerStatReplicator` | `AServerStatReplicator*` | `0x2f8` | `0x08` | — |
| `DefaultPlayerName` | `FText` | `0x300` | `0x18` | — |
| `bUseSeamlessTravel` | `char : 1` | `0x318` | `0x01` | config |
| `bStartPlayersAsSpectators` | `char : 1` | `0x318` | `0x01` | config |
| `bPauseable` | `char : 1` | `0x318` | `0x01` | config |
| `GameNetDriverReplicationSystem` | `EReplicationSystem` | `0x31c` | `0x01` | config |

Join-relevant **native** functions (not RPCs): `PostLogin` is not exposed by name, but the dump carries `HandleStartingNewPlayer(APlayerController*)`, `RestartPlayer(AController*)`, `RestartPlayerAtPlayerStart(AController*, AActor*)`, `RestartPlayerAtTransform(AController*, FTransform&)`, `SpawnDefaultPawnFor(AController*, AActor*)`, `SpawnDefaultPawnAtTransform(AController*, FTransform&)`, `PlayerCanRestart(APlayerController*)`, `MustSpectate(APlayerController*)`, `ChoosePlayerStart(AController*)`, `FindPlayerStart(AController*, FString)`, `K2_PostLogin(APlayerController*)`, `K2_OnLogout(AController*)`, `InitializeHUDForPlayer(APlayerController*)`, `ChangeName(AController*, FString, bool)`.

### 3.2 AGameMode (inherited context)

`Engine.GameMode` — size `0x378`, inherited `0x330` from `AGameModeBase`.

| Member | Type | Offset | Size |
|---|---|---|---|
| **`MatchState`** | `FName` | **`0x330`** | `0x04` |
| `bDelayedStart` | `char : 1` | `0x334` | `0x01` |
| `NumSpectators` | `int32_t` | `0x338` | `0x04` |
| `NumPlayers` | `int32_t` | `0x33c` | `0x04` |
| `NumBots` | `int32_t` | `0x340` | `0x04` |
| `MinRespawnDelay` | `float` | `0x344` | `0x04` |
| `NumTravellingPlayers` | `int32_t` | `0x348` | `0x04` |
| `InactivePlayerArray` | `TArray<APlayerState*>` | `0x358` | `0x10` |
| `InactivePlayerStateLifeSpan` | `float` | `0x368` | `0x04` |
| `MaxInactivePlayers` | `int32_t` | `0x36c` | `0x04` |

Functions: `StartMatch()`, `RestartGame()`, `ReadyToStartMatch()`, `ReadyToEndMatch()`, `IsMatchInProgress()`, `GetMatchState()`, `EndMatch()`, `AbortMatch()`.

### 3.3 AGameSession

`Engine.GameSession` — size `0x2a8`, inherited `0x290` from `AInfo`.

| Member | Type | Offset | Size |
|---|---|---|---|
| `MaxSpectators` | `int32_t` | `0x290` | `0x04` |
| `MaxPlayers` | `int32_t` | `0x294` | `0x04` |
| `MaxPartySize` | `int32_t` | `0x298` | `0x04` |
| `MaxSplitscreensPerConnection` | `char` | `0x29c` | `0x01` |
| `bRequiresPushToTalk` | `bool` | `0x29d` | `0x01` |
| `SessionName` | `FName` | `0x2a0` | `0x04` |

No RPCs in the dump.

### 3.4 AFortGameModeAthena (+ inherited Fortnite chain)

Chain (abbreviated): `AFortGameModeAthena` → `AFortGamePvPBase` → `AFortGameModeZone` → `AFortGameMode_InGame` → … → `AFortGameMode` → `AFortGameModeBase` → `AFGF_GameMode` → `AGameMode` → `AGameModeBase`.
`AFortGameModeAthena` size `0x1570`, inherited `0xc00` from `AFortGamePvPBase`. `AFortGameMode` size `0x7c0`, inherited `0x3d0`.

| Member | Type | Offset | Size | Declared in |
|---|---|---|---|---|
| `bSendPreLoginAnalyticsOnSuccess` | `bool` | `0x46a` | `0x01` | `AFortGameMode` |
| **`FortGameSession`** | `AFortGameSession*` | **`0x4a0`** | `0x08` | `AFortGameMode` |
| `GameModeSessionString` | `FString` | `0x4a8` | `0x10` | `AFortGameMode` |
| `DefaultPawnClassStringRef` | `TSoftClassPtr<UObject>` | `0x4c0` | `0x20` | `AFortGameMode` |
| `bOverrideRotationOnRestartPlayer` | `bool` | `0x550` | `0x01` | `AFortGameMode` |
| `bWorldIsReady` | `char : 1` | `0x55c` | `0x01` | `AFortGameMode` |
| `bTheaterDataIsReady` | `char : 1` | `0x55c` | `0x01` | `AFortGameMode` |
| `ConnectedPlayerControllers` | `TArray<AFortPlayerControllerGameplay*>` | `0x750` | `0x10` | `AFortGameMode` |
| `bRequireEditorSessionTokens` | `bool` | `0xc91` | `0x01` | `AFortGameModeAthena` |
| **`InventoryHandleLoginTimeoutSeconds`** | `float` | **`0xc98`** | `0x04` | `AFortGameModeAthena` |
| `bUseSkydiveLeader` | `bool` | `0xd90` | `0x01` | `AFortGameModeAthena` |
| `bUseSkydiveLeaderInSplitScreen` | `bool` | `0xd91` | `0x01` | `AFortGameModeAthena` |
| **`OverloadedInitialConnectTimeout`** | `float` | **`0xd94`** | `0x04` | `AFortGameModeAthena` |
| `FailedToStartMatchTimeout` | `float` | `0xd98` | `0x04` | `AFortGameModeAthena` |
| `OrphanedServerCheckTime` | `float` | `0xda8` | `0x04` | `AFortGameModeAthena` |
| `bAlwaysIncludeDisconnectedTeammates` | `bool` | `0xf38` | `0x01` | `AFortGameModeAthena` |
| `bIncludeDisconnectedTeammatesFromAircraftPhase` | `bool` | `0xf39` | `0x01` | `AFortGameModeAthena` |
| `ForceKickAfterDeathMode` | `EForceKickAfterDeathMode` | `0xf68` | `0x01` | `AFortGameModeAthena` |
| `ForceKickAfterDeathTime` | `float` | `0xf6c` | `0x04` | `AFortGameModeAthena` |
| **`MaxPlayerCount`** | `int32_t` | **`0xfd0`** | `0x04` | `AFortGameModeAthena` |
| **`AlivePlayers`** | `TArray<AFortPlayerControllerAthena*>` | **`0xfd8`** | `0x10` | `AFortGameModeAthena` |
| `AliveBots` | `TArray<AFortAthenaAIBotController*>` | `0xfe8` | `0x10` | `AFortGameModeAthena` |
| `TeamAlivePlayers` | `TArray<int32_t>` | `0xff8` | `0x10` | `AFortGameModeAthena` |
| **`WarmupRequiredPlayerCount`** | `int32_t` | **`0x100c`** | `0x04` | `AFortGameModeAthena` |
| `EndGameKickPlayersDelay_NoIGMM` | `float` | `0x1010` | `0x04` | `AFortGameModeAthena` |
| `EndGameKickPlayersDelay_IGMM` | `float` | `0x1014` | `0x04` | `AFortGameModeAthena` |
| `LiveSpectators` | `TArray<AFortPlayerControllerSpectating*>` | `0x1040` | `0x10` | `AFortGameModeAthena` |
| `SpawningPolicyManager` | `AFortAthenaSpawningPolicyManager*` | `0x1300` | `0x08` | `AFortGameModeAthena` |

Join-relevant functions: `OnCheckForOrphanedServer(bool bFromPlayerLogout, bool bConsiderPendingPlayers)`, `OnEndGameKickPlayers()`, `GetSquadMembers(char, TArray<AFortPlayerStateAthena*>&)`, `DumpReservations()` (Exec, inherited).

**RPCs:** none exposed for this class.

### 3.5 AFortGameSession and dedicated-server session classes

`AFortGameSession` (`FortniteGame.FortGameSession`) — size `0x448`, inherited `0x2a8` from `AGameSession`. This is the object that **owns every beacon listener**.

| Member | Type | Offset | Size | Notes |
|---|---|---|---|---|
| `CurrentSessionParams` | `FFortHostSessionParams` | `0x2c8` | `0x08` | `FName SessionName` @ `0x00`, `int32 ControllerId` @ `0x04` |
| **`ReservationBeaconHostClass`** | `AOnlineBeaconHostObject*` | **`0x2e0`** | `0x08` | class of the party/reservation beacon |
| **`SpectatorBeaconHostClass`** | `AOnlineBeaconHostObject*` | **`0x2e8`** | `0x08` | class of the spectator beacon |
| **`ReservationBeaconHost`** | `AFortPartyBeaconHost*` | **`0x2f8`** | `0x08` | live party beacon |
| **`LobbyBeaconHost`** | `AFortLobbyBeaconHost*` | **`0x300`** | `0x08` | live lobby beacon |
| **`SpectatorBeaconHost`** | `AFortSpectatorBeaconHost*` | **`0x308`** | `0x08` | live spectator beacon |
| `DisconnectedPlayerReservations` | `TArray<FFortDisconnectedPlayerReservation>` | `0x310` | `0x10` | reconnect slots |
| `ContentBeaconHostV2ClassPath` | `FSoftClassPath` | `0x320` | `0x18` | content beacon class |
| **`ContentBeaconHostV2`** | `AContentBeaconHostObjectV2*` | **`0x338`** | `0x08` | content streaming beacon |
| `PlayersToRegister` | `TArray<FPlayerReservation>` | `0x340` | `0x10` | pending registrations |
| `BulkUnregisterTimerDelay` | `float` | `0x350` | `0x04` | — |
| `MaxBroadcasters` | `int32_t` | `0x354` | `0x04` | — |
| `DisconnectedReservationTimeout` | `float` | `0x368` | `0x04` | reconnect window |
| `bEnableMeshNetwork` | `bool` | `0x3a0` | `0x01` | mesh networking |
| `DisabledMeshNodeTypes` | `TArray<FString>` | `0x3a8` | `0x10` | — |
| `DisabledMeshRegions` | `TArray<FString>` | `0x3b8` | `0x10` | — |
| `MeshBeaconHost` | `AFortMeshBeaconHost*` | `0x3c8` | `0x08` | — |
| `MeshBeaconHostObject` | `AFortMeshBeaconHostObject*` | `0x3d0` | `0x08` | — |
| `MeshBeaconClient` | `AFortMeshBeaconClient*` | `0x3d8` | `0x08` | — |
| `RetryMeshConnectDelay` | `float` | `0x3e0` | `0x04` | — |
| `MaxMeshConnectDelay` | `float` | `0x3e4` | `0x04` | — |
| `MeshNetworkServerStatusEventRate` | `float` | `0x3e8` | `0x04` | — |
| `MeshNetworkGameFeaturePluginsToLoad` | `TArray<FMeshGamePluginEntry>` | `0x410` | `0x10` | — |

Functions: `DumpReservations()` (Exec, native, not an RPC).

`AFortGameSessionDedicated` — size `0x660`, inherited `0x448`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `bEnforceCrossplayRestrictions` | `bool` | `0x478` | `0x01` |
| `ReservationAbandonmentTime` | `float` | `0x4b8` | `0x04` |
| `ConsoleSessionRetryWaitSeconds` | `float` | `0x4f8` | `0x04` |
| `ServerManifestDestination` | `FString` | `0x528` | `0x10` |
| `HostAPIBaseUrl` | `FString` | `0x538` | `0x10` |
| `IdleResetShortTimer` | `float` | `0x5a8` | `0x04` |
| `ClientIdRestrictions` | `TArray<FClientIdRestrictions>` | `0x5c0` | `0x10` |
| `CalendarEventsRequiringNewForkedMasterProcess` | `TArray<FString>` | `0x638` | `0x10` |
| `bEnableWaitingForMatchAssignmentTimeout` | `bool` | `0x658` | `0x01` |
| `WaitingForMatchAssignmentRestartDelay` | `float` | `0x65c` | `0x04` |

`AFortGameSessionDedicatedAthena` — size `0xec8`, inherited `0x660`:

| Member | Type | Offset | Size | Notes |
|---|---|---|---|---|
| `bDownloadEventsAfterHotfixCheck` | `bool` | `0x898` | `0x01` | |
| `ReconnectToMMSDelay` | `float` | `0x89c` | `0x04` | |
| `MaxReconnectToMMSDelay` | `float` | `0x8a0` | `0x04` | |
| **`MMSVersionCompatability`** | `FString` | `0x8b0` | `0x10` | MMS protocol version |
| **`MMSTicketURLServer`** | `FString` | **`0x8c0`** | `0x10` | server-side MMS ticket endpoint |
| `MMSPingInterval` | `float` | `0x8d0` | `0x04` | |
| `QueryUserMode` | `int32_t` | `0x8d4` | `0x04` | |
| `bAutoConnectToMMS` | `bool` | `0x8d8` | `0x01` | |
| `bEnableMMSBackfill` | `bool` | `0x911` | `0x01` | |
| `bDisableBackfillDuringGracefulShutdown` | `bool` | `0x912` | `0x01` | |
| `DisabledPlaylistsDuringGracefulShutdown` | `TArray<FName>` | `0x918` | `0x10` | |
| `PostBackfillAssignmentUpdateDelay` | `float` | `0x92c` | `0x04` | |
| `bEnableReleaseAndWaitForInventories` | `bool` | `0xac0` | `0x01` | |
| `FullMeshRetryDelay` | `float` | `0xac4` | `0x04` | |
| `MeshNetworkGCTimerRate` | `float` | `0xac8` | `0x04` | |
| `MeshNetworkServerPerfTimerRate` | `float` | `0xacc` | `0x04` | |
| **`WorldSessionHeartbeatInterval`** | `float` | **`0xe48`** | `0x04` | keep-alive to backend |
| `WorldSessionHeartbeatRetryInterval` | `float` | `0xe4c` | `0x04` | |
| `WorldSessionHeartbeatRetryMax` | `uint32_t` | `0xe54` | `0x04` | |

Functions: `HandlePlaylistLoaded(FName, FGameplayTagContainer&)`, `HandlePlaylistInitialized(AFortGameModeAthena*)`, `HandleExitingSpawningStartup()`, `HandleAllPlaylistLevelsVisible()`.

---

## 4. Player controller / player state / pawn

### 4.1 APlayerController

`Engine.PlayerController` — size `0x6f8`, inherited `0x328` from `AController`.

Properties relevant to connection/login/possession:

| Member | Type | Offset | Size | Rep hint |
|---|---|---|---|---|
| **`Player`** | `UPlayer*` | **`0x330`** | `0x08` | — |
| **`AcknowledgedPawn`** | `APawn*` | **`0x338`** | `0x08` | — |
| `MyHUD` | `AHUD*` | `0x340` | `0x08` | — |
| `PlayerCameraManager` | `APlayerCameraManager*` | `0x348` | `0x08` | — |
| `PlayerCameraManagerClass` | `APlayerCameraManager*` | `0x350` | `0x08` | — |
| `ClientCap` | `int32_t` | `0x3f0` | `0x04` | — |
| `bPlayerIsWaiting` | `char : 1` | `0x4b0` | `0x01` | — |
| `NetPlayerIndex` | `char` | `0x4b4` | `0x01` | — |
| **`PendingSwapConnection`** | `UNetConnection*` | **`0x510`** | `0x08` | — |
| **`NetConnection`** | `UNetConnection*` | **`0x518`** | `0x08` | — |
| **`SeamlessTravelCount`** | `uint16_t` | **`0x580`** | `0x02` | — |
| **`LastCompletedSeamlessTravelCount`** | `uint16_t` | **`0x582`** | `0x02` | — |
| `SpectatorPawn` | `ASpectatorPawn*` | `0x6b0` | `0x08` | — |
| `bIsLocalPlayerController` | `bool` | `0x6bc` | `0x01` | — |
| `SpawnLocation` | `FVector` | `0x6c0` | `0x18` | — |

RPCs relevant to join/possession (all declared on `APlayerController`):

| RPC | Direction | Reliability | Flags / notes |
|---|---|---|---|
| `ServerRestartPlayer` | client → server | Reliable | `NetServer`, `NetValidate` — asks the server to restart/possess |
| `ServerAcknowledgePossession(APawn*)` | client → server | Reliable | `NetServer`, `NetValidate` — completes possession |
| `ServerCheckClientPossession` | client → server | Unreliable | `NetServer`, `NetValidate` |
| `ServerCheckClientPossessionReliable` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerNotifyLoadedWorld(FName WorldPackageName)` | client → server | Reliable | `NetServer`, `NetValidate` — map load done |
| `ServerChangeName(FString)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerSetSpectatorWaiting(bool)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerViewSelf(FViewTargetTransitionParams)` | client → server | Unreliable | `NetServer`, `NetValidate` |
| `ServerViewPrevPlayer` / `ServerViewNextPlayer` | client → server | Unreliable | `NetServer`, `NetValidate` |
| `ServerVerifyViewTarget` | client → server | Reliable | `NetServer`, `NetValidate` |
| **`ClientRestart(APawn*)`** | server → client | Reliable | `NetClient` — the pawn hand-off |
| `ClientRetryClientRestart(APawn*)` | server → client | Reliable | `NetClient` |
| `ClientWasKicked(FText KickReason)` | server → client | Reliable | `NetClient` |
| `ClientTravelInternal(FString URL, ETravelType, bool bSeamless, FGuid)` | server → client | Reliable | `NetClient` (`ClientTravel` itself is native/local) |
| `ClientStartOnlineSession` | server → client | Reliable | `NetClient` |
| `ClientEndOnlineSession` | server → client | Reliable | `NetClient` |
| `ClientSetSpectatorWaiting(bool)` | server → client | Reliable | `NetClient` |
| `ClientReturnToMainMenuWithTextReason(FText)` | server → client | Reliable | `NetClient` |
| `ClientSetHUD(AHUD*)` | server → client | Reliable | `NetClient` |
| `ClientGotoState(FName)` | server → client | Reliable | `NetClient` |
| `ClientReset` | server → client | Reliable | `NetClient` |
| `ClientRepObjRef(UObject*)` | server → client | Reliable | `NetClient` |
| `ClientCapBandwidth(int32_t)` | server → client | Reliable | `NetClient` |
| `ClientForceGarbageCollection` | server → client | Reliable | `NetClient` |
| `OnServerStartedVisualLogger(bool)` | server → client | Reliable | `NetClient` |

### 4.2 AController (possession context)

`Engine.Controller` — size `0x328`, inherited `0x290` from `AActor`.

| Member | Type | Offset | Size |
|---|---|---|---|
| **`PlayerState`** | `APlayerState*` | **`0x298`** | `0x08` |
| `OnPossessedPawnChanged` | `FMulticastInlineDelegate` | `0x2b8` | `0x10` |
| `StateName` | `FName` | `0x2c8` | `0x04` |
| **`Pawn`** | `APawn*` | **`0x2d0`** | `0x08` |
| `Character` | `ACharacter*` | `0x2e0` | `0x08` |
| `TransformComponent` | `USceneComponent*` | `0x2e8` | `0x08` |
| `ControlRotation` | `FRotator` | `0x308` | `0x18` |
| `bAttachToPawn` | `char : 1` | `0x320` | `0x01` |

RPCs: `ClientSetRotation(FRotator, bool)` and `ClientSetLocation(FVector, FRotator)` — both server → client, reliable, `NetClient`, `NetValidate`.
Authority functions: `Possess(APawn*)`, `UnPossess()`, `OnRep_Pawn()`, `OnRep_PlayerState()`.

### 4.3 AFortPlayerControllerAthena (+ Fortnite controller chain)

Chain: `AFortPlayerControllerAthena` → `AFortPlayerControllerZone` → `AFortPlayerControllerGameplay` → `AFortPlayerController` → `AFGF_PlayerController` → `APlayerController`.
Sizes: Athena `0x4b80` (inherited `0x3b30`), Zone `0x3b30` (inherited `0x3340`), Gameplay `0x3340` (inherited `0x2bf0`), FortPlayerController `0x2bf0` (inherited `0x750`), FGF `0x750` (inherited `0x6f8`).

Join/possession-relevant properties:

| Member | Type | Offset | Size | Declared in | Rep hint |
|---|---|---|---|---|---|
| `OnPlayerPawnPossessed` | `FMulticastInlineDelegate` | `0x780` | `0x10` | `AFortPlayerController` | — |
| `OnFortPawnChangedEvent` | `FMulticastInlineDelegate` | `0x838` | `0x10` | `AFortPlayerController` | — |
| `bInPossession` | `bool` | `0x959` | `0x01` | `AFortPlayerController` | — |
| `bFailedToRespawn` | `char : 1` | `0xa18` | `0x01` | `AFortPlayerController` | — |
| `bIsDisconnecting` | `char : 1` | `0xa18` | `0x01` | `AFortPlayerController` | — |
| `bIsBeingKicked` | `char : 1` | `0xa18` | `0x01` | `AFortPlayerController` | — |
| `bHasInitiallySpawned` | `char : 1` | `0xa18` | `0x01` | `AFortPlayerController` | — |
| `bAssignedStartSpawn` | `char : 1` | `0xa18` | `0x01` | `AFortPlayerController` | — |
| `bReadyToStartMatch` | `char : 1` | `0xa18` | `0x01` | `AFortPlayerController` | — |
| `bClientPawnIsLoaded` | `char : 1` | `0xa18` | `0x01` | `AFortPlayerController` | — |
| `SpawnLoc` | `FVector` | `0xa20` | `0x18` | `AFortPlayerController` | — |
| `NumPreviousSpawns` | `int32_t` | `0xa38` | `0x04` | `AFortPlayerController` | — |
| **`MyFortPawn`** | `AFortPlayerPawn*` | **`0xab0`** | `0x08` | `AFortPlayerController` | — |
| `CachedFortPawn` | `AFortPawn*` | `0xab8` | `0x08` | `AFortPlayerController` | — |
| **`bHasClientFinishedLoading`** | `bool` | **`0xad0`** | `0x01` | `AFortPlayerController` | — |
| **`bHasServerFinishedLoading`** | `bool` | **`0xad1`** | `0x01` | `AFortPlayerController` | `OnRep_bHasServerFinishedLoading` |
| `bIsClientTimingOut` | `bool` | `0xf5d` | `0x01` | `AFortPlayerController` | — |
| `ClientTimeoutBlockInputTime` | `float` | `0xf60` | `0x04` | `AFortPlayerController` | — |
| **`MyPlayerInfo`** | `UFortRegisteredPlayerInfo*` | **`0x21e8`** | `0x08` | `AFortPlayerController` | — |
| **`PendingClientRestartPawn`** | `APawn*` | **`0x2ba8`** | `0x08` | `AFortPlayerController` | — |
| `PlayerToSpectateOnDeath` | `APawn*` | `0x33b0` | `0x08` | `AFortPlayerControllerZone` | — |
| `bClientNotifiedOfPawnDied` | `bool` | `0x3740` | `0x01` | `AFortPlayerControllerZone` | — |
| `OnPossessedPawnDied` | `FMulticastInlineDelegate` | `0x3760` | `0x10` | `AFortPlayerControllerZone` | — |
| `RejoinablePartyMembers` | `TArray<FUniqueNetIdRepl>` | `0x3858` | `0x10` | `AFortPlayerControllerZone` | — |
| `VoiceChatChannel` | `FString` | `0x38b8` | `0x10` | `AFortPlayerControllerZone` | `OnRep_VoiceChatChannel` |
| `VoiceChatCachedTokenLifetimeSeconds` | `float` | `0x3958` | `0x04` | `AFortPlayerControllerZone` | — |
| **`DisconnectedPawn`** | `AFortPlayerPawn*` | **`0x3cf8`** | `0x08` | `AFortPlayerControllerAthena` | — |
| **`PreviousPawn`** | `AFortPlayerPawn*` | **`0x3d00`** | `0x08` | `AFortPlayerControllerAthena` | — |
| `bReplicateViewTargetInventory` | `bool` | `0x3d08` | `0x01` | `AFortPlayerControllerAthena` | — |
| `bHasHadValidPawn` | `char : 1` | `0x3d09` | `0x01` | `AFortPlayerControllerAthena` | — |
| `LevelStreamRequestHandshakeState` | `FLevelStreamRequestHandshakeState` | `0x3eb8` | `0x01` | `AFortPlayerControllerAthena` | — |
| `bEnableBroadcastRemoteClientInfo` | `bool` | `0x4251` | `0x01` | `AFortPlayerControllerAthena` | — |
| `BroadcastRemoteClientInfo` | `AFortBroadcastRemoteClientInfo*` | `0x4258` | `0x08` | `AFortPlayerControllerAthena` | — |
| `bIgnoreSpectatorViewRotation` | `bool` | `0x4b78` | `0x01` | `AFortPlayerControllerAthena` | — |

Join/possession-relevant RPCs across the chain:

| RPC | Direction | Reliability | Declared in | Flags |
|---|---|---|---|---|
| **`ServerSetClientHasFinishedLoading(bool)`** | client → server | Reliable | `AFortPlayerController` | `NetServer` |
| **`ServerClientPawnLoaded(bool)`** | client → server | Reliable | `AFortPlayerController` | `NetServer` |
| **`ServerReadyToStartMatch()`** | client → server | Reliable | `AFortPlayerController` | `NetServer` |
| `ServerSetReadyToContinue(bool, EFortGameplayState, bool)` | client → server | Reliable | `AFortPlayerController` | `NetServer` |
| `ServerLoadingScreenDropped()` | client → server | Reliable | `AFortPlayerController` | `NetServer` |
| `ServerReturnToMainMenu()` | client → server | Reliable | `AFortPlayerController` | `NetServer` |
| `ServerKickPlayer(FUniqueNetIdRepl, FText)` | client → server | Reliable | `AFortPlayerController` | `NetServer` |
| **`ClientOnGenericPlayerInitialization()`** | server → client | Reliable | `AFortPlayerController` | `NetClient` |
| **`ClientRegisterWithParty()`** | server → client | Reliable | `AFortPlayerController` | `NetClient` |
| `ClientJoinConsoleSession(FString)` | server → client | Reliable | `AFortPlayerController` | `NetClient`, `NetValidate` |
| `ClientEndGameKick()` | server → client | Reliable | `AFortPlayerController` | `NetClient` |
| `ProcessMcpProfileUpdate(FProfileUpdate)` | server → client | Reliable | `AFortPlayerController` | `NetClient` |
| `ClientSetInviteFlags(FJoinabilitySettings)` | server → client | Reliable | `AFortPlayerController` | `NetClient` |
| `ClientSetSpectatorCamera(FVector, FRotator)` | server → client | Reliable | `AFortPlayerController` | `NetClient` |
| **`ClientOnPawnSpawned()`** | server → client | Reliable | `AFortPlayerControllerZone` | `NetClient` |
| `ServerSendPartyJoinInfoToPlayer(FUniqueNetIdRepl, FString)` | client → server | Reliable | `AFortPlayerControllerZone` | `NetServer` |
| `ClientSendPartyJoinInfoToPlayer(FString)` | server → client | Reliable | `AFortPlayerControllerZone` | `NetClient` |
| `ServerVoiceChatRequestJoinToken(int32, FString)` | client → server | Reliable | `AFortPlayerControllerZone` | `NetServer` |
| `ClientVoiceChatSendJoinToken(int32, bool, FString, FString, FString)` | server → client | Reliable | `AFortPlayerControllerZone` | `NetClient` |
| `ServerSpectatePlayerState(AFortPlayerStateZone*, bool)` | client → server | Reliable | `AFortPlayerControllerZone` | `NetServer`, `NetValidate` |
| `ServerSpectateActor(AActor*, bool)` | client → server | Reliable | `AFortPlayerControllerZone` | `NetServer`, `NetValidate` |
| `ServerSendLoadoutConfig(int32, TArray<char>)` | client → server | Reliable | `AFortPlayerControllerZone` | `NetServer` |
| `ClientAckLoadoutConfig(int32)` | server → client | Reliable | `AFortPlayerControllerZone` | `NetClient` |
| **`ServerSetTeam(char)`** | client → server | Reliable | `AFortPlayerControllerAthena` | `NetServer`, `NetValidate` |
| **`ServerSetCosmeticLoadout(FFortAthenaLoadout, bool)`** | client → server | Reliable | `AFortPlayerControllerAthena` | `NetServer` |
| `ServerSetMultiProductCosmeticLoadout(FCosmeticLoadout)` | client → server | Reliable | `AFortPlayerControllerAthena` | `NetServer` |
| **`ClientSendStateEncryptionKey(FPlayerStateEncryptionKey)`** | server → client | Reliable | `AFortPlayerControllerAthena` | `NetClient` |
| `ClientReportPhaseFound(FString)` | server → client | Reliable | `AFortPlayerControllerAthena` | `NetClient` |
| `ClientRequestLevelStreamingHandshake()` | server → client | Reliable | `AFortPlayerControllerAthena` | `NetClient` |
| `ServerUpdateLevelStreamingHandshakeData(bool)` | client → server | Reliable | `AFortPlayerControllerAthena` | `NetServer`, `NetValidate` |
| `ServerClientIsReadyToRespawn()` | client → server | Reliable | `AFortPlayerControllerAthena` | `NetServer`, `NetValidate` |
| `ClientStartRespawnPreparation(...)` | server → client | Reliable | `AFortPlayerControllerAthena` | `NetClient` |
| `ClientNotifyAbortRespawn()` | server → client | Reliable | `AFortPlayerControllerAthena` | `NetClient` |
| `ServerFriendGameMemberAdded(AFortPlayerStateAthena*, bool)` | client → server | Reliable | `AFortPlayerControllerAthena` | `NetServer` |
| `OnPostGameForced()` | client → server | Reliable | `AFortPlayerControllerAthena` | `NetServer`, `NetValidate` |

### 4.4 APlayerState

`Engine.PlayerState` — size `0x348`, inherited `0x290` from `AInfo`.

| Member | Type | Offset | Size | Rep hint |
|---|---|---|---|---|
| `Score` | `float` | `0x290` | `0x04` | `OnRep_Score` |
| **`PlayerId`** | `int32_t` | **`0x294`** | `0x04` | `OnRep_PlayerId` |
| `CompressedPing` | `char` | `0x298` | `0x01` | — |
| `bShouldUpdateReplicatedPing` | `char : 1` | `0x29a` | `0x01` | — |
| `bIsSpectator` | `char : 1` | `0x29a` | `0x01` | — |
| `bOnlySpectator` | `char : 1` | `0x29a` | `0x01` | — |
| `bIsABot` | `char : 1` | `0x29a` | `0x01` | — |
| `bIsInactive` | `char : 1` | `0x29a` | `0x01` | `OnRep_bIsInactive` |
| `bFromPreviousLevel` | `char : 1` | `0x29a` | `0x01` | — |
| `StartTime` | `int32_t` | `0x29c` | `0x04` | — |
| `EngineMessageClass` | `ULocalMessage*` | `0x2a0` | `0x08` | — |
| `SavedNetworkAddress` | `FString` | `0x2b0` | `0x10` | — |
| **`UniqueID`** | `FUniqueNetIdRepl` | **`0x2c0`** | `0x30` | `OnRep_UniqueId` |
| `OnPawnSet` | `FMulticastInlineDelegate` | `0x2f8` | `0x10` | — |
| **`PawnPrivate`** | `APawn*` | **`0x308`** | `0x08` | — |
| `PlayerNamePrivate` | `FString` | `0x328` | `0x10` | `OnRep_PlayerName` |

### 4.5 AFortPlayerStateAthena (+ chain)

Chain: `AFortPlayerStateAthena` → `AFortPlayerStateZone` → `AFortPlayerState` → `AFGF_PlayerState` → `APlayerState`.
Sizes: Athena `0x1888` (inherited `0xf40`), Zone `0xf40` (inherited `0xb40`), Fort `0xb40` (inherited `0x3a0`), FGF `0x3a0` (inherited `0x348`).

| Member | Type | Offset | Size | Declared in | Rep hint |
|---|---|---|---|---|---|
| **`bIsWorldDataOwner`** | `char : 1` | **`0x3c0`** | `0x01` | `AFortPlayerState` | — |
| **`bIsGameSessionOwner`** | `char : 1` | **`0x3c0`** | `0x01` | `AFortPlayerState` | — |
| `bIsGameSessionAdmin` | `char : 1` | `0x3c0` | `0x01` | `AFortPlayerState` | — |
| **`bIsReadyToContinue`** | `char : 1` | **`0x3c0`** | `0x01` | `AFortPlayerState` | — |
| **`bHasFinishedLoading`** | `char : 1` | **`0x3c0`** | `0x01` | `AFortPlayerState` | — |
| **`bHasStartedPlaying`** | `char : 1` | **`0x3c0`** | `0x01` | `AFortPlayerState` | `OnRep_bHasStartedPlaying` |
| `PlayerRole` | `EFortPlayerRole` | `0x3c4` | `0x01` | `AFortPlayerState` | — |
| **`WorldPlayerId`** | `int16_t` | **`0x3c6`** | `0x02` | `AFortPlayerState` | — |
| **`PartyOwnerUniqueId`** | `FUniqueNetIdRepl` | **`0x3c8`** | `0x30` | `AFortPlayerState` | `OnRep_PartyOwner` |
| `Platform` | `FString` | `0x438` | `0x10` | `AFortPlayerState` | `OnRep_Platform` |
| `Banner` | `FPlayerBannerInfo` | `0x448` | `0x28` | `AFortPlayerState` | `OnRep_BannerInfo` |
| `EOSProductUserId` | `FString` | `0x478` | `0x10` | `AFortPlayerState` | — |
| **`ReadyCheckState`** | `EReadyCheckState` | **`0x9b9`** | `0x01` | `AFortPlayerState` | — |
| `PlayerOSSName` | `FName` | `0xa38` | `0x04` | `AFortPlayerState` | — |
| `TrustedPlatformType` | `ETrustedPlatformType` | `0xa3c` | `0x01` | `AFortPlayerState` | — |
| **`PlatformUniqueNetId`** | `FUniqueNetIdRepl` | **`0xa40`** | `0x30` | `AFortPlayerState` | `OnRep_PlatformUniqueNetId` |
| `CachedPreviousWorldPlayerId` | `int32_t` | `0xae8` | `0x04` | `AFortPlayerState` | — |
| `SpectatingTarget` | `TWeakObjectPtr<AFortPlayerStateZone>` | `0xb68` | `0x08` | `AFortPlayerStateZone` | `OnRep_SpectatingTarget` |
| **`KickedFromSessionReason`** | `EFortKickReason` | **`0xcf8`** | `0x01` | `AFortPlayerStateZone` | — |
| `NumRejoins` | `int32_t` | `0xe20` | `0x04` | `AFortPlayerStateZone` | `OnRep_NumRejoins` |
| **`bInAircraft`** | `char : 1` | **`0xed0`** | `0x01` | `AFortPlayerStateZone` | — |
| `bHasEverSkydivedFromBus` | `char : 1` | `0xed0` | `0x01` | `AFortPlayerStateZone` | — |
| `bHasEverSkydivedFromBusAndLanded` | `char : 1` | `0xed0` | `0x01` | `AFortPlayerStateZone` | `OnRep_HasEverSkydivedFromBusAndLanded` |
| `RespawnData` | `FFortRespawnData` | `0xf60` | `0x40` | `AFortPlayerStateAthena` | — |
| `ReplicatedTeamMemberState` | `ETeamMemberState` | `0xfb8` | `0x01` | `AFortPlayerStateAthena` | `OnRep_ReplicatedTeamMemberState` |
| **`TeamIndex`** | `char` | **`0x10f1`** | `0x01` | `AFortPlayerStateAthena` | `OnRep_TeamIndex` |
| **`SquadId`** | `char` | **`0x125c`** | `0x01` | `AFortPlayerStateAthena` | `OnRep_SquadId` |
| **`bIsDisconnected`** | `bool` | **`0x15f4`** | `0x01` | `AFortPlayerStateAthena` | — |
| **`bIsAnAthenaGameParticipant`** | `char : 1` | **`0x179f`** | `0x01` | `AFortPlayerStateAthena` | — |
| `BotUniqueId` | `FUniqueNetIdRepl` | `0x17a0` | `0x30` | `AFortPlayerStateAthena` | — |
| `InitialSquadSize` | `char` | `0x1838` | `0x01` | `AFortPlayerStateAthena` | — |

RPCs (join/team-relevant subset):

| RPC | Direction | Reliability | Declared in | Flags |
|---|---|---|---|---|
| `ServerSetKeepPlayingTogetherMatchmakingRegion(FString)` | client → server | Reliable | `AFortPlayerStateAthena` | `NetServer` |
| `Server_TogglePreserveSquad()` | client → server | Reliable | `AFortPlayerStateAthena` | `NetServer`, `NetValidate` |
| `Server_SetKeepPlayingTogetherVotingStatus(...)` | client → server | Reliable | `AFortPlayerStateAthena` | `NetServer`, `NetValidate` |
| `Server_SetCanEditCreativeIsland(bool, TArray<FString>)` | client → server | Reliable | `AFortPlayerStateAthena` | `NetServer`, `NetValidate` |
| `ClientReportTeamKill(int32)` | server → client | Reliable | `AFortPlayerStateAthena` | `NetClient` |
| `ClientReportSquadKill(...)` | server → client | Reliable | `AFortPlayerStateAthena` | `NetClient` |
| `ClientReportKill(AFortPlayerStateAthena*)` | server → client | Reliable | `AFortPlayerStateAthena` | `NetClient` |
| `ClientReportDBNO(AFortPlayerStateAthena*)` | server → client | Reliable | `AFortPlayerStateAthena` | `NetClient` |
| `ClientNotifyMatchEntered(FEventTournamentIds)` | server → client | Reliable | `AFortPlayerStateAthena` | `NetClient` |
| `NetMulticastTriggerCustomFeedMessage(...)` | server → all | Reliable | `AFortPlayerStateAthena` | `NetMulticast` |
| `ServerSetInAircraft(bool)` | client → server | Reliable | `AFortPlayerStateZone` | `NetServer` |
| `SetOvershieldBarVisible(bool)` | client → server | Reliable | `AFortPlayerStateZone` | `NetServer` |

### 4.6 APawn

`Engine.Pawn` — size `0x318`, inherited `0x290` from `AActor`.

| Member | Type | Offset | Size | Rep hint |
|---|---|---|---|---|
| `AutoPossessPlayer` | `EAutoReceiveInput` | `0x2a0` | `0x01` | config |
| `AutoPossessAI` | `EAutoPossessAI` | `0x2a1` | `0x01` | config |
| `RemoteViewPitch` | `char` | `0x2a2` | `0x01` | — |
| `AIControllerClass` | `AController*` | `0x2a8` | `0x08` | class default |
| **`PlayerState`** | `APlayerState*` | **`0x2b0`** | `0x08` | `OnRep_PlayerState` |
| `LastHitBy` | `AController*` | `0x2c0` | `0x08` | — |
| **`Controller`** | `AController*` | **`0x2c8`** | `0x08` | `OnRep_Controller` |
| `PreviousController` | `AController*` | `0x2d0` | `0x08` | — |
| `ControlInputVector` | `FVector` | `0x2e0` | `0x18` | — |
| `LastControlInputVector` | `FVector` | `0x2f8` | `0x18` | — |

### 4.7 Pawn chain: AFortPawn / AFortPlayerPawn / AFortPlayerPawnAthena

Chain: `AFortPlayerPawnAthena` → `AFortPlayerPawn` → `AFortPawn` → `AFGF_Character` → `ACharacter` → `APawn`.
Sizes: Athena `0x5ba0` (inherited `0x4ad0`), PlayerPawn `0x4ad0` (inherited `0x1d60`), FortPawn `0x1d60` (inherited `0x6c0`), FGF `0x6c0` (inherited `0x660`).

Possession/spawn-relevant members:

| Member | Type | Offset | Size | Declared in | Rep hint |
|---|---|---|---|---|---|
| `bInitAbilitySystemComponentFromPlayerState` | `char : 1` | `0x1fb7` | `0x01` | `AFortPlayerPawn` | — |
| `bInitializedPostRepPlayerState` | `char : 1` | `0x2051` | `0x01` | `AFortPlayerPawn` | — |
| `InteractingPCRep` | `AFortPlayerControllerGameplay*` | `0x28c0` | `0x08` | `AFortPlayerPawn` | — |
| `OnPossessedProp` | `FMulticastInlineDelegate` | `0x2990` | `0x10` | `AFortPlayerPawn` | — |
| `PossessedProp` | `ABuildingGameplayActorPlayerPropAttachment*` | `0x29a0` | `0x08` | `AFortPlayerPawn` | `OnRep_PossessedProp` |
| **`OnNewPlayerState`** | `FMulticastInlineDelegate` | **`0x3b00`** | `0x10` | `AFortPlayerPawn` | — |
| **`OnPawnPossessed`** | `FMulticastInlineDelegate` | **`0x40f8`** | `0x10` | `AFortPlayerPawn` | — |
| `AttributeReplicationProxy` | `FFortPlayerAthenaAttributeReplicationProxy` | `0x4c78` | `0x18` | `AFortPlayerPawnAthena` | `OnRep_AttributeProxy` |
| **`bIsPlayerPawnReady`** | `bool` | **`0x5730`** | `0x01` | `AFortPlayerPawnAthena` | — |

Relevant pawn RPCs:

| RPC | Direction | Reliability | Declared in | Flags |
|---|---|---|---|---|
| `FastSharedReplication(FSharedRepMovement)` | server → all | Unreliable | `AFortPlayerPawnAthena` | `NetMulticast`, Native |
| `ClientSetGravityJumpMultipliers(...)` | server → client | Reliable | `AFortPlayerPawnAthena` | `NetClient` |
| `ServerUnmarkRespawned()` | client → server | Reliable | `AFortPlayerPawn` | `NetServer` |
| `ServerResetAbilitySystemComponent()` | client → server | Reliable | `AFortPlayerPawn` | `NetServer` |
| `ClientResetAbilitySystemComponent()` | server → client | Reliable | `AFortPlayerPawn` | `NetClient` |

---

## 5. Beacons

> There is no `UOnlineBeacon` in the dump. The base class is the actor `AOnlineBeacon` (`OnlineSubsystemUtils`).

### 5.1 AOnlineBeacon

Size `0x2c0`, inherited `0x290` from `AActor`.

| Member | Type | Offset | Size | Notes |
|---|---|---|---|---|
| `BeaconConnectionInitialTimeout` | `float` | `0x298` | `0x04` | handshake timeout |
| `BeaconConnectionTimeout` | `float` | `0x29c` | `0x04` | connection timeout |
| `NetDriver` | `UNetDriver*` | `0x2a0` | `0x08` | own net driver per beacon |

### 5.2 AOnlineBeaconClient

Size `0x320`, inherited `0x2c0`.

| Member | Type | Offset | Size | Notes |
|---|---|---|---|---|
| `BeaconOwner` | `AOnlineBeaconHostObject*` | `0x2c0` | `0x08` | host object this client talks to |
| **`BeaconConnection`** | `UNetConnection*` | **`0x2c8`** | `0x08` | the beacon's net connection |
| `ConnectionState` | `EBeaconConnectionState` | `0x2d0` | `0x01` | `Invalid/Closed/Pending/Open` |

| RPC | Direction | Reliability | Flags |
|---|---|---|---|
| `ClientOnConnected()` | server → client | Reliable | `NetClient` |

### 5.3 AOnlineBeaconHost

Size `0x3d0`, inherited `0x2c0`. The listener that accepts beacon clients.

| Member | Type | Offset | Size | Notes |
|---|---|---|---|---|
| **`ListenPort`** | `int32_t` | **`0x2c0`** | `0x04` | UDP port for this beacon service |
| `bReuseAddressAndPort` | `bool` | `0x2c4` | `0x01` | |
| `bAuthRequired` | `bool` | `0x2c5` | `0x01` | token auth for beacon clients |
| `MaxAuthTokenSize` | `uint32_t` | `0x2c8` | `0x04` | |
| `ClientActors` | `TArray<AOnlineBeaconClient*>` | `0x320` | `0x10` | connected beacon clients |

### 5.4 AOnlineBeaconHostObject

Size `0x2b8`, inherited `0x290`.

| Member | Type | Offset | Size | Notes |
|---|---|---|---|---|
| **`BeaconTypeName`** | `FString` | **`0x290`** | `0x10` | beacon type selector the client uses |
| `ClientBeaconActorClass` | `AOnlineBeaconClient*` | `0x2a0` | `0x08` | class spawned per client |
| `ClientActors` | `TArray<AOnlineBeaconClient*>` | `0x2a8` | `0x10` | |

`AFortOnlineBeaconHost` (`FortniteGame`) is an **empty** subclass of `AOnlineBeaconHost` (same size `0x3d0`).

### 5.5 Party reservation beacon (engine + Fortnite)

`APartyBeaconClient` — size `0x3e8`, inherited `0x320`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `DestSessionId` | `FString` | `0x350` | `0x10` |
| `PendingReservation` | `FPartyReservation` | `0x360` | `0x58` |
| `RequestType` | `EClientRequestType` | `0x3b8` | `0x01` |
| `bPendingReservationSent` | `bool` | `0x3b9` | `0x01` |
| `bCancelReservation` | `bool` | `0x3ba` | `0x01` |

| RPC | Direction | Reliability | Flags |
|---|---|---|---|
| `ServerReservationRequest(FString SessionId, FPartyReservation)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerUpdateReservationRequest(FString, FPartyReservation)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerAddOrUpdateReservationRequest(FString, FPartyReservation)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerRemoveMemberFromReservationRequest(FString, FPartyReservation)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerCancelReservationRequest(FUniqueNetIdRepl PartyLeader)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ClientReservationResponse(EPartyReservationResult)` | server → client | Reliable | `NetClient` |
| `ClientCancelReservationResponse(EPartyReservationResult)` | server → client | Reliable | `NetClient` |
| `ClientSendReservationUpdates(int32 NumRemainingReservations)` | server → client | Reliable | `NetClient` |
| `ClientSendReservationFull()` | server → client | Reliable | `NetClient` |

`APartyBeaconHost` — size `0x330`, inherited `0x2b8`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `State` | `UPartyBeaconState*` | `0x2b8` | `0x08` |
| `bLogoutOnSessionTimeout` | `bool` | `0x320` | `0x01` |
| `bIsValidationStrRequired` | `bool` | `0x321` | `0x01` |
| `SessionTimeoutSecs` | `float` | `0x324` | `0x04` |
| `TravelSessionTimeoutSecs` | `float` | `0x328` | `0x04` |

`UPartyBeaconState` — size `0x98`, inherited `0x28`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `SessionName` | `FName` | `0x28` | `0x04` |
| `NumConsumedReservations` | `int32_t` | `0x2c` | `0x04` |
| `MaxReservations` | `int32_t` | `0x30` | `0x04` |
| `NumTeams` | `int32_t` | `0x34` | `0x04` |
| `NumPlayersPerTeam` | `int32_t` | `0x38` | `0x04` |
| `TeamAssignmentMethod` | `FName` | `0x3c` | `0x04` |
| `ReservedHostTeamNum` | `int32_t` | `0x40` | `0x04` |
| `ForceTeamNum` | `int32_t` | `0x44` | `0x04` |
| `bRestrictCrossConsole` | `bool` | `0x48` | `0x01` |
| `PlatformCrossplayRestrictions` | `TArray<FString>` | `0x50` | `0x10` |
| `PlatformTypeMapping` | `TArray<FPartyBeaconCrossplayPlatformMapping>` | `0x60` | `0x10` |
| `bEnableRemovalRequests` | `bool` | `0x70` | `0x01` |
| `bRespectCompetitiveIntegrity` | `bool` | `0x71` | `0x01` |
| **`Reservations`** | `TArray<FPartyReservation>` | **`0x78`** | `0x10` |

**Fortnite subclasses:**

`AFortPartyBeaconClient` — size `0x488`, inherited `0x3e8`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `PendingEmptyReservation` | `FEmptyServerReservation` | `0x3e8` | `0x60` |
| `ReconnectionInitialTimeout` | `float` | `0x478` | `0x04` |
| `ReconnectionTimeout` | `float` | `0x47c` | `0x04` |
| `bHasReconnected` | `bool` | `0x480` | `0x01` |

| RPC | Direction | Reliability | Flags |
|---|---|---|---|
| `ServerRequestInitializationState()` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerReconnectExistingReservation(FString SessionId, FUniqueNetIdRepl)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerEmptyServerReservationRequest(FString, FEmptyServerReservation, FPartyReservation)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerAbandonExistingReservation(FString, FUniqueNetIdRepl)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ClientReconnectResponse(EPartyReservationResult)` | server → client | Reliable | `NetClient` |
| `ClientNotifyServerReadinessChanged(EServerInitializationState)` | server → client | Reliable | `NetClient` |
| `ClientAllowedToProceedFromReservation()` | server → client | Reliable | `NetClient` |
| `ClientAllowedToProceedFromReservationTimeout()` | server → client | Reliable | `NetClient` |
| `ClientAbandonResponse(EPartyReservationResult)` | server → client | Reliable | `NetClient` |

`AFortPartyBeaconHost` — size `0x3a8`, inherited `0x330`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `PlayerSquadMapping` | `TArray<FPlayerSquadMapping>` | `0x370` | `0x10` |
| `bUseSquadMappingOverride` | `bool` | `0x380` | `0x01` |
| `RegionsToUseSquadOverrides` | `TArray<FString>` | `0x388` | `0x10` |
| `ArbitratedWorldOwnerSessionTimeoutSecs` | `float` | `0x398` | `0x04` |

`UFortPartyBeaconState` — size `0x190`, inherited `0x98`:

| Member | Type | Offset | Size |
|---|---|---|---|
| **`GameSessionOwner`** | `FUniqueNetIdRepl` | **`0xd0`** | `0x30` |
| **`ReservationData`** | `FEmptyServerReservation` | **`0x100`** | `0x60` |

### 5.6 Spectator beacon

`ASpectatorBeaconClient` — size `0x418`, inherited `0x320`: `DestSessionId` `0x350`, `PendingReservation` `FSpectatorReservation` `0x360` (size `0x88`), `RequestType` `0x3e8`, `bPendingReservationSent` `0x3e9`, `bCancelReservation` `0x3ea`.

| RPC | Direction | Reliability | Flags |
|---|---|---|---|
| `ServerReservationRequest(FString, FSpectatorReservation)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerCancelReservationRequest(FUniqueNetIdRepl)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ClientReservationResponse(ESpectatorReservationResult)` | server → client | Reliable | `NetClient` |
| `ClientCancelReservationResponse(ESpectatorReservationResult)` | server → client | Reliable | `NetClient` |
| `ClientSendReservationUpdates(int32)` | server → client | Reliable | `NetClient` |
| `ClientSendReservationFull()` | server → client | Reliable | `NetClient` |

`ASpectatorBeaconHost` (size `0x330`) mirrors `APartyBeaconHost`: `State` `0x2b8`, `bLogoutOnSessionTimeout` `0x320`, `bIsValidationStrRequired` `0x321`, `SessionTimeoutSecs` `0x324`, `TravelSessionTimeoutSecs` `0x328`.
`USpectatorBeaconState` (size `0x58`): `SessionName` `0x28`, `NumConsumedReservations` `0x2c`, `MaxReservations` `0x30`, `bRestrictCrossConsole` `0x34`, `Reservations` (`TArray<FSpectatorReservation>`) `0x38`.

Fortnite: `AFortSpectatorBeaconHost` (size `0x358`, inherited `0x330`, all padding after the base) and `AFortSpectatorBeaconClient` (size `0x448`, inherited `0x418`):

| Member | Type | Offset | Size |
|---|---|---|---|
| `ReconnectionInitialTimeout` | `float` | `0x438` | `0x04` |
| `ReconnectionTimeout` | `float` | `0x43c` | `0x04` |
| `bHasReconnected` | `bool` | `0x440` | `0x01` |

Fortnite spectator RPCs mirror the party ones: `ServerReconnectExistingReservation`, `ServerAbandonExistingReservation` (`NetServer`, reliable) and `ClientReconnectResponse`, `ClientAllowedToProceedFromReservation(Timeout)`, `ClientAbandonResponse` (`NetClient`, reliable).
`UFortSpectatorBeaconState` (size `0xa8`, inherited `0x58`): `GameSessionOwner` `FUniqueNetIdRepl` @ `0x58`.

### 5.7 Lobby beacon

`ALobbyBeaconClient` — size `0x3a8`, inherited `0x320`:

| Member | Type | Offset | Size | Notes |
|---|---|---|---|---|
| `LobbyState` | `ALobbyBeaconState*` | `0x320` | `0x08` | server-side state |
| `PlayerState` | `ALobbyBeaconPlayerState*` | `0x328` | `0x08` | this player's lobby entry |
| **`LobbyJoinServerState`** | `ELobbyBeaconJoinState` | **`0x331`** | `0x01` | `None / SentJoinRequest / JoinRequestAcknowledged` |

| RPC | Direction | Reliability | Flags |
|---|---|---|---|
| **`ServerLoginPlayer(FString SessionId, FUniqueNetIdRepl UniqueId, FString UrlString)`** | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerNotifyJoiningServer()` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerDisconnectFromLobby()` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerKickPlayer(FUniqueNetIdRepl, FText)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerSetPartyOwner(FUniqueNetIdRepl, FUniqueNetIdRepl)` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerCheat(FString)` | client → server | Reliable | `NetServer`, `NetValidate` |
| **`ClientLoginComplete(FUniqueNetIdRepl, bool bWasSuccessful)`** | server → client | Reliable | `NetClient` |
| **`ClientJoinGame()`** | server → client | Reliable | `NetClient` |
| **`ClientAckJoiningServer()`** | server → client | Reliable | `NetClient` |
| `ClientPlayerJoined(FText NewPlayerName, FUniqueNetIdRepl)` | server → client | Reliable | `NetClient` |
| `ClientPlayerLeft(FUniqueNetIdRepl)` | server → client | Reliable | `NetClient` |
| `ClientWasKicked(FText KickReason)` | server → client | Reliable | `NetClient` |
| `ClientSetInviteFlags(FJoinabilitySettings)` | server → client | Reliable | `NetClient` |

`ALobbyBeaconHost` (size `0x2e8`, inherited `0x2b8`): `LobbyStateClass` (`TSoftClassPtr<UObject>`) `0x2c0`, `LobbyState` (`ALobbyBeaconState*`) `0x2e0`.

`ALobbyBeaconState` (size `0x438`, inherited `0x290`):

| Member | Type | Offset | Size |
|---|---|---|---|
| `MaxPlayers` | `int32_t` | `0x290` | `0x04` |
| `LobbyBeaconPlayerStateClass` | `ALobbyBeaconPlayerState*` | `0x298` | `0x08` |
| `bLobbyStarted` | `bool` | `0x2a8` | `0x01` |
| `WaitForPlayersTimeRemaining` | `float` | `0x2ac` | `0x04` |
| `Players` | `FLobbyPlayerStateInfoArray` | `0x2b0` | `0x120` |

`FLobbyPlayerStateInfoArray` (size `0x120`): `Players` (`TArray<FLobbyPlayerStateActorInfo>`) `0x108`, `ParentState` (`ALobbyBeaconState*`) `0x118`. `FLobbyPlayerStateActorInfo` (size `0x18`, inherited `0x0c`): `LobbyPlayerState` (`ALobbyBeaconPlayerState*`) `0x10`.

`ALobbyBeaconPlayerState` (size `0x360`, inherited `0x290`):

| Member | Type | Offset | Size | Rep hint |
|---|---|---|---|---|
| `DisplayName` | `FText` | `0x290` | `0x18` | — |
| **`UniqueID`** | `FUniqueNetIdRepl` | **`0x2a8`** | `0x30` | `OnRep_UniqueId` |
| `PartyOwnerUniqueId` | `FUniqueNetIdRepl` | `0x2d8` | `0x30` | `OnRep_PartyOwner` |
| `bInLobby` | `bool` | `0x308` | `0x01` | `OnRep_InLobby` |
| `ClientActor` | `AOnlineBeaconClient*` | `0x310` | `0x08` | — |

**Fortnite lobby subclasses:**

| Class | Size | Key members |
|---|---|---|
| `AFortLobbyBeaconClient` | `0x3a8` (inherits `0x3a8`) | RPCs only: `ServerSetCosmeticLoadout`, `ServerSetHeroType`, `ServerSetHeroId`, `ServerSetGadget`, `ServerSetCurrentCharacterXp`, `ServerSetConsoleUniqueNetId`, `ServerSetCharacterGender`, `ServerSetMatchmakingLevel`, `ServerIncrementHomeBaseVersion`, `ServerToggleIsLobbyTimerPaused`, `ServerTeamChatRoomReady` (all `NetServer`, reliable) and `ClientCreateOrJoinChatRoom` (`NetClient`, reliable) |
| `AFortLobbyBeaconClientRM` | `0x3d0` (inherits `0x3a8`) | `ServerUpdateReadyStatus(bool)` and `ServerUpdateNewlyJoinedPlayerInternal()` (`NetServer`, reliable); `ClientBroadcastLobbyPlayerPadTop(FUniqueNetIdRepl, bool)` (`NetClient`, reliable) |
| `AFortLobbyBeaconHost` | `0x350` (inherits `0x2e8`) | `bAllowReservationsToProceedToLobby` bit `0x2e8`, `bWorldRecordLoaded` bit `0x2e8`, `LastReservationCountForPermissionTimeoutChange` `0x2ec`, `LobbyPermissionTimeout` `0x2f0` |
| `AFortLobbyBeaconPlayerState` | `0x5b0` (inherits `0x360`) | `ConsoleUniqueNetId` `0x360`, `Platform` `0x390`, `TeamAffiliation` `0x3a0`, `CurrentCharXP` `0x3a4`, `MatchmakingLevel` `0x3a8`, `HeroId` `0x3b0`, `HeroType` `0x3c0`, `CosmeticLoadout` (`FFortAthenaLoadout`) `0x3c8` (size `0x170`), `LobbyTimeRemaining` `0x540`, `HomeBaseVersion` `0x548`, `SelectedGadgets` `0x550`, `TrustedPlatformType` `0x560`, `CharacterGender` `0x561`; many `OnRep_*` handlers |
| `AFortLobbyBeaconState` | `0x478` (inherits `0x438`) | `bIsLobbyTimerPaused` `0x438`, `MatchmakingLevel` `0x43c`, `MissionGeneratorClassPath` `0x440`, `CachedMissionGeneratorCDO` `0x450`, `MissionGeneratorDetailsRequirement` `0x458`, `bWorldRecordLoaded` `0x459` |

### 5.8 Content beacon V2

| Class | Size | Inherits | Notes |
|---|---|---|---|
| `AContentBeaconHostObjectV2` | `0x860` | `AOnlineBeaconHostObject` (`0x2b8`) | **all padding** after `0x2b8` (`0x5a8` bytes) — protocol is native/opaque in the dump |
| `AFortContentBeaconHostObjectV2` | `0x8e0` | `AContentBeaconHostObjectV2` | all padding (`0x80` bytes) |
| `AContentBeaconClientV2` | `0x798` | `AOnlineBeaconClient` (`0x320`) | see below |
| `AFortContentBeaconClientV2` | `0x7b0` | `AContentBeaconClientV2` | `IsPendingProjectIDSet` `0x798`, `PendingProjectID` `0x7a0` |

`AContentBeaconClientV2` members: `ContentMessagesArray` `0x320` (`FContentMessageArrayV2`, `0x130`), `DestSessionId` `0x568`, `DestConnectionInfoString` `0x578`, `DebugRootIdentiferString` `0x588`, `bIsClientInSync` `0x599`, `ClientContentModules` `0x5a0` (`FContentBeaconClientReplicatedModuleFastArray`, `0x118`), `PinnedVersePaths` `0x6b8`, `PinnedResolvedModules` `0x6c8`, `PinnedResolvedContent` `0x6d8`.

| RPC | Direction | Reliability | Flags |
|---|---|---|---|
| **`ServerRegisterClient(FString Platform, FString BranchVersion, bool bAllowedToLoad)`** | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerBeginDisconnect()` | client → server | Reliable | `NetServer` |
| `ServerFinishDisconnect()` | client → server | Reliable | `NetServer`, `NetValidate` |
| `ServerOnLocalModuleStateChanged(FClientModuleId, EContentRequestInstallState)` | client → server | Reliable | `NetServer` |
| `ServerOnLocalModuleError(FClientModuleId, FContentBeaconError, bool)` | client → server | Reliable | `NetServer` |
| `ServerOnClientError(FContentBeaconError, bool)` | client → server | Reliable | `NetServer` |
| **`ClientOnInitializeSettings(bool, bool, bool)`** | server → client | Reliable | `NetClient` |
| `ClientSetClientReadiness(EClientContentReadinessV2)` | server → client | Reliable | `NetClient` |
| `ClientOnHostError(FContentBeaconError, bool, bool)` | server → client | Reliable | `NetClient` |
| `ClientNotifyDisconnect(bool)` | server → client | Reliable | `NetClient` |
| `ClientNotifyOfServerScriptScreenLogMessage(...)` | server → client | Reliable | `NetClient` |

`AFortContentBeaconClientV2` adds `ServerSetPlatform(FString)` and `PartyLeaderConnected(FString ProjectID)` (both `NetServer`, reliable).

### 5.9 Mesh beacon

`AMeshBeaconClient` (size `0x3a0`, inherits `0x320`): `bConnectedToRoot` `0x360` (`OnRep`), `MeshPingTime` `0x368` (`OnRep`), `ParentIds` `0x370` (`OnRep`), `ClientId` `0x380`.
RPCs: `ServerUpdateMultipleLevelsVisibility`, `ServerUpdateLevelVisibility`, `ServerSetClientId(FString)` — all client → server, reliable.
`AMeshBeaconHost` (size `0x3d8`): `MaxConnections` `0x3d0`.
`AMeshBeaconHostObject` (size `0x2d0`): padding only.
Fortnite: `AFortMeshBeaconClient` (size `0x3a8`): `GameplayTagIndexHash` `0x3a0` (`OnRep`), `bIgnoreFailedUpdateLevelVisibilityValidation` `0x3a4`; `AFortMeshBeaconHost` (empty, `0x3d8`); `AFortMeshBeaconHostObject` (`0x2d8`, padding).

---

## 6. Reservation / identity structs

### 6.1 FUniqueNetIdRepl

`OnlineSubsystemUtils` / Core — size `0x30`, inherited `0x01` from `FUniqueNetIdWrapper`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `ReplicationBytes` | `TArray<char>` | `0x20` | `0x10` |

Used by `UNetConnection::PlayerId` (`0x160`), `APlayerState::UniqueID` (`0x2c0`), `APawn` chain, `FPlayerReservation::UniqueID` (`0x00`), `FPartyReservation::PartyLeader` (`0x08`), `FSpectatorReservation::SpectatorId` (`0x00`), `FEmptyServerReservation::WorldDataOwner` (`0x28`), `UFortPartyBeaconState::GameSessionOwner` (`0xd0`), `AFortPlayerState::PartyOwnerUniqueId` (`0x3c8`) / `PlatformUniqueNetId` (`0xa40`).

### 6.2 Reservation payloads

`FPlayerReservation` (`OnlineSubsystemUtils.PlayerReservation`) — size `0x58`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `UniqueID` | `FUniqueNetIdRepl` | `0x00` | `0x30` |
| `ValidationStr` | `FString` | `0x30` | `0x10` |
| `Platform` | `FString` | `0x40` | `0x10` |
| `bAllowCrossplay` | `bool` | `0x50` | `0x01` |
| `ElapsedTime` | `float` | `0x54` | `0x04` |

`FPartyReservation` (`OnlineSubsystemUtils.PartyReservation`) — size `0x58`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `TeamNum` | `int32_t` | `0x00` | `0x04` |
| `PartyLeader` | `FUniqueNetIdRepl` | `0x08` | `0x30` |
| `PartyMembers` | `TArray<FPlayerReservation>` | `0x38` | `0x10` |
| `RemovedPartyMembers` | `TArray<FPlayerReservation>` | `0x48` | `0x10` |

`FSpectatorReservation` (`OnlineSubsystemUtils.SpectatorReservation`) — size `0x88`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `SpectatorId` | `FUniqueNetIdRepl` | `0x00` | `0x30` |
| `Spectator` | `FPlayerReservation` | `0x30` | `0x58` |

`FEmptyServerReservation` (`FortniteGame.EmptyServerReservation`) — size `0x60`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `PlaylistId` | `int32_t` | `0x00` | `0x04` |
| `ZoneInstanceId` | `FString` | `0x08` | `0x10` |
| `WUID` | `FString` | `0x18` | `0x10` |
| **`WorldDataOwner`** | `FUniqueNetIdRepl` | **`0x28`** | `0x30` |
| `bMakePrivate` | `bool` | `0x58` | `0x01` |
| `MatchmakingPool` | `EFortMatchmakingPool` | `0x59` | `0x01` |
| `bUsesMatchmakingV2` | `bool` | `0x5a` | `0x01` |

`FFortDisconnectedPlayerReservation` (`FortniteGame.FortDisconnectedPlayerReservation`) — size `0x40`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `SessionName` | `FName` | `0x00` | `0x04` |
| `PlayerId` | `FUniqueNetIdRepl` | `0x08` | `0x30` |

`FFortHostSessionParams` (`FortniteGame.FortHostSessionParams`) — size `0x08`:

| Member | Type | Offset | Size |
|---|---|---|---|
| `SessionName` | `FName` | `0x00` | `0x04` |
| `ControllerId` | `int32_t` | `0x04` | `0x04` |

### 6.3 Join-related enums

`EBeaconConnectionState`: `Invalid=0, Closed=1, Pending=2, Open=3`.

`EClientRequestType`: `NonePending=0, ExistingSessionReservation=1, ReservationUpdate=2, EmptyServerReservation=3, Reconnect=4, Abandon=5, ReservationRemoveMembers=6, AddOrUpdateReservation=7`.

`EPartyReservationResult`: `NoResult=0, RequestPending=1, GeneralError=2, PartyLimitReached=3, IncorrectPlayerCount=4, RequestTimedOut=5, ReservationDuplicate=6, ReservationNotFound=7, ReservationAccepted=8, ReservationDenied=9, ReservationDenied_CrossPlayRestriction=10, ReservationDenied_Banned=11, ReservationRequestCanceled=12, ReservationInvalid=13, BadSessionId=14, ReservationDenied_ContainsExistingPlayers=15`.

`ESpectatorReservationResult`: same shape with `SpectatorLimitReached=3`.

`ELobbyBeaconJoinState`: `None=0, SentJoinRequest=1, JoinRequestAcknowledged=2`.

`EServerInitializationState`: `UNINITIALIZED=0, STARTING_UP=1, READY_FOR_PLAYERS=2`.

`EFortSessionHelperJoinState`: `NotJoining=0, RequestingReservation=1, FailedReservation=2, WaitingOnGame=3, AttemptingJoin=4, JoiningSession=5, FailedJoin=6, CanceledJoin=7`.

`EFortSessionHelperJoinResult`: `NoResult=0, ReservationSuccess=1, ReservationFailure_*` (party limit, incorrect count, timeout, not found, denied, banned, canceled, invalid, bad session id, contains existing players, general error, no subsystem, no identity, invalid session, invalid user, encryption key, refresh auth, already joining) `…`, `JoinSessionSuccess=21, JoinSessionFailure_*` (full, no session, no address, already in session, unknown, invalid session, invalid search result, already joining).

`EServerRestartReason`: `HotfixApplied=0, GracefulShutdown=1, BeaconJoinDelayRestart=2, Other=3`.

`EContentBeaconHostGlobalState`: `Initializing=0, Running=1, WaitingForUnload=2, PendingShutdown=3, Shutdown=4`.

`EClientsReadyToJoinPhase`: `Uninitialized=0, WaitingForPlaylistInitialize=1, WaitingForPartyLeader=2, WaitingForLoadContentCall=3, ReadyToJoin=4`.

`EMatchmakingV2State` (excerpt of the join-relevant states): `CallingMatchmakingService=34, WaitingForMatchmakingServiceCallback=35, FindingSessionId=36, WaitingForFindSessionIdCallback=37, QueryUserSessionIdTokens=38, ConnectToReservationBeaconForArbitratedWorldParty=39, AfterFindSession=40, Fork_JoinFoundSession=41, RefreshPlatformAuthToken=42, DestroySession=43, DestroyConsoleSession=44, CheckConsoleSessionDestruction=45, JoinSession=46, PassedJoinSession=47, PreTravelSetupStartTime=48, ClearJoinSessionDelegate=49, Fork_ServerInitAndContent=50, OnReadyForTravel=51, WaitingForReadyToTravelToSession=52, AttemptToTravel=53`.

---

## 7. Key findings for a server implementation

1. **The beacon tier is the real "join" protocol.** The client never speaks to the game server first; it reserves through beacons owned by `AFortGameSession` (`ReservationBeaconHost` `0x2f8`, `LobbyBeaconHost` `0x300`, `SpectatorBeaconHost` `0x308`, `ContentBeaconHostV2` `0x338`). A server that wants to accept joins must host the party beacon (and usually the lobby beacon) and answer `ServerReservationRequest` with `ClientReservationResponse(ReservationAccepted)`, or the client stops at the reservation stage.

2. **Beacon type is a string, not a class.** `AOnlineBeaconHostObject::BeaconTypeName` (`0x290`) is what the client matches against; `ClientBeaconActorClass` (`0x2a0`) is what gets spawned per client. The dump does not contain the CDO values, so the actual type strings must be recovered from the shipping client (config/CDO), not from headers.

3. **`AFortGameSession` is the join hub on the server.** If you implement one class from this map, it's this one: it owns the reservation/lobby/spectator/content beacons, reconnect reservations (`DisconnectedPlayerReservations` `0x310`, timeout `0x368`) and pending registrations (`PlayersToRegister` `0x340`). Dedicated servers add MMS connectivity (`MMSTicketURLServer` `0x8c0`, heartbeat at `0xe48`).

4. **Reservation identity flows through `FUniqueNetIdRepl`.** The same 0x30-byte struct appears in `UNetConnection::PlayerId` (`0x160`), `APlayerState::UniqueID` (`0x2c0`), `FPlayerReservation::UniqueID` (`0x00`), `FEmptyServerReservation::WorldDataOwner` (`0x28`) and `UFortPartyBeaconState::GameSessionOwner` (`0xd0`). A server should treat the reservation's `UniqueID` as authoritative and copy it into the player state on login. `WorldDataOwner` identifies whose world/session the server is running (important for private/creative matches).

5. **Possession is the standard UE handshake plus Fortnite gates.** After the pawn is spawned:
   - server → client `ClientRestart(APawn*)` (`APlayerController`, reliable);
   - client → server `ServerAcknowledgePossession(APawn*)` (reliable) and `ServerCheckClientPossession(Reliable)`;
   - client → server `ServerNotifyLoadedWorld(FName)` before restart is processed;
   - Fortnite adds `ServerClientPawnLoaded(bool)` and `ServerSetClientHasFinishedLoading(bool)`, with `bHasClientFinishedLoading` / `bHasServerFinishedLoading` at `0xad0` / `0xad1` and `OnRep_bHasServerFinishedLoading` on the latter. `ClientOnPawnSpawned` (`AFortPlayerControllerZone`, reliable) tells the client the pawn exists.
   - `PendingClientRestartPawn` sits at `0x2ba8` on `AFortPlayerController`; the final `AFortPlayerControllerAthena` is `0x4b80` bytes.

6. **Player state flags gate match entry.** `AFortPlayerState` packs `bIsWorldDataOwner`, `bIsGameSessionOwner`, `bIsGameSessionAdmin`, `bIsReadyToContinue`, `bHasFinishedLoading`, `bHasStartedPlaying` into one byte at `0x3c0`; `WorldPlayerId` is at `0x3c6`; `PartyOwnerUniqueId` at `0x3c8`. Athena adds `TeamIndex` (`0x10f1`), `SquadId` (`0x125c`), `bIsAnAthenaGameParticipant` (`0x179f`) and `bIsDisconnected` (`0x15f4`). Set these before/at `ClientRestart` or the client will sit in a loading state.

7. **Match start is driven by counts.** `AFortGameModeAthena::WarmupRequiredPlayerCount` (`0x100c`), `MaxPlayerCount` (`0xfd0`), `AlivePlayers` (`0xfd8`) plus `AFortPlayerController::bReadyToStartMatch` (`0xa18` bit) and the `ServerReadyToStartMatch` RPC. `AGameMode::MatchState` is at `0x330` on the `AGameMode` part of the chain.

8. **Reconnect is a first-class path.** `AFortPartyBeaconClient::ServerReconnectExistingReservation` / `ServerAbandonExistingReservation`, `FFortDisconnectedPlayerReservation` (`0x40`), `AFortGameSession::DisconnectedReservationTimeout` (`0x368`) and `AFortPlayerStateZone::NumRejoins` (`0xe20`) are the pieces. A server that ignores reconnect will break players who drop during loading.

9. **Console/online-session pieces exist in the controller path.** `ClientStartOnlineSession` / `ClientEndOnlineSession` (`APlayerController`, `NetClient`, reliable), `ClientJoinConsoleSession` (`AFortPlayerController`, `NetClient`), `SeamlessTravelCount` / `LastCompletedSeamlessTravelCount` (`0x580` / `0x582`) must stay consistent across seamless travel (lobby → zone).

10. **No authentication material is in this dump.** There is no `AuthTicket` type or member anywhere in the headers; nothing named `AssignGUID`, `BeaconWelcome` or `BeaconJoin` exists either. Authentication (Epic/EOS/MMS) happens outside the reflected layer: the game server receives an already-authenticated connection and a `FUniqueNetIdRepl`. The closest visible pieces are `AOnlineBeaconHost::bAuthRequired` / `MaxAuthTokenSize` (`0x2c5` / `0x2c8`), `UFortMatchmakingV2::bGenerateSessionTokensFailOpen` (`0xd1`) and the MMS ticket URLs.

11. **Practical minimal server checklist**
    - Host `AFortOnlineBeaconHost` + `AFortPartyBeaconHost` (and `AFortLobbyBeaconHost` if the lobby flow is used) and register the host objects with the right `BeaconTypeName`.
    - Accept the game net connection and create `AFortPlayerControllerAthena` + `AFortPlayerStateAthena` + `AFortPlayerPawnAthena` (class defaults come from `AGameModeBase` `0x2b0/0x2b8/0x2c8`).
    - Copy `UNetConnection::PlayerId` (`0x160`) into `APlayerState::UniqueID` (`0x2c0`), then set `AFortPlayerState::WorldPlayerId` (`0x3c6`), `TeamIndex` (`0x10f1`), `SquadId` (`0x125c`).
    - Spawn + `Possess` the pawn, send `ClientRestart`, handle `ServerAcknowledgePossession`, `ServerNotifyLoadedWorld`, `ServerClientPawnLoaded`, `ServerSetClientHasFinishedLoading`.
    - Flip `bHasServerFinishedLoading` (`0xad1`) so the client's `OnRep` fires, then send `ClientOnPawnSpawned`.
    - Drive `MatchState` and `WarmupRequiredPlayerCount`; put the player in the aircraft via `ServerSetInAircraft` / `bInAircraft` (`0xed0`).

12. **Dump caveats that affect a reimplementation**
    - No `names_dump.txt` exists in this dump directory (the requested name strings would have to come from another dump artifact).
    - Dumper-7 stripped most native functions and all non-reflected internals; `UNetConnection`/`UNetDriver` have **zero** RPCs here even though the real login handshake lives there.
    - The content beacon V2 classes are almost entirely padding in the dump; only `ServerRegisterClient` and the client-side settings/readiness RPCs are visible.
    - Replication flags are not in the dump; use the `OnRep_*` handlers as the only in-dump evidence.

---

### Files in the dump that carry the join-related declarations

| Area | File |
|---|---|
| Net connection / driver / world / game mode / session / controller / player state / pawn / base beacons | `Engine_classes.h` |
| Base reservation/spectator structs + enums | `OnlineSubsystemUtils_struct.h`, `OnlineSubsystemUtils_classes.h` |
| Fortnite game mode, game session, controller/state/pawn, party/lobby/spectator/content beacons | `FortniteGame_classes.h` |
| Fortnite reservation structs + join enums (`EMatchmakingV2State`, `EFortSessionHelperJoinResult`, …) | `FortniteGame_struct.h` |
| Lobby beacon classes and `ELobbyBeaconJoinState` | `Lobby_classes.h`, `Lobby_struct.h` |
| Mesh beacon classes | `MeshNetwork_classes.h` |
