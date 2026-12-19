# GitHub launch audit · 2026-12-19

Scope: public visitor documentation, media, community files, release configuration, repository metadata and privacy. App and website source were read where needed but not edited. No desktop control, app launch, Store action, release/tag action or Git history rewrite was performed by this worker.

## Current publication state

The owner made [ManveerAnand/pingleam](https://github.com/ManveerAnand/pingleam) public during this task. [v0.1.0](https://github.com/ManveerAnand/pingleam/releases/tag/v0.1.0) was published by the coordinator's release work on 2026-12-19 at 14:14:22 UTC. The [website](https://pingleam.manveer.live), trailer destination and [privacy policy](https://pingleam.manveer.live/privacy) return HTTP 200. Store submission `9PF1BBPR810R` remains in certification per the coordinator; it will publish automatically after approval. No Store badge is active.

## Fixed

- README now uses four real 1280-wide Windows recordings (each under 5 MB), a trailer poster linking to the website, current feature/shortcut descriptions, and separate GitHub, Store and winget availability. Removed the dated competitor matrix and release/download badges that could fail before publication.
- Capture provenance distinguishes Windows desktop recording (the README Off-record loop), the local Chrome receiver (also in the trailer), and an untested remote meeting. Privacy text distinguishes live thumbnails and local window metadata from content extraction, and GitHub update downloads from checks. Store data location and update behavior are documented.
- Changelog has an empty Unreleased section and `0.1.0 - 2026-12-19`, including Peek, Remember, shortcut onboarding/editor, tray keyboard icon, 12-hour checks and the current restore/window fixes. Removed the obsolete edge-resizing limitation. Release-note source matches the current feature set and real media.
- Added Contributor Covenant 2.1, PR template and a minimal conduct-contact issue form. Existing MIT LICENSE, bug/feature forms, private security-report link and `.github/FUNDING.yml` were retained. SECURITY and CONTRIBUTING now describe current behavior and documentation-only validation.
- Repaired eight missing relative documentation targets, normalized old preview destinations outside `site/`, removed inappropriate positioning examples from research/copy notes, and replaced current HANDOFF Windows user paths with `%LOCALAPPDATA%`. Technical identifiers, historical implementation notes and the wording prohibitions in CLAUDE.md are not product claims; the standard Covenant's disability wording is retained.
- Added ignore rules for `.env`, updater private keys and private signing containers. Existing `.wrangler/`, build output, dependency and recording-output ignore rules remain in place.

## Secrets and privacy scan

Scanned all files in this worktree (including ignored files), plus 154 locally reachable commits and 1,274 unique historical blobs across all local refs at the final scan. Local refs changed during concurrent coordinator work; this is a dated scan count, not a permanent repository total. The scan checked known provider token formats, private-key headers, quoted secret assignments, email addresses, named Windows profile paths and sensitive filenames. Credential values were never copied into the report. This is a pattern scan with manual review, not a guarantee against every possible secret encoding.

- **No credential patterns, quoted secret values, `.env` files, `updater.key`, or private-key/container filenames were found in the scanned history.** The updater public key in Tauri configuration and GitHub Actions secret references are expected public configuration. The `128x128@2x.png` filename is an email-pattern false positive.
- **Local checkpoint only:** `.wrangler/cache/wrangler-account.json` contains a Cloudflare account identifier and account email in local Orca checkpoint commit `5a9b95f`. It is not an ancestor of public main (confirmed locally; coordinator also checked). No credential was found there. Do not publish Orca checkpoint refs or use `git push --mirror` / `--all` as part of release work.
- **Historical personal paths:** older HANDOFF blobs retain the local Windows user path. Current occurrences were replaced with environment-variable paths. Removing history would require a separate owner decision; none was changed.
- **Author metadata:** historical commit metadata contains the maintainer's Gmail address and generated agent attribution addresses. The coordinator reports that the owner accepts the maintainer email exposure. Public press contact addresses in launch research are third-party editorial contacts, not application credentials.
- **GitHub settings:** the API reported secret scanning, push protection and Dependabot security updates disabled at audit time. Private vulnerability reporting is enabled per the coordinator. Enabling the other protections is an owner settings decision, not part of this branch.

## Repository presentation and metadata

Root contains expected project entrypoints, policy files, the release script, CLAUDE.md and HANDOFF.md; no loose installer, raw footage, credential file or scratch output was tracked there. No files were deleted merely for appearance. Long historical handoff notes and internal launch/video plans remain publicly readable under their existing paths; the owner may choose a shorter root handoff and an archive later. Moving them now would conflict with ongoing app/site handoffs and would not remove historical exposure.

Large tracked assets are intentional: the website trailer is about 10.2 MB, its mobile cut about 4.8 MB, and README loops total about 9 MB. Screenshot/design archives and legacy `media/*` recordings add repository weight. Legacy recordings remain because `demo/verify.py` checks them; their provenance is explicit in `media/README.md`, and the current README/release notes do not feature them. No Git LFS migration or history cleanup was attempted.

GitHub About already has the correct homepage, a useful description and 20 relevant topics, so no metadata mutation was needed. Optional description refinement: “Keep notes on top while you record or present. Opacity, click-through and Windows capture exclusion. Free Windows 11 app, MIT, Rust + Tauri.” Existing topics cover Windows, Rust, Tauri, pinning, recording, presenting and productivity; no additions are necessary.

The public profile does not expose a contact email via the GitHub API. Policies therefore use private vulnerability reporting first and a request for a private contact channel as fallback; conduct requests have a dedicated form with no incident details. A monitored public contact address would make reporting more direct if the owner wants one. Buy Me a Coffee returns HTTP 403 to automated requests; the link and funding configuration agree, but a human browser check is still needed.

## CI and release sanity

- Workflow names are clear: **Windows checks**, **Draft Windows release**, **Microsoft Store MSIX**. Action revisions are pinned. Windows CI recently passed on source head `77cf11f`. This documentation branch has not run hosted CI.
- The release workflow listens for `v*` tags, checks the tag against Cargo's version, builds the locked app, bundles NSIS with GitHub-held updater secrets, verifies the updater manifest through the existing integration test, then uploads the installer and manifest to a draft. The Store workflow is manual and uploads MSIX artifacts; it does not submit to the Store. Neither workflow was changed.
- The published installer is named exactly `PinGleam_0.1.0_x64-setup.exe` (3,903,153 bytes). Downloaded bytes were hashed without running the installer: SHA-256 `14964e11eef585a13b2ec3dd228ddb152ac86138d22505d497cc67048ae37ba0`.
- Published `latest.json` reports `0.1.0`, contains a signature field, and its `windows-x86_64` URL matches that asset. This check validates manifest shape and destination, not a fresh install or signature validation run. Updater signing and Windows executable code signing are distinct; the GitHub installer remains unsigned.
- `release.ps1` only accepts a version newer than the current one; it is for subsequent releases and does not bootstrap 0.1.0. This is now explicit in CONTRIBUTING. The three-file winget manifest still has a zero SHA-256 placeholder and must not be submitted as-is.

## Validation

- All Markdown local targets and Markdown heading anchors passed (including historical docs); YAML workflow/form/funding and winget documents parsed successfully.
- Four new GIFs fully decoded, measured 1280×720 and stayed under 5,000,000 bytes; sampled contact sheets were visually reviewed. Poster copied from the finished motion package.
- Existing `python -B demo/verify.py` passed: legacy asset budgets/formats/decoding and every comparison frame's contrast checks.
- README destination checks: website, trailer, privacy, latest release and all three badge SVGs returned 200. Buy Me a Coffee returned 403. New raw media URLs become reachable on main after merging this branch.
- `git diff --check` passed. No Rust, UI or site files changed, so cargo/app tests were not rerun under the task's explicit docs-only scope. No visible desktop or remote meeting behavior was reverified.

## Steps left

1. Merge this branch through the coordinator's normal review process; recheck the rendered README, new media URLs and GitHub community profile on main. Repo visibility and v0.1.0 publication are already complete; do not repeat them.
2. If desired, use `docs/release-notes/v0.1.0.md` as the published release body after the new media is on main. Confirm the installer hash against the value above. Release-body editing remains with the release owner.
3. For winget, replace the zero `InstallerSha256` in `packaging/winget/manifests/m/ManveerAnand/PinGleam/0.1.0/ManveerAnand.PinGleam.installer.yaml` with the published asset hash, run `winget validate --manifest packaging/winget/manifests/m/ManveerAnand/PinGleam/0.1.0`, then follow the owner's manifest PR process. Add an install command only after the package is accepted and available.
4. Wait for Store certification. Verify the public listing and installation, then replace “coming soon” with the link below. Let the site owner update `site/` separately.
5. Check Buy Me a Coffee in a browser and Off-record through an actual remote viewer before claiming that particular meeting setup is verified. Consider enabling GitHub secret scanning/push protection and Dependabot security updates, and decide whether historical internal notes need presentation cleanup.

Ready after Store approval (not active in README):

```html
<a href="https://apps.microsoft.com/detail/9PF1BBPR810R">
  <img alt="Get it from Microsoft Store" src="https://img.shields.io/badge/Microsoft%20Store-Get%20PinGleam-8b5fbf">
</a>
```

Check the badge SVG returns 200 before applying it. This neutral text badge avoids relying on an unverified Store badge-image endpoint.
