# Version support

Every Fortnite version, its chapter and season, current status and how much of
it is done in Voyage.

**Done %** reflects *validated* work for that version, not shared code:
the protocol crates (`ue-bits`, `ue-net`, `ue-rep`) are version-agnostic, so a
version only gains percentage once its layouts are pinned against the engine
source or a real client.

- **0-10%** - untested with this version; shares the generic protocol layers
- **10-40%** - some version-specific layouts pinned
- **40-70%** - client connects and reaches the control channel
- **70-90%** - client joins and loads the map
- **90-100%** - playable match

Version numbers marked *TBD* are not confirmed - fill them in when you test.

| Chapter | Season | Version | Status | Done |
|---|---|---|---|---|
| 1 | 1 | 1.7.2 | Untested | 0% |
| 1 | 2 | 1.11 | Untested | 0% |
| 1 | 3 | 3.4 | Untested | 0% |
| 1 | 4 | 4.2 | Untested | 0% |
| 1 | 5 | 5.10 | Untested | 0% |
| 1 | 6 | 6.21 | Untested | 0% |
| 1 | 7 | 7.30 | Untested | 0% |
| 1 | 8 | 8.40 | Untested | 0% |
| 1 | 9 | 9.30 | Untested | 0% |
| 1 | 10 | 10.40 | Untested | 0% |
| 2 | 1 | 11.00 | Untested | 0% |
| 2 | 2 | 12.41 | Untested (backend/lobby stack from an earlier project) | 0% |
| 2 | 3 | 13.00 | Untested | 0% |
| 2 | 4 | 14.00 | Untested | 0% |
| 2 | 5 | 15.00 | Untested | 0% |
| 2 | 6 | 16.00 | Untested | 0% |
| 2 | 7 | 17.00 | Untested | 0% |
| 2 | 8 | 18.00 | Untested | 0% |
| 3 | 1 | 19.00 | Untested | 0% |
| 3 | 2 | 20.00 | Untested | 0% |
| 3 | 3 | 21.00 | Untested | 0% |
| 3 | 4 | 22.00 | Untested | 0% |
| 4 | 1 | 23.00 | Untested | 0% |
| 4 | 2 | 23.50 | Untested | 0% |
| 4 | 3 | 24.00 | Untested | 0% |
| 4 | 4 | 25.00 | Untested | 0% |
| 4 | 5 (OG) | 26.00 | Untested | 0% |
| 5 | 1 | 28.00 | Untested | 0% |
| 5 | 2 | **28.30** | Joined and loaded the map on the Erbium stack; full match play pending | **80%** |
| 5 | 3 | 29.00 | Untested | 0% |
| 5 | 4 | 29.40 | Untested | 0% |
| 6 | 1+ | TBD | Untested | 0% |

Want your version in the next row? Open a version-support issue with your
capture and logs - that is the fastest way a version climbs this chart.
