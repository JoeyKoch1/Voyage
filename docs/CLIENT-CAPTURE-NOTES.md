# 28.30 client capture notes: the post-handshake packet family

Analysis of real Fortnite 28.30 client traffic captured against our Rust server on
this PC. This document records what the datagrams prove, what they only suggest,
and which tests were run to tell the two apart.

**Short version:** the small packets that follow the stateless handshake carry the
stateless framing prefix, but the `FNetPacketNotify` packet header cannot be found
in them at any bit offset. The most a capture alone can say is that a packet-handler
layer between the engine's packet writer and the socket is transforming them
(compression or a non-avalanche cipher), and neither can be inverted from these
captures without the client's handler configuration/keys.

---

## 1. Inputs and method

Captures (format `<addr> <byteLen> <hex>` for client packets,
`reply <len> <hex>` / `beacon-reply <len> <hex>` for server packets):

| File | Use |
|---|---|
| `real-client-accepted-1.log` | client accepted our stateless challenge (echoed timestamp + HMAC cookie) |
| `real-client-full-1.log` | full exchange, two client sockets |
| `real-client-full-2.log` | full exchange, two client sockets, longest run |
| `real-client-full-3.log` | full exchange, two client sockets |
| `real-client-beacon-1.log` | beacon-driver handshake packets (client ids 3 and 4) |

Tools:

- `gameserver/rust/crates/ue-net/src/bin/decode_capture.rs`
  - existing: `--packet <hex>`, `--search <file>`, `--packet-search <file>`
  - new in this pass: `--family-scan <file>` (see section 6.2)
- `gameserver/rust/crates/ue-net/src/lib.rs` - `PacketHeader`, `BunchHeader`,
  `StatelessPacket`
- `ue-source/` - the sparse UE 5.4 checkout shipped with this repo
  (`NetPacketNotify.cpp`, `NetConnection.cpp`, `StatelessConnectHandlerComponent.cpp`,
  `PacketHandler.cpp`)

Engine facts quoted below are from the files in that checkout, with `file:line`.

## 2. Bit conventions

UE's `FBitWriter` writes fields least-significant bit first. Every field below is
read that way (`ue-bits` does the same). A datagram's payload length is taken from
the highest set bit of the last byte: `len*8 - leading_zeros(last) - 1`.

## 3. The family under analysis

Post-handshake packets are the ones on the beacon sockets that keep the stateless
prefix but have the handshake bit clear. Counts per file (client packets only):

| File | Socket | 12B | 25/26B | other |
|---|---|---|---|---|
| full-1 | :59745 | 115 | 6x25B + 23x26B | 19B, 52B, 54B |
| full-1 | :59746 | 115 | 3x25B + 26x26B | 46B, 51B, 53B |
| full-2 | :62999 | 54 | 1x25B + 13x26B | 19B, 48-56B stateless packets |
| full-2 | :63000 | 114 | 6x25B + 23x26B | 46B, 54B |
| full-3 | :59263 | 115 | 1x25B + 28x26B | 19B, 52B, 53B |
| full-3 | :59264 | 114 | 3x25B + 26x26B | 46B, 48B, 50B |
| accepted-1 | :60707 | 114 | 26x25B + 3x24B | 19B, 50B, 54B |
| accepted-1 | :60708 | 53 | 2x25B + 12x26B | 46B, 48-56B |

The rhythm inside a socket is fixed: four 12-byte packets, then one 25/26-byte
packet, repeated. Example (`real-client-full-2.log`, socket :63000, lines 13-25):

```
87605e04ef33ff4ae47180567c37977c41856281852403c62a  25B
874cb84f58397e9e1f04c301                          12B
874cb86f58397e9e1f14cc01                          12B
874cb88f57397e9e1f14d901                          12B
874cb8af57397e9e1f14ea01                          12B
876c5ec4f04bc22511d89aadde08984be0ab5b2e5ec709f66c2b  26B
...
```

## 4. Proven: the stateless framing prefix is still present

