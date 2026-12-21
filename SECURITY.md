# Security Policy

## Reporting a vulnerability

**Please don't report security problems in public issues.** Use GitHub's private reporting instead:

1. Open the repository's **Security** tab.
2. Choose **Report a vulnerability**.
3. Describe the problem, the version you tested, and how to reproduce it.

Only the maintainer sees the report. I aim to acknowledge it within a week, keep you updated while it's investigated, and credit you in the release notes when it's fixed, unless you'd rather not be named.

## Supported versions

Only the **latest release** gets security fixes. ProxiShare 1.3 and later update themselves (or tell you about new versions), so staying current is a click.

| Version | Supported |
|---|---|
| Latest 1.3.x | ✅ |
| Anything older | ❌ Please update |

## What's in scope

Anything that breaks the protections described in [How ProxiShare protects you](SECURITY-MODEL.md), for example:

- a device that isn't paired getting files written, history read, or a pairing completed without the right code;
- a paired device being impersonated, or pairing being intercepted without the two codes differing;
- a received file being written outside the download folder, or overwriting an existing file;
- a device on the network crashing ProxiShare, or exhausting its memory, without being paired;
- an update being installed that wasn't signed with the ProxiShare key for that exact version.

## What's out of scope

These are known limits of the design, described in [How ProxiShare protects you](SECURITY-MODEL.md#what-proxishare-doesnt-protect-against):

- someone with access to your unlocked computer or user account;
- a device you paired yourself sending you files (that's what pairing allows);
- network observers seeing *that* two devices talk, and roughly how much data moves;
- fake device names appearing in the device list through local network discovery (they can't pair without the code);
- operating-system warnings about the unsigned installers.

Problems in a dependency are in scope when they affect ProxiShare. Known dependency advisories and why they're accepted for now are listed in the release notes.
