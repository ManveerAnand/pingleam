# Security policy

## Report a vulnerability privately

Please don't open a public issue for a security problem.

Use GitHub's private reporting: on the repository, choose **Security**, then **Report a vulnerability**
(<https://github.com/ManveerAnand/pingleam/security/advisories/new>). If that is unavailable, contact the maintainer, Manveer Anand, through the email on their GitHub profile.

Include the PinGleam version, your Windows build, what you did, and what happened. A short proof of concept helps. We reply as soon as we can, tell you when a fix ships, and credit you if you want that.

## What counts

Things we want to hear about:

- Anything that lets another program or web page drive PinGleam, such as pinning or unpinning windows.
- A weakness in the update path: signature checking, the update manifest, or the installer.
- A way to leave a window stuck in a changed state with no recovery.
- Any case where PinGleam reads another app's content, memory or files. It must not.

Not a vulnerability: Off-record not hiding a window from a camera, a phone or non-Windows capture (documented in the README), or Windows not letting PinGleam change an administrator app's windows.

## Supported versions

Only the latest release gets fixes.

## How PinGleam limits its exposure

- It changes only window styles and stacking order of other apps' windows. It doesn't inject into them.
- Its only network request is the update check on GitHub. An update installs only if its signature matches the key built into the app.
- Settings and crash-recovery data stay in `%APPDATA%\dev.windowtools.pingleam`.
- The installer is per-user and doesn't need administrator rights. It isn't code-signed yet, so Windows may show a SmartScreen warning.