Every packet in the family starts with the same 10-bit framing the handshake packets on
the same socket use (`StatelessConnectHandlerComponent.cpp:131-133`, written in
`Outgoing` at `:1242-1263`): 4 magic bits, 2 session-id bits, 3 client-id bits, then the
handshake bit.

Evidence, socket :62999 (`real-client-full-2.log`):

| Packet | bits 0-3 (magic) | bits 4-5 (session) | bits 6-8 (client) | bit 9 (handshake) |
|---|---|---|---|---|
| handshake `471a2000...` (line 5) | 0111 | 00 | 001 | 1 |
| family `47603e88...` (line 113) | 0111 | 00 | 001 | 0 |
| family `47cc4a08...` (line 145) | 0111 | 00 | 001 | 0 |

Socket :63000 in the same capture is client id 2:

| Packet | magic | session | client | handshake |
|---|---|---|---|---|
| handshake `871a2000...` (line 9) | 0111 | 00 | 010 | 1 |
| family `876c5e04...` (line 19) | 0111 | 00 | 010 | 0 |

The client id is consistent per socket before and after the handshake and differs
between sockets (1 and 2 here, 3 and 4 in `real-client-beacon-1.log`: `c71a...`, `071b...`).
Magic is always `0111` from the client; the server's replies start with `0000`
(e.g. `401a2008...`), i.e. the two sides use different magic values, and magic is only
verified when `net.VerifyMagicHeader` is on (it is off by default,
`StatelessConnectHandlerComponent.cpp:300-305`).

Note: the handshake-layout search (`--search`) also accepts magic=9 with no
session/client bits; that is the same bits reinterpreted. The per-socket client-id
values above are what makes the 4+2+3 reading the useful one.

## 5. Proven: the packet-handler termination bit

Every 12-byte packet ends with byte `0x01`, e.g. `474c7497973f7e9e1f74d701`. Its last
set bit is bit 88. `PacketHandler::Outgoing_Internal` appends a single `1` bit after the
handler chain (`PacketHandler.cpp:808-814`), so the handler output is 88 bits and bits
89-95 are zero padding. `UNetConnection::FlushNet` also appends its own termination bit
inside the packet (`NetConnection.cpp:2159-2160`), before the packet handlers run.

## 6. Proven: the FNetPacketNotify header does not fit

The documented header (`NetPacketNotify.cpp:169-251`) is a packed `uint32`
(`HistoryWordCount-1` in bits 0-3, `AckedSeq` in 4-17, `Seq` in 18-31), then
`HistoryWordCount` 32-bit history words, then (UE 5.4) a packet-info bit.

### 6.1 At the natural offset (bit 10)

After the 10-bit prefix, the packed header should start at bit 10. It does not fit:

| Packet | nibble at bit 10 (history words) | Verdict |
|---|---|---|
| `474c7497973f7e9e1f74d701` (12B) | 3 -> 4 words | 32+128 = 160 bits > 96-bit datagram |
| `47cc94b2463e7e9e1f74fc01` (12B) | 3 -> 4 words | same |
| `476c5eefa72b1a757839bad7d39608ebc606d8760abf41a0f02f` (26B) | 11 -> 12 words | > 8-word maximum, and > 208-bit datagram |
| `87605e04ef33ff4ae47180567c37977c41856281852403c62a` (25B) | 8 -> 9 words | > 8-word maximum |

### 6.2 Brute force at every offset (`--family-scan`)

