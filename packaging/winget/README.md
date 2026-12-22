# winget

Current status (2026-12-22): [microsoft/winget-pkgs#511494](https://github.com/microsoft/winget-pkgs/pull/511494) is open. `winget install ManveerAnand.PinGleam` is pending that merge and index propagation. For now, [get PinGleam from Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R) or [GitHub Releases](https://github.com/ManveerAnand/pingleam/releases/latest). Do not open a duplicate PR. The 0.1.1 manifests are ready; submit them as a new PR only after the 0.1.0 PR merges.

Manifests for [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) live in `manifests/`, in the same
folder layout. Before submitting a version: publish the GitHub release, put the installer's SHA256 in the
installer manifest (`winget hash <file>`), run `winget validate --manifest <folder>`, then open a PR to winget-pkgs
copying that folder.
