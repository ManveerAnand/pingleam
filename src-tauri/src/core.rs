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
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub default_opacity: u8,
    pub min_opacity: u8,
    pub max_opacity: u8,
    pub step: u8,
    pub hotkeys: Hotkeys,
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
        }
    }
}

impl Settings {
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
}

pub struct Pin {
    pub saved: Original,
    pub effect: Effect,
    pub placement: Option<Placement>,
    mirror: Option<Mirror>,
    editing: bool,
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
        let before = self.pins.len();
        self.pins.retain(|p| self.windows.matches(&p.saved));
        let changed = self.pins.len() != before;
        let saved = self.checkpoint(changed);
        let refreshed = self.refresh_mirrors()?;
        saved.map(|()| refreshed || changed)
    }

    pub fn pin(&mut self, hwnd: Hwnd) -> Result<()> {
        self.prune()?;
        if self.pins.iter().any(|p| p.saved.hwnd == hwnd) {
            return Ok(());
        }
        let saved = self.windows.snapshot(hwnd)?;
        let effect = Effect {
            opacity: self.settings.default_opacity,
            click_through: false,
        };
        self.pins.push(Pin {
            saved,
            effect,
            placement: None,
            mirror: None,
            editing: false,
        });
        if let Err(e) = self.persist() {
            self.pins.pop();
            return Err(e);
        }
        self.apply(hwnd, effect)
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
        if !self.windows.matches(saved) {
            self.prune()?;
            return Err("Window closed.".into());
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
            if !self.windows.matches(&pin.saved) {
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
        self.apply(hwnd, effect)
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
        self.apply(hwnd, effect)
    }

    fn restore_at(&mut self, i: usize) -> Result<()> {
        let pin = &mut self.pins[i];
        pin.close_mirror();
        let saved = &pin.saved;
        if self.windows.matches(saved) {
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
            geometry.and(self.windows.restore(saved))?;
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
