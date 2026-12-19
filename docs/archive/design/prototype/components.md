# Component Spec (Port Target: `ui/` on Tauri 2 / WebView2)

Concise handoff for porting `docs/archive/design/prototype/` into `ui/` (plain TypeScript or lightweight framework; imports `docs/archive/design/tokens.css` directly). WebView2 runs Chromium, so `backdrop-filter`, CSS custom properties, and native Tauri window effects (`acrylic` / `mica`) work directly.

> **v1 scope guard:** No mirror or capture-hiding switch. Only the controls below exist until Phase 5 passes its spike.

## Shared Data Shapes

```ts
export interface PinnedWindow {
  hwnd: number;          // Win32 HWND (unique key)
  pid: number;
  title: string;         // Live window title, truncated to 1 line in UI
  appName: string;       // Process / display name for tooltips
  iconDataUrl?: string;  // Extracted HICON as PNG data URL (fallback badge if absent)
  opacity: number;       // Integer 20..100 (never 0 so windows stay recoverable)
  clickThrough: boolean; // WS_EX_TRANSPARENT active
}

export interface PickerHoverTarget {
  hwnd: number;
  title: string;
  iconDataUrl?: string;
  rectDip: { x: number; y: number; width: number; height: number }; // DWMWA_EXTENDED_FRAME_BOUNDS in DIPs
  elevated: boolean;     // True if UIPI blocks pinning (runs as administrator)
}
```

## Tauri Commands & Events

| Direction | Name | Payload |
|---|---|---|
| Command | `list_pinned` | `() -> PinnedWindow[]` |
| Command | `start_picker` | `() -> void` |
| Command | `cancel_picker` | `() -> void` |
| Command | `pin_window` | `{ hwnd: number } -> PinnedWindow` |
| Command | `unpin_window` | `{ hwnd: number } -> void` |
| Command | `unpin_all` | `() -> void` |
| Command | `set_opacity` | `{ hwnd: number, opacity: number } -> void` |
| Command | `set_click_through` | `{ hwnd: number, enabled: boolean } -> void` |
| Command | `open_main_board` | `() -> void` (called from tray flyout) |
| Command | `complete_onboarding` | `() -> void` |
| Event | `pinned://changed` | `PinnedWindow[]` (window pinned, closed externally, or restored) |
| Event | `picker://hover` | `PickerHoverTarget \| null` |
| Event | `pin://error` | `{ hwnd: number, code: 'elevated' \| 'failed', title: string }` |

---

## Components

### 1. `GlassPane` (Surface Primitive)
- **Role:** Frosted container used by `MainBoard`, `TrayFlyout`, `OnboardingFlow`, and `PickerChip`.
- **States:** `dark` / `light` (auto via `prefers-color-scheme`, overrideable with `data-theme`), `reduced-transparency`, `high-contrast`.
- **Tauri note:** Transparent frameless window with Tauri Acrylic/Mica effect underneath; `tokens.css` provides `backdrop-filter`, inner top specular bevel (`--highlight-pane`), and micro-noise grain.

### 2. `MainBoard`
- **Role:** Primary floating window showing pinned cards, prominent `Pick a window` CTA, and sticky `Unpin all` footer.
- **States:**
  - `populated` (1+ pinned windows: header count pill, top `Pick a window`, scrollable `PinnedCard` list, active `Unpin all`).
  - `empty` (0 pinned windows: swaps card list for `EmptyState`, keeps `Unpin all` visible and disabled).
  - `error-toast` (transient tiny pill on `pin://error`, e.g. `"Runs as admin"` — auto-dismisses, no paragraph).
- **IPC:** Calls `list_pinned` on mount; subscribes to `pinned://changed` and `pin://error`.

### 3. `PinnedCard`
- **Role:** Single pinned window row (`default` in MainBoard, `compact` in TrayFlyout).
- **Sub-controls:**
  - App icon badge (`iconDataUrl` or fallback glyph) + single-line truncated title (`title` tooltip on overflow).
  - `ClickThroughToggle`: icon button with `aria-pressed`, tooltip `"Click-through"` / `"Click-through on"`.
  - `UnpinButton`: `×` icon button, tooltip `"Unpin"`.
  - `OpacitySlider`: native `<input type="range" min="20" max="100" step="1">` + tabular `%` readout.
- **States:** `rest`, `hover`, `ghost` (`clickThrough === true`: periwinkle glass tint + lit ghost toggle), `removing` (150ms spring fade-out), `focus-visible`.
- **IPC:** `set_opacity` (throttled ~16ms on `input`), `set_click_through`, `unpin_window`.

### 4. `PickButton` & `UnpinAllButton`
- **`PickButton`:** Primary luminous glass CTA (`Pick a window` + hotkey keycap). Triggers `start_picker`.
- **`UnpinAllButton`:** Always-visible escape hatch pinned in footer (`Unpin all` + `Ctrl+Shift+Esc`). Triggers `unpin_all`. Disabled only when `pinned.length === 0`.
- **States:** `rest`, `hover`, `active`, `disabled` (`UnpinAllButton`), `focus-visible`.

### 5. `TrayFlyout`
- **Role:** Compact (~316px) frameless popover anchored above the system tray icon.
- **Sub-controls:** Header (`N pinned` + expand-to-board icon), compact `PinnedCard` list (or 1-line `No pinned windows`), split footer (`Pick` + `Unpin all`).
- **States:** `populated`, `empty`.
- **IPC:** Same `list_pinned` / `pinned://changed` store as `MainBoard`, plus `open_main_board`, `start_picker`, `unpin_all`.

### 6. `PickerOverlay`
- **Role:** Full-monitor transparent click-through-safe overlay rendered while picking a target window.
- **Sub-controls:**
  - Glowing target outline (`--picker-stroke`, `--picker-glow-*`, corner brackets) positioned to `rectDip`.
  - Floating glass hint chip (`PickerChip`): target icon, title, `Click`, `Esc` keycap. If `elevated: true`, switches border/chip tint to `--danger` with `"Admin"` badge and blocks click-to-pin.
- **States:** `scanning` (no target), `targeting` (outline + chip locked to `rectDip`), `elevated-blocked`.
- **IPC:** Listens to `picker://hover`; click calls `pin_window({ hwnd })`; `Esc` or right-click calls `cancel_picker`.

### 7. `EmptyState`
- **Role:** Nearly wordless zero-state inside `MainBoard`: animated concentric glass-pane emblem, `"No pinned windows"`, and `PickButton`.
- **States:** `idle` (gentle float), `reduced-motion` (static).

### 8. `OnboardingFlow`
- **Role:** 3-step first-run modal card (`Pick any window` → `Fade & click through` → `Always one tap out`) using CSS glass micro-scenes instead of paragraphs.
- **Sub-controls:** Animated visual stage, 2–4 word title + keycap, `Skip`, 3 step dots (`role="tablist"`), `Next` / `Start`.
- **States:** `step-1`, `step-2`, `step-3`, `reduced-motion` (static keyframes).
- **IPC:** `Skip` or `Start` calls `complete_onboarding` and transitions to `MainBoard`.

## Keyboard & Accessibility Baseline

- Every control is a native `<button>` or `<input type="range">` with `:focus-visible` dual ring (`--focus-ring`).
- Icon-only buttons expose both `aria-label` and a hover/focus tooltip (`[data-tooltip]`).
- State changes (`pin`, `unpin`, `unpin_all`, `clickThrough`) announce briefly via an `aria-live="polite"` region.
- `prefers-reduced-motion: reduce` collapses durations in `tokens.css`; `prefers-reduced-transparency: reduce` raises surface opacity for readability without blur.