`--family-scan` tries every prefix 0-20 (plus 0-2 "extra" bits for a possible handler
bit such as Oodle's) and, for each packet, reads a notify header, its history and
packet info, then requires that the very next bits are exactly the connection
termination bit and the handler termination bit followed by zero padding
(`exact_end`). Result for all four captures: **`exact_end` is 0 at every offset**
(the header parse itself succeeds for at most 93 of 215 packets at any offset, which
is chance level for a 4-bit field).

### 6.3 No advancing 14-bit sequence anywhere

The outgoing `Seq` must advance by one per packet sent from a socket (retransmits may
repeat it). Scanning every 14-bit window at offsets 0-82 of every packet, grouped by
address, **no offset in any of the four captures** satisfies "repeat or +1" for the
whole stream. This is the strongest single negative: the sequence number is not
present in plaintext anywhere in the datagram.

### 6.4 The 12-byte datagram is not a legal NetConnection packet size

96-bit datagram - 10-bit prefix - 1 terminator = 78 bits for the `UNetConnection`
payload. Under the engine layout:

- bare header, 1 history word, no packet info, no bunch: 32+32+1+1 = 66 bits;
- adding the smallest possible bunch: 9 bits of flags + `BunchDataBits`
  (`ReadInt(MaxPacket*8)`, at least ~12 bits) >= 21 more -> >= 87 bits;
- header with packet info (first packet of a frame): +19 bits -> >= 85 bits.

78 bits matches none of these. 66 + 12 unexplained bits is the closest shape, and a
12-bit field does not exist in the model. With 2 history words the header alone
(97 bits) exceeds the datagram.

Conclusion: for these packets the bytes after the prefix are not a plaintext
`[FNetPacketNotify header][history][packet info][bunch]` stream.

## 7. Proven invariants

1. **A constant 24-bit region.** All 794 twelve-byte packets across the four captures
   have bits 48-71 equal to bytes `7e 9e 1f` (value `0x1f9e7e`):
   `474c7497 973f 7e9e1f 74d701`, `874cb84f 5839 7e9e1f 04c301`, ... This holds
   across sockets and across sessions.
2. **Shared suffixes between sockets.** At the same instant the two sockets emit
   packets whose tails are identical, e.g. `real-client-full-2.log` lines 144/145:
   `874cb88f4c397e9e1f24cc01` and `47cc4ac8df3f7e9e1f24cc01` share bytes 6-11, and
   the next pairs (`...b4de01`, `...04e901`, `...94fb01`) do the same. A per-packet
   nonce cipher (AES-GCM/CTR/ChaCha) cannot do this: one changed plaintext bit would
   avalanche the whole tail.
3. **Structured head, random tail.** Byte statistics over 36 twenty-six-byte packets:
   byte 0 has 2 values (`87`/`47`), byte 1 is always `6c`, byte 2 has 2 values
   (`5e`/`3e`), byte 3 has 11, byte 4 has 22, and bytes 5-24 each have 30-36 distinct
   values out of 36. The payload after roughly byte 5 is high entropy.

## 8. Hypotheses

### 8.1 Oodle compression

The client's handler list includes `OodleNetworkHandlerComponent` (noted in
`gameserver/rust/captures/README.md`), and the SDK dump has its enums. Its wire format is
`[1 bit bCompressedPacket]`, and if compressed `SerializeInt(size-1, MAX_OODLE_PACKET_BYTES)`
then the Oodle bytes (`OodleNetworkHandlerComponent.cpp`,
`SerializeOodlePacketSize`).

For it: deterministic, dictionary-based, and it preserves repeated input, which is
consistent with the invariants in section 7.

Against it:
- If Oodle is active it is the outermost handler (it must be first on receive,
  `OodleNetworkHandlerComponent::Incoming`; receive runs handlers in reverse,
  `PacketHandler.cpp:608`, so it is last on send). Then bit 0 is the compressed flag.
  Bit 0 is 1 in every packet, and the 10-bit size field at bits 1-10 does not match
  the content: it reads 548 for `474c7497973f7e9e1f74d701`, 580 for
  `874c41458e387e9e1fa4eb01`, 548 for `476c5eef...` and 68 for `87605e04...`.
  A keepalive should decompress to roughly 12 bytes, not hundreds.
- Under that reading the stateless prefix would live *inside* the compressed blob, so
  the clean per-socket magic/session/client pattern of section 4 would be a
  coincidence of compressed bytes.
- The client log only says the component is configured; a 12-byte ack is below any
  sensible compression threshold and Oodle itself refuses to send data that expands.

Most likely Oodle is configured but inactive on these connections (no dictionary,
`bEnableOodle` false); if it is active, it is the outer layer and we cannot read
past it without the dictionary.

### 8.2 AES-GCM

