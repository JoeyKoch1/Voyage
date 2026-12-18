# Voyage

A from-scratch **Rust game server for Fortnite**, built by re-implementing the Unreal Engine networking protocol layer by layer against the engine source and captures from a real client.

> Status: work in progress. The protocol crates are solid and tested; the server is validated in the test suite and against a real 28.30 client at the stateless-connect layer.

## Status

**Target version: 28.30** (Chapter 5 Season 2) · **Progress: 80%**

| Milestone | State |
|---|---|
| Bit codec & packet primitives | done |
| Real UE control messages (NMT table) | done |
| Packet + bunch header from engine source | done |
| Stateless-connect handshake (HMAC cookie, version negotiation) | done - accepted by the real client |
| Beacon handshake & reservation/login RPCs | done in code - beacon handshake accepted by the real client |
| Control-channel login flow (Hello → Join) | implemented; validated live on the Erbium stack |
| Join-to-map (spawn, possession, replication) | implemented; real client joined and loaded the map |
| Real client joins a match | done - spawn island reached; full match play pending |

Progress is updated whenever a milestone is verified (and mirrored in
[docs/SUPPORT.md](docs/SUPPORT.md), which tracks every Fortnite version).

## Architecture

```
crates/
  ue-bits/     bit codec (bit-packed ints, strings, names, GUIDs, quantized values)
  ue-net/      packet layer: FNetPacketNotify header, bunches, control messages,
               stateless-connect handshake, packet capture analysis
  ue-rep/      replication: property tags and values, NetGUID exports and cache
  schema-gen/  SDK dump -> schema JSON -> generated Rust types
  game-types/  generated replicated actor types (28.30 SDK dump)
  server/      connection state machine, shared world, match loop, interest
               management, content beacon, UDP server binary
  bot/         headless test client driving the server end to end
```

The protocol crates are **sans-IO**: bytes go in, structures come out, so captures can
be replayed deterministically in tests.

## What is implemented

- Bit codec matching Unreal's `FBitWriter`/`FBitReader` semantics.
- Packet header (`FNetPacketNotify`): 14-bit sequence numbers, ack history words,
  packet info payload.
- Bunch header: control/open/close, close reason, replication-paused flag,
  reliable sequence, packed channel index, partial-bunch flags.
- Control channel messages (`NMT_Hello`, `Challenge`, `Login`, `Welcome`,
  `Netspeed`, `Join`, beacon messages, ...) with the engine's exact indexes
  and parameters.
- Stateless-connect handshake: version negotiation, HMAC-SHA1 cookie
  generation and validation, restart-handshake requests, anti-amplification
  padding.
- Connection state machine (stateless -> challenge -> login -> welcome ->
  netspeed -> join), possession round trip, movement, gameplay RPCs,
  inventory, buildings, damage.
- Shared world replication across connections, per-viewer interest
  management with a byte budget, match phases (warmup/bus/in progress/ended),
  storm damage, elimination and winner replication.
- Content beacon: beacon control flow and party reservation RPCs.
- SDK-driven schema generation: a Dumper-7 style dump becomes schema JSON,
  then Rust types and `PropertyBag` builders using the real FName indexes.

## Build and test

```
cargo build --release
cargo test
```

Requires Rust 2021+.

## Using a real client

`server` contains a UDP server binary:

```
voyage-server 0.0.0.0:7777 --stateless --beacon 0.0.0.0:7776
```

Optional capture of every datagram: `--capture capture.log`.

## Version support

See [docs/SUPPORT.md](docs/SUPPORT.md) for every Fortnite version, its chapter
and season, and how much is done. Version-specific fixes live on
`version/<x.yy>` branches - see [CONTRIBUTING.md](CONTRIBUTING.md).

## AI disclosure

**This project is heavily supported by AI.** Much of the code, the reverse
engineering notes, the tests and the documentation were produced with AI
assistance and reviewed by a human. Treat the code accordingly: it is tested,
but read it before trusting it in production.

## License

[MIT](LICENSE) - fully open source: use, modify, distribute, including
commercially, with attribution.
