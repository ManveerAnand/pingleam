/* ==========================================================================
   PinGleam UI Dev Mock (NEVER loaded by ui/index.html)
   Inject this file before ui/app.js in headless Edge or a local dev harness
   to exercise the UI without the Rust/Tauri backend.
   ========================================================================== */
(() => {
  'use strict';

  if (window.__TAURI__) return;

  function makeSvgDataUrl(bgA, bgB, glyphPath) {
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">` +
      `<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">` +
      `<stop offset="0%" stop-color="${bgA}"/><stop offset="100%" stop-color="${bgB}"/>` +
      `</linearGradient></defs>` +
      `<rect width="32" height="32" rx="9" fill="url(#g)"/>` +
      `${glyphPath}</svg>`;
    return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  }

  const ICON_OBSIDIAN = makeSvgDataUrl(
    '#D986FF', '#7C22CE',
    '<path d="M16 5.5 24 11.5l-2.6 13.8L16 26.8l-5.4-1.5L8 11.5 16 5.5Z" fill="#FAF5FF"/>'
  );
  const ICON_PDF = makeSvgDataUrl(
    '#FF758F', '#BE123C',
    '<rect x="9" y="6.5" width="14" height="19" rx="2.5" fill="#FFF1F2"/><path d="M12 14h8M12 18h6" stroke="#BE123C" stroke-width="2" stroke-linecap="round"/>'
  );
  const ICON_NOTEPAD = makeSvgDataUrl(
    '#FFBD4C', '#D95E1E',
    '<rect x="8.5" y="6.5" width="15" height="19" rx="2.5" fill="#FFF9EE"/><path d="M11.5 12.5h9M11.5 16.5h9M11.5 20.5h6" stroke="#B84414" stroke-width="2" stroke-linecap="round"/>'
  );

  const params = new URLSearchParams(window.location.search);
  const startEmpty = params.get('mock') === 'empty';

  let rows = startEmpty
    ? []
    : [
        {
          hwnd: 1001,
          title: 'Keynote Script — Obsidian',
          exe: 'Obsidian.exe',
          icon: ICON_OBSIDIAN,
          opacity: 82,
          clickThrough: false,
          offRecord: false,
          remembered: false
        },
        {
          hwnd: 1002,
          title: 'Q4 Metrics.pdf',
          exe: 'SumatraPDF.exe',
          icon: ICON_PDF,
          opacity: 64,
          clickThrough: true,
          offRecord: true,
          remembered: false
        },
        {
          hwnd: 1003,
          title: 'Call Notes — Notepad',
          exe: 'Notepad.exe',
          icon: ICON_NOTEPAD,
          opacity: 92,
          clickThrough: false,
          offRecord: false,
          remembered: false
        }
      ];

  let rememberedRules = [];
  const liveApps = new Set();

  const defaults = {
    pin: 'Ctrl+Alt+Shift+P',
    unpin: 'Ctrl+Alt+Shift+U',
    increase: 'Ctrl+Alt+Shift+ArrowUp',
    decrease: 'Ctrl+Alt+Shift+ArrowDown',
    toggle: 'Ctrl+Alt+Shift+T',
    unpinAll: 'Ctrl+Alt+Shift+Backspace',
    picker: 'Ctrl+Alt+Shift+W',
    peek: 'Ctrl+Alt+Shift+Space'
  };

  let hotkeys = { ...defaults };
  const snapshot = () => ({
    pin: hotkeys.pin, unpin: hotkeys.unpin, opacityUp: hotkeys.increase,
    opacityDown: hotkeys.decrease, clickThrough: hotkeys.toggle,
    unpinAll: hotkeys.unpinAll, picker: hotkeys.picker, peek: hotkeys.peek, defaults
  });
  const listeners = new Map();
  const callLog = [];

  function emit(name, payload) {
    const handlers = listeners.get(name);
    if (!handlers) return;
    for (const fn of handlers) {
      fn({ event: name, payload });
    }
  }

  function sameExe(a, b) {
    return String(a || '').trim().toLowerCase() === String(b || '').trim().toLowerCase();
  }

  function ruleDisplayName(exe) {
    const file = String(exe || '').trim().split(/[\\/]/).pop() || '';
    return file.replace(/\.[^.]+$/, '') || file || 'App';
  }

  function cloneRows() {
    return rows.map(r => ({
      ...r,
      remembered: rememberedRules.some(rule => sameExe(rule.exe, r.exe)) || Boolean(r.remembered)
    }));
  }

  function cloneRemembered() {
    return rememberedRules.map(r => ({ ...r }));
  }

  function syncRuleFromRow(row) {
    const existing = rememberedRules.find(rule => sameExe(rule.exe, row.exe));
    if (!existing) return;
    existing.opacity = row.opacity;
    existing.clickThrough = Boolean(row.clickThrough);
    existing.offRecord = Boolean(row.offRecord);
  }

  function emitAll() {
    emit('pins-changed', cloneRows());
    emit('remembered-changed', cloneRemembered());
  }

  window.__PINGLEAM_MOCK__ = {
    callLog,
    emit,
    setRows(next) {
      rows = Array.isArray(next) ? next.map(r => ({ ...r })) : [];
      emit('pins-changed', cloneRows());
    },
    setRemembered(next) {
      rememberedRules = Array.isArray(next) ? next.map(r => ({ ...r })) : [];
      emitAll();
    },
    triggerError(message) {
      emit('pin-error', message);
    }
  };

  window.__TAURI__ = {
    core: {
      async invoke(cmd, args) {
        callLog.push({ cmd, args: args || null });
        switch (cmd) {
          case 'set_material':
            return params.get('acrylic') === 'preview';
          case 'fit_panel':
            window.__PINGLEAM_MOCK__.height = args.content;
            return;
          case 'product_name':
            return 'PinGleam';
          case 'get_hotkeys':
            return snapshot();
          case 'pause_hotkeys':
          case 'resume_hotkeys':
            return;
          case 'set_hotkey': {
            const { action, accelerator } = args;
            if (!accelerator && action === 'unpinAll') throw Error('Unpin all needs a shortcut');
            if (accelerator && !/^(Ctrl|Alt|Win)\+/.test(accelerator)) throw Error('Add Ctrl, Alt or Win');
            if (accelerator && Object.entries(hotkeys).some(([id, key]) => id !== action && accelerator === key)) {
              throw Error('Already used by another shortcut');
            }
            hotkeys[action] = accelerator || '';
            emit('hotkeys-changed', snapshot());
            return snapshot();
          }
          case 'reset_hotkeys':
            hotkeys = { ...defaults };
            emit('hotkeys-changed', snapshot());
            return snapshot();
          case 'list_pinned':
            return cloneRows();
          case 'list_remembered':
            return cloneRemembered();
          case 'set_opacity': {
            const target = rows.find(r => r.hwnd === args.hwnd);
            if (!target) {
              emitAll();
              throw new Error('Window is no longer pinned.');
            }
            target.opacity = Math.max(15, Math.min(100, Number(args.opacity)));
            syncRuleFromRow(target);
            emitAll();
            return;
          }
          case 'toggle_click_through': {
            const target = rows.find(r => r.hwnd === args.hwnd);
            if (target) {
              target.clickThrough = !target.clickThrough;
              syncRuleFromRow(target);
              emitAll();
            }
            return;
          }
          case 'set_off_record':
          case 'touch_source': {
            const target = rows.find(r => r.hwnd === args.hwnd);
            if (!target) throw new Error('Window is no longer pinned.');
            if (cmd === 'touch_source' && !target.offRecord) throw new Error('Off-record is not active.');
            target.offRecord = cmd === 'set_off_record' && args.on;
            if (!target.offRecord) target.restartState = undefined;
            target.liveConsentRequired = false;
            if (cmd === 'set_off_record') syncRuleFromRow(target);
            if (target.offRecord && target.canRestartLive && !target.alreadyLive) {
              if (liveApps.has(target.exe.toLowerCase())) {
                target.restartState = 'closing';
                target.restarting = true;
                target.offRecord = false;
              } else target.liveConsentRequired = true;
            }
            emitAll();
            return;
          }
          case 'restart_live': {
            const target = rows.find(r => r.hwnd === args.hwnd);
            if (!target) throw new Error('Window is no longer pinned.');
            liveApps.add(target.exe.toLowerCase());
            target.liveConsentRequired = false;
            target.restartState = 'closing';
            target.restarting = true;
            target.offRecord = false;
            emitAll();
            return;
          }
          case 'decline_live_restart': {
            const target = rows.find(r => r.hwnd === args.hwnd);
            if (target) target.liveConsentRequired = false;
            emitAll();
            return;
          }
          case 'cancel_restart': {
            const target = rows.find(r => r.hwnd === args.hwnd);
            if (!target) return;
            if (target.restarting) {
              rows = rows.filter(r => r.hwnd !== args.hwnd);
            } else {
              target.restartState = undefined;
            }
            emitAll();
            return;
          }
          case 'open_remembered': {
            const rule = rememberedRules.find(r => sameExe(r.exe, args.exe));
            if (!rule) throw new Error('App is not remembered.');
            return;
          }
          case 'set_remember': {
            const target = rows.find(r => r.hwnd === args.hwnd);
            if (!target) throw new Error('Window is no longer pinned.');
            if (args.on) {
              const rule = {
                exe: target.exe,
                name: ruleDisplayName(target.exe),
                icon: target.icon || '',
                opacity: target.opacity,
                clickThrough: Boolean(target.clickThrough),
                offRecord: Boolean(target.offRecord)
              };
              const idx = rememberedRules.findIndex(r => sameExe(r.exe, target.exe));
              if (idx >= 0) rememberedRules[idx] = rule;
              else rememberedRules.push(rule);
              target.remembered = true;
            } else {
              rememberedRules = rememberedRules.filter(r => !sameExe(r.exe, target.exe));
              target.remembered = false;
            }
            emitAll();
            return;
          }
          case 'forget_app': {
            rememberedRules = rememberedRules.filter(r => !sameExe(r.exe, args.exe));
            for (const row of rows) {
              if (sameExe(row.exe, args.exe)) row.remembered = false;
            }
            emitAll();
            return;
          }
          case 'unpin': {
            const existed = rows.some(r => r.hwnd === args.hwnd);
            rows = rows.filter(r => r.hwnd !== args.hwnd);
            emitAll();
            if (!existed) throw new Error('Window is no longer pinned.');
            return;
          }
          case 'unpin_all': {
            rows = [];
            emitAll();
            return;
          }
          case 'start_picker': {
            const nextId = 2000 + callLog.length;
            rows = [
              {
                hwnd: nextId,
                title: 'Untitled — Notepad',
                exe: 'Notepad.exe',
                icon: ICON_NOTEPAD,
                opacity: 80,
                clickThrough: false,
                offRecord: false
              },
              ...rows
            ];
            emit('pins-changed', cloneRows());
            return;
          }
          case 'pin_foreground':
            return;
          case 'set_peek':
            emit('peek-changed', Boolean(args && args.on));
            return;
          case 'open_main':
            return;
          case 'hide_flyout':
          case 'open_support':
            return;
          default:
            throw new Error(`Unknown mock command: ${cmd}`);
        }
      }
    },
    event: {
      async listen(name, handler) {
        if (!listeners.has(name)) listeners.set(name, new Set());
        listeners.get(name).add(handler);
        return () => {
          const set = listeners.get(name);
          if (set) set.delete(handler);
        };
      }
    },
    window: {
      getCurrentWindow() {
        return {
          async hide() {
            callLog.push({ cmd: 'window.hide', args: null });
          }
        };
      }
    }
  };
})();