`AESGCMHandlerComponent` exists in the client (SDK dump). It cannot explain the
packets: a GCM IV plus a 16-byte tag does not fit in 12 bytes, and GCM output would
avalanche, contradicting section 7.1/7.2. It may become active later in the join
(after the encryption key exchange), so these captures would predate it.

### 8.3 XOR stream cipher or ECB block cipher

`XORStreamEncryptor` XORs with a fixed repeating key and no nonce
(`XORStreamEncryptor.cpp:20-29`); `BlockEncryptionHandlerComponent` encrypts
16-byte blocks independently in ECB mode. Both are "small change in, small change
out" and thus compatible with section 7. XOR would also explain the byte-level
+0x20 stepping seen in the 12-byte stream: `...97 97`, `...b7 97`, `...d7 97`,
`...f7 97`, then `...37 97`, `...57 97` - a counter under XOR with a fixed key keeps
local structure.

For it to explain identical bytes across sockets and sessions, both connections and
all four capture sessions would have to use the same key. That is possible if the key
comes from a constant token (the `?EncryptionToken=` URL option, `NetDriver.cpp:401`)
rather than a random per-connection secret. Not proven.

### 8.4 Internal-ack (beacon/replay) framing

`UNetConnection::ReceivedPacket` skips the notify header entirely when
`IsInternalAck()` (`NetConnection.cpp:2857-2860`), and such packets have no packet
info either. If the beacon sockets were internal-ack, the bytes after the prefix
would start directly with a bunch header. Tested at bit 10:

| Packet | control | open | close | paused | reliable | ChIndex |
|---|---|---|---|---|---|---|
| `47641ef1b7222fe8bb580f12fb2355ef285d11f56d044a35` | 1 | 0 | 0 | 1 | 1 | 30 |
| `474c7497973f7e9e1f74d701` | 1 | 1 | 0 | 0 | 1 | 116 |
| `47605eefe7f9bdd8838d573124964c8373af06d42170cb662f` | 0 | - | - | 0 | 0 | n/a |

A control message must be on channel 0, so those are not control bunches.
`--family-scan` finds no offset where the whole family parses as a channel-0
control bunch (`bunch_ch0` is 0 at every natural offset). So this is not a clean
internal-ack packet either. (Also, `USimulatedClientNetConnection` is the only
in-tree connection that sets internal ack; the beacon connection type is not in the
checkout.)

### 8.5 Something else on the socket

The 12-byte datagrams are too regular to be arbitrary: they alternate with the
26-byte ones 4:1 and share the prefix. Whatever they are, they belong to the same
two sockets and the same client process.

## 9. What the client appears to be doing

- Both sockets keep sending after the stateless challenge is accepted, but the server
  never sends a `NetConnection` packet back (all server lines are 52-byte stateless
  replies), so the client is stuck before the control-channel login completes.
- The 12-byte packets have the shape of ack/keepalive-only sends
  (`UNetConnection::FlushNet` writes a bare header when the send buffer is empty,
  `NetConnection.cpp:2141-2148`).
- The 25/26-byte packets are the only ones carrying a payload; they repeat every
  fifth packet, like a reliable control bunch being retried (e.g. `NMT_Hello`, or
  `NMT_BeaconJoin` on the beacon). This is inference, not proof: their payload cannot
  be read through the unknown transform.

## 10. What would unblock further decoding

1. A capture where the server answers the post-handshake traffic (a real
   `NetConnection` reply), so both directions of the same packet family exist.
2. The client's PacketHandler chain for these drivers (order and enable flags of
   Oodle/AES/stateless), e.g. from `DefaultEngine.ini`/client logs.
3. If Oodle is active: the client dictionary (`.udic`).
4. If AES is active: the encryption key/token.
5. Alternatively, a client build with `net.OodleMinSizeForCompression`/Oodle disabled
   and encryption off, which would make the header readable.

---

## Appendix A: exact packets cited

