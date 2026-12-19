# Security policy

## Report a vulnerability privately

Please don't open a public issue for a security problem.

Use GitHub's private reporting: on the repository, choose **Security**, then **Report a vulnerability**
(<https://github.com/ManveerAnand/pingleam/security/advisories/new>). If that is unavailable, open an issue requesting a private contact channel without including vulnerability details. The maintainer will arrange a private channel before receiving the report.

Include the PinGleam version, your Windows build, what you did, and what happened. A short proof of concept helps. We reply as soon as we can, tell you when a fix ships, and credit you if you want that.

## What counts

Things we want to hear about:

- Anything that lets another program or web page drive PinGleam, such as pinning or unpinning windows.
- A weakness in the update path: signature checking, the update manifest, or the installer.
- A way to leave a window stuck in a changed state with no recovery.
- Any extraction of another app's content, process memory or files. Window titles and app paths are used locally for pin identity; Off-record uses Windows' live thumbnail display.

Documented limits include capture by cameras, phones or capture methods outside Windows' exclusion mechanism, and the permission boundary around administrator apps. See the README for Off-record limits.

## Supported versions

Only the latest release gets fixes.

## How PinGleam limits its exposure

- It manages window styles, stacking order and Off-record placement, and uses Windows' live thumbnail display. It doesn't inject into other apps.
- GitHub builds contact GitHub for update checks at startup and about every 12 hours when enabled, and download an update when requested. An update installs only if its signature matches the key built into the app. Store builds leave updates to Microsoft Store.
- Settings and recovery data stay in `%APPDATA%\dev.windowtools.pingleam` for GitHub builds, or the package's `LocalState` folder for Store builds. Remembered-app settings contain local executable paths; recovery data contains window identifiers and original styles/placement. Review logs and screenshots before sharing them.
- [Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R) is the recommended install channel; Microsoft signs its packages. The alternate GitHub installer is per-user and doesn't need administrator rights. It isn't code-signed yet, so Windows may show a SmartScreen warning.
