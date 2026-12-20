use serde::{Deserialize, Serialize};

#[path = "mirror.rs"]
mod mirror;
use mirror::{Mirror, Placement};

#[cfg(test)]
mod tests;

pub type Result<T> = std::result::Result<T, String>;
pub type Hwnd = usize;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Original {
    pub hwnd: Hwnd,
    pub pid: u32,
    pub exe: String,
    pub class_name: String,
    pub original_ex_style: u32,
    pub was_topmost: bool,
    pub original_alpha: Option<u8>,
    #[serde(default)]
    pub color_key: u32,
    #[serde(default)]
    pub layer_flags: u32,
}

pub const PEEK_OPACITY: u8 = 10;
pub const PEEK_EFFECT: Effect = Effect {
    opacity: PEEK_OPACITY,
    click_through: true,
};

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Effect {
    pub opacity: u8,
    pub click_through: bool,
}

pub trait Windows {
    fn snapshot(&self, hwnd: Hwnd) -> Result<Original>;
    fn matches(&self, saved: &Original) -> bool;
    /// Returns true if the HWND still exists for the same process even when `matches` is false,
    /// so live pruning and unpinning restore original window styles instead of dropping them silently.
    fn still_exists(&self, _saved: &Original) -> bool {
        false
    }
    /// Returns true if the HWND belongs to the same process and was hidden (e.g. closed to tray
    /// via `SW_HIDE`) rather than minimized (`IsIconic`).
    fn is_hidden(&self, _saved: &Original) -> bool {
        false
    }
    fn apply(&self, saved: &Original, effect: Effect) -> Result<()>;
    fn restore(&self, saved: &Original) -> Result<()>;
    fn restore_placement(&self, saved: &Original, placement: &Placement) -> Result<()> {
        mirror::restore(saved, placement)
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Recovery {
    #[serde(flatten)]
    pub saved: Original,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<Placement>,
}

impl From<Original> for Recovery {
    fn from(saved: Original) -> Self {
        Self {
            saved,
            placement: None,
        }
    }
}

pub trait Journal {
    fn save(&self, entries: &[&Original]) -> Result<()>;

    fn save_pins(&self, pins: &[Pin]) -> Result<()> {
        if pins.iter().any(|p| p.placement.is_some()) {
            return Err("Cannot save Off-record placement.".into());
        }
        self.save(&pins.iter().map(|p| &p.saved).collect::<Vec<_>>())
    }

    fn save_settings(&self, _settings: &Settings) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RememberRule {
    pub exe: String,
    pub opacity: u8,
    #[serde(default)]
    pub click_through: bool,
    #[serde(default)]
    pub off_record: bool,
    #[serde(default)]
    pub chromium: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aumid: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub default_opacity: u8,
    pub min_opacity: u8,
    pub max_opacity: u8,
    pub step: u8,
    pub hotkeys: Hotkeys,
    #[serde(default)]
    pub remembered: Vec<RememberRule>,
    #[serde(default)]
    pub live_apps: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hotkeys {
    pub pin: String,
    pub unpin: String,
    pub increase: String,
    pub decrease: String,
    pub toggle: String,
    pub unpin_all: String,
    #[serde(default = "picker_key")]
    pub picker: String,
    #[serde(default = "peek_key")]
    pub peek: String,
}

fn picker_key() -> String {
    "Ctrl+Alt+Shift+W".into()
}

fn peek_key() -> String {
    "Ctrl+Alt+Shift+Space".into()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_opacity: 80,
            min_opacity: 15,
            max_opacity: 100,
            step: 5,
            hotkeys: Hotkeys {
                pin: "Ctrl+Alt+Shift+P".into(),
                unpin: "Ctrl+Alt+Shift+U".into(),
                increase: "Ctrl+Alt+Shift+ArrowUp".into(),
                decrease: "Ctrl+Alt+Shift+ArrowDown".into(),
                toggle: "Ctrl+Alt+Shift+T".into(),
                unpin_all: "Ctrl+Alt+Shift+Backspace".into(),
                picker: picker_key(),
                peek: peek_key(),
            },
            remembered: Vec::new(),
            live_apps: Vec::new(),
        }
    }
}

fn normalize_exe(exe: &str) -> String {
    exe.trim().replace('/', "\\")
}

fn exe_file_name(exe: &str) -> &str {
    let trimmed = exe.trim();
    trimmed.rsplit(['\\', '/']).next().unwrap_or(trimmed)
}

pub fn exe_matches(rule_exe: &str, window_exe: &str) -> bool {
    let rule = normalize_exe(rule_exe);
    let target = normalize_exe(window_exe);
    if rule.is_empty() || target.is_empty() {
        return false;
    }
    if rule.contains('\\') {
        rule.eq_ignore_ascii_case(&target)
    } else {
        rule.eq_ignore_ascii_case(exe_file_name(&target))
    }
}

pub fn exe_display_name(exe: &str) -> String {
    let name = exe_file_name(exe);
    std::path::Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(name)
        .to_string()
}

fn same_rule_exe(a: &str, b: &str) -> bool {
    exe_matches(a, b) || exe_matches(b, a)
}

impl Settings {
    pub fn allows_live_restart(&self, exe: &str) -> bool {
        let exe = normalize_exe(exe);
        !exe.is_empty()
            && self
                .live_apps
                .iter()
                .any(|app| normalize_exe(app).eq_ignore_ascii_case(&exe))
    }

    pub fn validate(&self) -> Result<()> {
        if self.min_opacity == 0
            || self.max_opacity > 100
            || self.step == 0
            || !(self.min_opacity..=self.max_opacity).contains(&self.default_opacity)
        {
            return Err("Check the opacity range and step in settings.json.".into());
        }
        Ok(())
    }

    pub fn rule_for(&self, exe: &str) -> Option<&RememberRule> {
        self.remembered.iter().find(|r| exe_matches(&r.exe, exe))
    }

    pub fn is_remembered(&self, exe: &str) -> bool {
        self.rule_for(exe).is_some()
    }

    pub fn upsert_rule(&mut self, mut rule: RememberRule) -> bool {
        rule.exe = rule.exe.trim().to_string();
        if rule.exe.is_empty() {
            return false;
        }
        rule.opacity = rule.opacity.clamp(self.min_opacity, self.max_opacity);
        if let Some(pos) = self
            .remembered
            .iter()
            .position(|r| same_rule_exe(&r.exe, &rule.exe))
        {
            let before = self.remembered.clone();
            self.remembered[pos] = rule.clone();
            let mut idx = 0;
            self.remembered.retain(|r| {
                let keep = idx == pos || !same_rule_exe(&r.exe, &rule.exe);
                idx += 1;
                keep
            });
            return self.remembered != before;
        }
        self.remembered.push(rule);
        true
    }

    pub fn remove_rule(&mut self, exe: &str) -> bool {
        let before = self.remembered.len();
        self.remembered.retain(|r| !same_rule_exe(&r.exe, exe));
        self.remembered.len() != before
    }
}

pub struct Pin {
    pub saved: Original,
    pub effect: Effect,
    pub placement: Option<Placement>,
    mirror: Option<Mirror>,
    editing: bool,
    recovered: bool,
}

impl Pin {
    pub fn is_chromium(&self) -> bool {
        crate::relaunch::is_chromium_class(&self.saved.class_name)
    }
}

pub struct Board<W, J> {
    pub windows: W,
    journal: J,
    journal_dirty: bool,
    pub move_wake: Option<std::sync::mpsc::SyncSender<()>>,
    pub settings: Settings,
    pins: Vec<Pin>,
    peeking: bool,
}

impl<W: Windows, J: Journal> Board<W, J> {
    pub fn new(
        windows: W,
        journal: J,
        settings: Settings,
        saved: Vec<impl Into<Recovery>>,
    ) -> Self {
        // Recovered entries exist only so failed restores remain retryable.
        let pins = saved
            .into_iter()
            .map(Into::into)
            .map(|entry| Pin {
                saved: entry.saved,
                placement: entry.placement,
                mirror: None,
                editing: false,
                recovered: true,
                effect: Effect {
                    opacity: settings.default_opacity,
                    click_through: false,
                },
            })
            .collect();
        Self {
            windows,
            journal,
            journal_dirty: false,
            move_wake: None,
            settings,
            pins,
            peeking: false,
        }
    }

    pub fn pins(&self) -> &[Pin] {
        &self.pins
    }

    pub fn is_peeking(&self) -> bool {
        self.peeking
    }

    fn source_effect(&self, effect: Effect, editing: bool) -> Effect {
        if self.peeking {
            PEEK_EFFECT
        } else {
            Effect {
                click_through: effect.click_through && !editing,
                ..effect
            }
        }
    }

    pub(super) fn mirror_effect(&self, effect: Effect) -> Effect {
        if self.peeking { PEEK_EFFECT } else { effect }
    }

    pub fn target(&self, foreground: Hwnd) -> Result<Hwnd> {
        self.pins
            .iter()
            .find(|p| p.saved.hwnd == foreground || p.mirror_hwnd() == Some(foreground))
            .or_else(|| self.pins.last())
            .map(|p| p.saved.hwnd)
            .ok_or_else(|| "No pinned windows.".into())
    }

    fn persist(&mut self) -> Result<()> {
        for pin in &mut self.pins {
            pin.placement = pin.current_placement();
        }
        let result = self.journal.save_pins(&self.pins);
        self.journal_dirty = result.is_err();
        result
    }

    fn checkpoint(&mut self, changed: bool) -> Result<()> {
        let retry = self.journal_dirty;
        if changed
            || retry
            || self
                .pins
                .iter()
                .any(|pin| pin.current_placement() != pin.placement)
        {
            // Retry a failed write on the next tick without repeating the warning.
            if let Err(e) = self.persist()
                && !retry
            {
                return Err(e);
            }
        }
        Ok(())
    }

    pub fn prune(&mut self) -> Result<bool> {
        let mut changed = false;
        let mut errors = Vec::new();
        for i in (0..self.pins.len()).rev() {
            let hidden = !self.pins[i].recovered && self.windows.is_hidden(&self.pins[i].saved);
            if !hidden && self.windows.matches(&self.pins[i].saved) {
                continue;
            }
            if !self.pins[i].recovered && (hidden || self.windows.still_exists(&self.pins[i].saved))
            {
                // Never drop a still-existing or hidden-to-tray window without restoring its
                // original placement and style (keeping hidden windows hidden).
                match self.restore_at(i) {
                    Ok(()) => changed = true,
                    Err(e) => errors.push(e),
                }
            } else {
                self.pins[i].close_mirror();
                self.pins.remove(i);
                changed = true;
            }
        }
        if let Err(e) = self.checkpoint(changed) {
            errors.push(e);
        }
        let refreshed = match self.refresh_mirrors() {
            Ok(v) => v,
            Err(e) => {
                errors.push(e);
                false
            }
        };
        if errors.is_empty() {
            Ok(refreshed || changed)
        } else {
            Err(errors.join("\n"))
        }
    }

    pub fn pin(&mut self, hwnd: Hwnd) -> Result<()> {
        let effect = Effect {
            opacity: self.settings.default_opacity,
            click_through: false,
        };
        self.pin_with_effect(hwnd, effect)
    }

    pub fn pin_with_effect(&mut self, hwnd: Hwnd, effect: Effect) -> Result<()> {
        self.prune()?;
        if self.pins.iter().any(|p| p.saved.hwnd == hwnd) {
            return Ok(());
        }
        let saved = self.windows.snapshot(hwnd)?;
        let effect = Effect {
            opacity: effect
                .opacity
                .clamp(self.settings.min_opacity, self.settings.max_opacity),
            click_through: effect.click_through,
        };
        self.pins.push(Pin {
            saved,
            effect,
            placement: None,
            mirror: None,
            editing: false,
            recovered: false,
        });
        if let Err(e) = self.persist() {
            self.pins.pop();
            return Err(e);
        }
        self.apply(hwnd, effect)
    }

    pub fn pin_remembered(&mut self, hwnd: Hwnd, rule: &RememberRule) -> Result<()> {
        let effect = Effect {
            opacity: rule.opacity,
            click_through: rule.click_through,
        };
        self.pin_with_effect(hwnd, effect)?;
        if rule.off_record {
            self.set_off_record(hwnd, true)?;
        }
        Ok(())
    }

    pub fn save_hotkeys(&mut self, hotkeys: Hotkeys) -> Result<()> {
        let next = Settings {
            hotkeys,
            ..self.settings.clone()
        };
        self.journal.save_settings(&next)?;
        self.settings = next;
        Ok(())
    }

    pub fn allow_live_restart(&mut self, exe: &str) -> Result<()> {
        if self.settings.allows_live_restart(exe) {
            return Ok(());
        }
        let mut next = self.settings.clone();
        next.live_apps.push(normalize_exe(exe));
        self.journal.save_settings(&next)?;
        self.settings = next;
        Ok(())
    }

    fn save_remembered(&mut self, next: Vec<RememberRule>) -> Result<()> {
        if self.settings.remembered == next {
            return Ok(());
        }
        let prev = std::mem::replace(&mut self.settings.remembered, next);
        if let Err(e) = self.journal.save_settings(&self.settings) {
            self.settings.remembered = prev;
            return Err(e);
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn set_remember(&mut self, hwnd: Hwnd, on: bool) -> Result<()> {
        self.set_remember_with_aumid(hwnd, on, None)
    }

    pub fn set_remember_with_aumid(
        &mut self,
        hwnd: Hwnd,
        on: bool,
        aumid: Option<String>,
    ) -> Result<()> {
        let i = self.find(hwnd)?;
        let exe = self.pins[i].saved.exe.clone();
        let existing_aumid = self.settings.rule_for(&exe).and_then(|r| r.aumid.clone());
        let rule = RememberRule {
            exe: exe.clone(),
            opacity: self.pins[i].effect.opacity,
            click_through: self.pins[i].effect.click_through,
            off_record: self.pins[i].off_record() || self.pins[i].editing,
            chromium: self.pins[i].is_chromium(),
            aumid: aumid.or(existing_aumid),
        };
        let mut next = self.settings.clone();
        if on {
            next.upsert_rule(rule);
        } else {
            next.remove_rule(&exe);
        }
        self.save_remembered(next.remembered)
    }

    pub fn forget_app(&mut self, exe: &str) -> Result<()> {
        let mut next = self.settings.clone();
        if !next.remove_rule(exe) {
            return Ok(());
        }
        self.save_remembered(next.remembered)
    }

    pub(crate) fn sync_remembered(&mut self, hwnd: Hwnd) -> Result<()> {
        let Ok(i) = self.find(hwnd) else {
            return Ok(());
        };
        let exe = self.pins[i].saved.exe.clone();
        let Some(existing) = self.settings.rule_for(&exe) else {
            return Ok(());
        };
        let rule = RememberRule {
            exe,
            opacity: self.pins[i].effect.opacity,
            click_through: self.pins[i].effect.click_through,
            off_record: self.pins[i].off_record() || self.pins[i].editing,
            chromium: self.pins[i].is_chromium(),
            aumid: existing.aumid.clone(),
        };
        let mut next = self.settings.clone();
        if next.upsert_rule(rule) {
            self.save_remembered(next.remembered)?;
        }
        Ok(())
    }

    fn find(&self, hwnd: Hwnd) -> Result<usize> {
        self.pins
            .iter()
            .position(|p| p.saved.hwnd == hwnd)
            .ok_or_else(|| "Window is no longer pinned.".into())
    }

    fn apply(&mut self, hwnd: Hwnd, effect: Effect) -> Result<()> {
        let i = self.find(hwnd)?;
        let saved = &self.pins[i].saved;
        if !self.windows.matches(saved) || self.windows.is_hidden(saved) {
            return match self.prune() {
                Ok(_) => Err("Window closed.".into()),
                Err(repair) => Err(format!("Window closed. Restore failed: {repair}")),
            };
        }
        // Touch temporarily makes the real source editable. An opacity hotkey
        // must not re-enable click-through before the mirror resumes.
        // Peek temporarily overrides both opacity and click-through without
        // mutating the pin's real effect or recovery journal.
        let source_effect = self.source_effect(effect, self.pins[i].editing);
        let mirror_effect = self.mirror_effect(effect);
        if let Some(host) = &self.pins[i].mirror {
            // A failed slider change must never bring a parked source back into a share.
            host.update(mirror_effect)?;
        } else if self.pins[i].placement.is_some() {
            return Err("Restore this window before changing its pin.".into());
        } else if let Err(e) = self.windows.apply(saved, source_effect) {
            // Win32 can fail after just one of the style changes. Roll back the whole pin.
            return match self.unpin(hwnd) {
                Ok(()) => Err(e),
                Err(repair) => Err(format!("{e} Restore failed: {repair}")),
            };
        }
        self.pins[i].effect = effect;
        Ok(())
    }

    fn apply_all_visual(&self) -> Result<()> {
        let mut errors = Vec::new();
        for pin in &self.pins {
            if !self.windows.matches(&pin.saved) || self.windows.is_hidden(&pin.saved) {
                continue;
            }
            let result = if let Some(host) = &pin.mirror {
                host.update(self.mirror_effect(pin.effect))
            } else if pin.placement.is_some() {
                continue;
            } else {
                let effect = self.source_effect(pin.effect, pin.editing);
                self.windows.apply(&pin.saved, effect)
            };
            if let Err(e) = result {
                errors.push(e);
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("\n"))
        }
    }

    pub fn start_peek(&mut self) -> Result<bool> {
        if self.peeking {
            return Ok(false);
        }
        self.peeking = true;
        self.apply_all_visual().map(|()| true)
    }

    pub fn end_peek(&mut self) -> Result<bool> {
        if !self.peeking {
            return Ok(false);
        }
        self.peeking = false;
        self.apply_all_visual().map(|()| true)
    }

    pub fn opacity(&mut self, hwnd: Hwnd, value: u8) -> Result<()> {
        let mut effect = self.pins[self.find(hwnd)?].effect;
        effect.opacity = value.clamp(self.settings.min_opacity, self.settings.max_opacity);
        self.apply(hwnd, effect)?;
        self.sync_remembered(hwnd)
    }

    pub fn step(&mut self, hwnd: Hwnd, up: bool) -> Result<()> {
        let opacity = self.pins[self.find(hwnd)?].effect.opacity;
        let step = self.settings.step;
        self.opacity(
            hwnd,
            if up {
                opacity.saturating_add(step)
            } else {
                opacity.saturating_sub(step)
            },
        )
    }

    pub fn toggle(&mut self, hwnd: Hwnd) -> Result<()> {
        let mut effect = self.pins[self.find(hwnd)?].effect;
        effect.click_through = !effect.click_through;
        self.apply(hwnd, effect)?;
        self.sync_remembered(hwnd)
    }

    fn restore_at(&mut self, i: usize) -> Result<()> {
        let pin = &mut self.pins[i];
        pin.close_mirror();
        let saved = &pin.saved;
        if self.windows.matches(saved) || (!pin.recovered && self.windows.still_exists(saved)) {
            // Even a rejected restore can bring the source back on screen.
            // Stop claiming exclusion and keep the placement for a retry.
            pin.editing = false;
            let geometry = pin
                .placement
                .as_ref()
                .map_or(Ok(()), |p| self.windows.restore_placement(saved, p));
            if geometry.is_ok() {
                pin.placement = None;
            }
            // Always attempt style repair even if the app rejected its saved size.
            let restored = geometry.and(self.windows.restore(saved));
            // Tray-dismissed apps may reject placement or style changes. Finish the
            // best-effort repair and release their pin; retrying cannot fix their
            // hidden lifecycle. Check again after repair to cover destruction races.
            // Visible, still-existing windows retain errors and their recovery entry.
            if !self.windows.is_hidden(saved)
                && (self.windows.matches(saved) || self.windows.still_exists(saved))
            {
                restored?;
            }
        }
        self.pins.remove(i);
        Ok(())
    }

    pub fn unpin(&mut self, hwnd: Hwnd) -> Result<()> {
        let i = self.find(hwnd)?;
        // A failed restore can still have retired a moving host. Keep its
        // final position available for retry after a restart.
        self.restore_at(i).and(self.persist())
    }

    pub fn unpin_all(&mut self) -> Result<()> {
        self.peeking = false;
        if self.pins.is_empty() {
            return Ok(());
        }
        let mut errors = Vec::new();
        // Never let one inaccessible window or a disk error strand the others.
        for i in (0..self.pins.len()).rev() {
            if let Err(e) = self.restore_at(i) {
                errors.push(e)
            }
        }
        if let Err(e) = self.persist() {
            errors.push(e)
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("\n"))
        }
    }
}