```
474c7497973f7e9e1f74d701                         12B  family ack, HWC nibble at bit10 = 3
874c41458e387e9e1fa4eb01                         12B  family ack (other socket)
47cc94b2463e7e9e1f74fc01                         12B  full-1 ack for :59745
874cb84f58397e9e1f04c301                         12B  full-2 ack for :63000
47cc4a08a13f7e9e1fb4de01                         12B  full-2 ack for :62999
874cb88f4c397e9e1f24cc01 / 47cc4ac8df3f7e9e1f24cc01   identical tails, same instant
476c5eefa72b1a757839bad7d39608ebc606d8760abf41a0f02f  26B  HWC nibble at bit10 = 11
87605e04ef33ff4ae47180567c37977c41856281852403c62a  25B  HWC nibble at bit10 = 8
47641ef1b7222fe8bb580f12fb2355ef285d11f56d044a35  24B  bunch probe: control/open/reliable, ChIndex 30
```

## Appendix B: repro commands

From `gameserver/rust`:

```
cargo run -q -p ue-net --bin decode_capture -- --family-scan ..\..\captures\real-client-full-2.log
cargo run -q -p ue-net --bin decode_capture -- --packet-search ..\..\captures\real-client-accepted-1.log
cargo run -q -p ue-net --bin decode_capture -- --search ..\..\captures\real-client-1.log
cargo run -q -p ue-net --bin decode_capture -- --packet 474c7497973f7e9e1f74d701
cargo test
```

## Appendix C: summary table

| Question | Answer | Confidence |
|---|---|---|
| Stateless prefix present? | yes, 10 bits (magic 0111, session, client id, handshake bit 0) | proven |
| Packet-handler terminator? | yes, last set bit of 12B packets at bit 88 | proven |
| FNetPacketNotify header at any offset? | no | proven for offsets 0-20 (+0-2), and by sequence scan 0-82 |
| Outgoing Seq present in plaintext? | no | proven by scan |
| Compressed? | possible (Oodle in chain) but the Oodle bit/size reading contradicts the prefix and sizes | unproven |
| Encrypted? | not with a per-packet nonce; XOR/ECB not excluded | unproven |
| What the client sends? | ack/keepalive packets plus a repeated reliable control bunch | inferred |

## PacketHandler chain (from the client log, 2026-12-18)

```
PacketHandlerLog: Loaded PacketHandler component: OodleNetworkHandlerComponent ()
PacketHandlerLog: Warning: PacketHandler encryption component is configured as
    AESGCMHandlerComponent, but it won't be used because the cvar net.AllowEncryption is false.
PacketHandlerLog: Loaded PacketHandler component: StatelessConnectHandlerComponent
```

Conclusions:
- No encryption is active on these connections.
- The chain order is Oodle -> StatelessConnect, so after the stateless bit the
  NetConnection packet header is next.
- Oodle only activates after its handshake is negotiated; our server never
  negotiates it, so the captured traffic should be plaintext at that point.


## Additional invariant observed in the live captures (2026-12-18)

In the 12-byte packets `87 cc 84 .. .. 3c 7e 9e 1f .. .. 01`, one 16-bit
little-endian region decreases by small steps from packet to packet
(e.g. `9c c3` -> `bc c1` -> `dc c0` -> `fc ff` -> `1c fa`), consistent with a
truncated millisecond timestamp or a wrapping counter, while `7e 9e 1f`
stays constant across all packets. This supports the "ack/keepalive style
send" hypothesis: the packets carry timing state, not game state.

## Working reference exchange (captures/working-match-reference.log)

A full successful match captured through the Voyage proxy (1715 lines,
217 client packets, 632 host replies). New facts from comparing directions:

- The `7e 9e 1f`-like region at bits 48-71 is NOT client-only: the host's
  replies carry it too (`7e9e1f` 12x, `7f9e1f` 18x in the first 300 packets,
  with variants like `7e7e2d`, `7ede1f`). It is a header field that varies
  slowly - consistent with sequence/ack state, not a magic constant.
- The 10-byte family appears in BOTH directions with mirrored structure:
  client `47c8 9397 1836 7e32 2e32` vs host `47c8 6586 6302 7e32 2e32` -
  same length, same prefix/suffix, differing middle (ids/counters).
- Larger client bunches (e.g. 937 bytes) are answered by 64-byte host
  replies - the reference for the control-channel exchange.
