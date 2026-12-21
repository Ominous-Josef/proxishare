# How ProxiShare Protects You

ProxiShare moves files directly between your own devices on your local network. This page explains what keeps those transfers private and under your control, and, just as important, what it doesn't protect against.

To report a problem, see the [security policy](SECURITY.md).

---

## In short

- **Every device has its own key.** It's created on first launch and never leaves the device.
- **Pairing ties devices to each other's keys.** You confirm a 6-digit code that only matches if nobody is in between.
- **After pairing, a device is recognised by its key, not its name or address.** A copy of a paired device's name or ID is refused.
- **Nothing is written to your disk until you accept it,** and existing files are never overwritten.
- **Devices you haven't paired can do very little:** they can't send files, read history or flood you with prompts.
- **Updates are signed,** and an update is only installed if its signature matches the ProxiShare key for that exact version.
- **No accounts, no cloud, no servers.** The only connection outside your network is an optional update check.

---

## Device identity

On first launch, ProxiShare creates an **Ed25519 key pair** for the device. The private key is stored in ProxiShare's data folder (readable only by your user account on Linux and macOS) and is never sent anywhere.

A device is identified by the **fingerprint of its public key** (a BLAKE3 hash). Names and device IDs are just labels; the key is what counts.

## Connections

All connections use **QUIC with mutual TLS 1.3**. Both devices present a certificate for their key, and both prove they hold the matching private key during the handshake. Older TLS versions are refused. File contents, names and history are encrypted on the way; nobody on the network can read or change them.

## Pairing

Two devices must be paired before they can exchange files.

1. On device **A**, you choose **Pair** next to device **B**.
2. A shows a **6-digit code**. B asks you to type the code A shows.
3. If the code matches, each device records (**pins**) the other's key.

The code is computed from **both devices' keys and IDs** plus a fresh random value from each side. A commits to its random value before seeing B's, so neither side, and nobody in between, can choose values that make the codes match. An attacker intercepting the connection would hold different keys on each side, so **A and B would show different codes** and the pairing fails.

Limits on pairing:

- **3 attempts** at typing the code, then the request is discarded.
- A request **expires after 5 minutes**.
- A device claiming another device's ID can't block or replace the real request: requests are kept apart by key, and only the one whose code you type is accepted.
- Each network address can hold at most **3 open pairing requests** (64 in total), and new requests wait their turn instead of replacing a dialog you're typing in.

## After pairing

- **Receiving:** files and history are only accepted from a device holding the **pinned key**. A device that copies a paired device's name or ID is refused before any file moves.
- **Sending:** when ProxiShare connects to a paired device, the handshake itself requires the pinned key. If another machine has taken that device's address, the connection stops **before ProxiShare identifies itself** to it.
- **Reinstalled devices** get a new key. ProxiShare reports a key change instead of silently trusting it; use **Forget** on that device, then pair again.
- Paired devices share only the history of **transfers between the two of them**.

## Receiving files

- **Nothing is written until you accept the offer.** Auto-accept for paired devices is **off by default**.
- **Existing files are never overwritten.** A numbered copy is saved instead, such as `photo (1).jpg`.
- **Paths are checked.** Incoming names can't contain `..`, absolute paths or drive letters, and writes are refused if a link would redirect them outside the download folder.
- **Every file is verified** against a BLAKE3 hash computed by the sender. A corrupted or truncated file is discarded.
- The order of protocol messages, the declared sizes, and message and chunk sizes are all enforced.

## Devices you haven't paired

Anyone on your network can reach ProxiShare, so devices that aren't paired get very little:

- They can only send small messages (**64 KB** at most, enough to ping or ask to pair), and must send their first message within **10 seconds**.
- Each network address can hold at most **4 connections** (32 in total), and at most 64 handshakes run at once.
- Each connection gets **one stream**, with no extra streams or datagrams to fill up memory.
- A device that pings ProxiShare without being paired adds at most **one entry per address** to the device list (16 in total), and never replaces a device you already know.

## Updates

- **Checking:** shortly after starting, then once a day, ProxiShare downloads one small file from this project's GitHub releases over HTTPS. You can turn this off in **Settings → Updates**.
- **Installing only happens when you click.** Updates are never installed during a transfer.
- **Every update is signed.** The download is checked against the ProxiShare signing key built into the app, and the signature must also name **the exact version** being installed. A tampered download, or an old genuine release passed off as a new one, is refused with a warning.
- **Releases are checked before publishing.** Each release is built only after the test suite passes. The signing key is only available to Tauri's own build tools, never to the website-style code (npm packages) that builds the interface, and the build tools are pinned to exact versions. The release is then automatically verified (every installer has its update file, signed for that version) before it can be published.

## Privacy

- **No accounts and no servers.** ProxiShare finds devices and transfers files entirely on your local network.
- **The update check is the only outside connection.** GitHub sees your IP address and that a ProxiShare install asked, but nothing about your files, transfers or devices.

---

## What ProxiShare doesn't protect against

Being clear about these matters as much as the protections above.

- **Access to your device.** Someone who can use your unlocked computer or your user account can read your files and ProxiShare's key. The key file is protected by file permissions, not encrypted.
- **Devices you've paired.** Pairing means trust: a paired device can send you files. With auto-accept turned on, they arrive without a prompt. If a paired device is lost or compromised, use **Forget** on it.
- **Metadata.** Your network can see that two devices are talking, when, and roughly how much data moves, but not what.
- **Fake names in the device list.** Local network discovery (mDNS) isn't authenticated, so someone on your network can make a fake device appear. It can't pair without the code you confirm, and can't receive your files.
- **Unsigned installers.** The installers aren't code-signed by Apple or Microsoft, so your system may warn you on first install. Download them only from this project's GitHub releases; each file's SHA-256 checksum is shown there.
- **Untrusted networks.** ProxiShare's protections hold on any network, but on public Wi-Fi more devices can see that ProxiShare is running. Turn off **Discoverable on Local Network** if you don't want to be listed.
