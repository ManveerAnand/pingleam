# winget

Manifests for [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) live in `manifests/`, in the same
folder layout. Before submitting a version: publish the GitHub release, put the installer's SHA256 in the
installer manifest (`winget hash <file>`), run `winget validate --manifest <folder>`, then open a PR to winget-pkgs
copying that folder.
