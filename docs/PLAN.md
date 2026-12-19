# Plan

One page. Each phase ends at a **gate**, a check that has to pass before the next phase starts. Every step
finishes with HANDOFF.md updated and a commit (see CLAUDE.md).

## Stack: Rust + Tauri 2 (decided 2026-12-18, replaces the Electron plan in HANDOFF.md §4)

- **Rust core** (`src-tauri/`): every Windows call (pin, opacity, click-through, picker, restore, DWM thumbnail)
  through the `windows` crate. No FFI layer, no Node.
- **Web UI** (`ui/`): HTML/CSS/TS shown in WebView2, which is built into Windows 11. The glass design in `docs/archive/design/`
  carries over unchanged. Windows Mica/Acrylic behind the window comes from Tauri's window effects.
- Compared with Electron: about 5–10 MB installed instead of ~150 MB, about 30–60 MB of RAM instead of 200+, and
  faster start. Pinning is cheap work, so the gain is in size and memory, not raw speed.
- Cost: nothing is copied from Alter's code (its rules and test approach still apply), and reading Rust is harder
  for the owners. Agents write it; tests and the smoke run prove it.

## Folder layout

| Path | What |
|---|---|
| `src-tauri/` | Rust core and Tauri app |
| `ui/` | the app's web UI (ported from `docs/archive/design/`) |
| `docs/archive/design/` | design tokens and the clickable glass prototype |
| `brand/` | name, positioning, SEO metadata, brand brief, ChatGPT image prompts, final logo files |
| `site/` | landing page (later) |
| `docs/archive/spike/` | throwaway Rust experiments from Phase 0 |
| `docs/` | this plan, design brief |

## Phase 0: Foundations (running now, in parallel)

| Track | Who | Output | Gate |
|---|---|---|---|
| 0a Spike | Astra 6.3 (Codex) | measured table: pin / opacity / click-through / foreign capture-hide / DWM mirror / wheel forwarding, per app | **G1**: pin + opacity + click-through work on most apps |
| 0b Glass design | Neon (Antigravity) | `docs/archive/design/tokens.css`, prototype, screenshots | **G2**: owner approves the look |
| 0c Name and brand | Astra 6.3 (Codex) | name top 3, positioning, SEO metadata, brand brief, ChatGPT prompts | **G3**: owner picks the name |

Owner tasks in Phase 0: approve the look (G2), pick the name (G3), run the ChatGPT image prompts, and run the
Zoom/Meet/Teams whole-screen share test after the spike.

## Phase 1: Core app (after G1)

Tauri scaffold, tray, global hotkeys, single instance, settings file. Pin foreground window, unpin, opacity
up/down, click-through, **unpin all (always works)**, restore on quit and after a crash, closed-window cleanup,
"runs as admin" message. The state/restore logic gets unit tests (`cargo test`, Win32 behind a trait) plus a
smoke test that pins its own test window, checks the result, quits and checks the window was restored.
**Gate G4:** `cargo test` + smoke pass.

## Phase 2: Glass UI in the app (after G2 + G4)

Port the prototype into `ui/`: main board, tray flyout, first run. Click-to-pick overlay with the glowing outline
(HANDOFF §6 rules for picking the right window and DPI). **Gate G5:** the owner uses it for a day.

## Phase 3: Brand and listing (after G3 + logo files)

Name in the app, icon set (`.ico` sizes, monochrome tray icon redrawn as SVG), README, landing page in `site/`
with the SEO metadata and JSON-LD from `brand/`.

## Phase 4: Ship

Tauri installer (NSIS/MSI), auto-updater, start with Windows, GitHub Releases, winget, Microsoft Store.
Decided 2026-12-18 (owner delegated): **free**, no licence keys. **No paid code-signing certificate for now**: the
Microsoft Store signs Store packages, so the Store is the warning-free channel; GitHub Releases and winget ship
unsigned (SmartScreen warns) until Azure Artifact Signing or a cert is worth it. Site lives at
`pingleam.manveer.live` (owner's domain, DNS on Cloudflare) until a pingleam domain is bought. Repo:
github.com/ManveerAnand/pingleam (private; updater and public downloads need it or its releases public).

## Phase 5: Private mirror mode (only if spike step 4 passed)

Pinner's own window, left out of capture, showing a live DWM thumbnail of the target. Own smoke check: the mirror
is absent from an OS capture with hiding on and present with it off. No UI switch for it before then.
