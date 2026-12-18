# Chapter 5 (28.30) handshake captures

Raw datagrams recorded from a real 28.30 client through the UDP proxy
(`reaper-server --capture ... --forward 127.0.0.1:7778`), with Erbium hosting
the relay target.

Format: `<addr> <byte len> <hex>` for client packets, `reply <len> <hex>` for
server packets.

## chapter5-handshake.log

```
client 25 bytes  01000000000000000000000000000000000000000000000004
client 25 bytes  01000000000000000000000000000000000000000000000004
client 25 bytes  01000000000000000000000000000000000000000000000004
server 21 bytes  071e18200088c92e3b0f00189b6dd2647be7b5a60d
client 48 bytes  471a20000888c92e3b070000000000000000000000000000000000000000000000000000000000c097e20a2152806a1b
server 22 bytes  471a20300888c92e3b0f0068cce9127ed0008a975d0b
```

## What is confirmed

- The client opens with a probe that is a single set bit plus padding: the
  server is expected to answer with a challenge before any real data flows.
- The server challenge carries a 4-byte cookie at **byte offset 5**
  (`88 c9 2e 3b`), and the client echoes the same 4 bytes at the same offset in
  its answer. This is pinned by the `captured_chapter5_handshake_echoes_cookie`
  test in `ue-net`.
- The first three bits of both challenge and answer are `111`; the prefix
  before the cookie differs from the challenge only in isolated bits
  (version/flag fields).
- Packets are bit-packed LSB-first with the usual "highest set bit terminates"
  rule (`ue-bits` decodes the payload lengths correctly: 194 / 163 / 379 bits).

## Bit-level comparison of the first 40 bits

```
challenge   11100000 01111000 00011000 00000100 00000000
answer      11100010 01011000 00000100 00010000 00000000
srv reply2  11100010 01011000 00000100 00001100 00010000
```

- All three start with `111` and place the cookie at bit 40.
- The answer differs from the challenge at bits 6, 10, 19, 20, 21, 29, 36.
- The second server reply differs from the answer only at bits 28 and 29.
- Byte 4 bit 3 (bit 36) is set in both post-challenge packets but not in the
  challenge itself - a candidate for a "has session" style flag.

## Two sessions compared

A second capture of the same flow (lines 7-15 of the log) separates fixed
fields from per-session values:

| Field | Session 1 | Session 2 | Verdict |
|---|---|---|---|
| challenge bytes 0-11 | `071e18200088c92e3b0f00` | `071e18200088c92e3b0f00` | fixed |
| challenge tail | `189b6dd2...` | `40e9dac3...` | per-session |
| answer bytes 0-11 | `471a20000888c92e3b07` | same | fixed |
| answer tail | `...c097e20a2152806a1b` | `...f02b4507184d863816` | per-session |

So the 4-byte value at bit 40 is identical across sessions - and diffing the
client answer against the server ack within a session shows **no other echoed
field exists** (past bit 100 the longest shared run is a dozen bits). That
makes it the handshake cookie, derived deterministically by Erbium. Pinned by
the `captured_chapter5_handshake_stable_field` and
`captured_chapter5_no_echo_beyond_the_cookie` tests.

## The UE5 stateless-connect model (from the engine's netcode docs)

The packets belong to `StatelessConnectHandlerComponent`, which runs before
any `UNetConnection` exists. Its wire model explains the shape:

- Client initial packet: `[magic header] [bHandshakePacket=1]
  [bRestartHandshake] [SecretIdPad] [filler to prevent amplification]`.
  Our capture matches exactly: three bits `1 0 0` and then zero filler
  (25 bytes total).
- Server challenge: `[magic header] [handshake type fields] [ActiveSecret bit]
  [Timestamp: double] [Cookie: 4 bytes] [random data] [terminator]`.
  The cookie is derived from the client address + a rotating secret +
  timestamp - so it changes per session, and the timestamp/random bytes are
  what differs in the tail.
- Client response echoes secret id, timestamp and cookie.
- The server regenerates the cookie and, on success, seeds the packet
  sequence numbers from the first `int16`s of the cookie.

This means the stable prefix is magic/version fields, and the remaining
decode work is to find the exact bit offsets of the secret id, timestamp,
cookie and random block inside the variable tail.

## Real client against our Rust server

Captured by `reaper-server --stateless --capture capture-real-client.log`
(client retrying, our replies not accepted yet):

- The `88 c9 2e 3b` field is sent by the **client**, not issued by the server
  (Erbium merely echoed it) - it is a client-side constant.
- One field increments with every retry (`0x08 -> 0x10 -> 0x18 -> 0x20`).
- A full-bit scan finds **no plausible elapsed-time double anywhere** in the
  packet, so it is not an engine challenge response; the client is still
  retrying its initial connect.

## Packet header (from the 5.4 engine source)

`UNetConnection::ReceivedPacket` reads a `FNetPacketNotify::FNotificationHeader`
(`Net/NetPacketNotify.h`): 14-bit sequence numbers
(`SequenceNumberBits = 14`), a sequence history of up to 256 entries, then
packet-info bits (jitter clock as a bounded uint32, server frame time bit).
This replaces the earlier 10-bit guess in `ue_net::PacketHeader`.

## Staged replay limits

Replaying captured server replies stage by stage gets the client through the
challenge (it answers), but a replayed challenge ack from an older session is
not accepted: the client stops instead of advancing to the next stage. So the
ack is validated against client-side state (timestamp/cookie), and replay
cannot drive the handshake further - the real handshake math has to be
implemented (that is what `ue-net`/`server` are for).

## Post-handshake packet family (unidentified)

`real-client-full-1.log` records a full exchange where the client passes the
stateless handshake against our server and then sends 12-25 byte packets
(`47 cc 94 b2 ...`, `47 60 5e ef ...`, `87 4c ...`) that do not match any
layout we can detect:

- The engine's `StatelessConnectHandlerComponent::Incoming` consumes a
  leading `bHandshakePacket` bit from **every** packet, so regular packets are
  `[0][FNetPacketNotify header][bunch]`.
- The packet search (`decode_capture --packet-search`) checks offsets 0-16 for
  a header whose history word count fits the packet and whose 14-bit sequence
  advances (retransmit-tolerant) per address. No offset satisfies both, so
  this traffic is either compressed/encrypted by a handler we do not model
  (the client log lists `OodleNetworkHandlerComponent`) or belongs to a
  different net driver.
- `real-client-accepted-1.log` proves the stateless challenge itself is
  accepted by the real client (it echoes our timestamp and HMAC cookie).

Next: trace the handler chain applied to regular packets in `NetDriver.cpp`
before concluding which layer these packets belong to.

## Open questions

- Exact magic-header length and the handshake type field width for this build.
- Bit offsets of the timestamp (double), cookie (4 bytes) and random block in
  the challenge and response.
- The full layout needs the UE5 `NetConnection` handshake source or a capture
  of a successful join to compare against.
