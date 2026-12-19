"""Stage disposable apps, drive a release build and record the physical display."""
import argparse
import ctypes as c
from contextlib import contextmanager, ExitStack
import json
import os
from pathlib import Path
import shutil
import subprocess as sp
import tempfile
from time import monotonic, sleep, time
import winreg
import shots

from encode import FFMPEG, HERE, TAKE, encode
from windows import (acrylic, alpha, click, client, cursor, excluded, find, hotkey, move,
                     place, rect, through, title, top, type_line, u, wait, wheel, windows)

SCENE = HERE / 'scene'
APP = Path('D:/cargo-target/pingleam-demo/release/pingleam.exe')
CONFIG = Path(os.environ['APPDATA']) / 'dev.windowtools.pingleam'
EDGE = Path(os.environ['ProgramFiles(x86)']) / 'Microsoft/Edge/Application/msedge.exe'
CHROME = Path(os.environ['ProgramFiles']) / 'Google/Chrome/Application/chrome.exe'
BOARD = (696, 154)
NOTES = (185, 306, 479, 241)
DECK = (24, 34, 650, 535)


def preflight():
    processes = sp.check_output(['tasklist', '/fi', 'imagename eq pingleam.exe', '/fo', 'csv'])
    if b'"pingleam.exe"' in processes.lower():
        raise RuntimeError('An existing PinGleam instance must be closed by its owner first')
    for folder in [CONFIG, CONFIG.with_name('dev.windowtools.pinning')]:
        journal = folder / 'restore.json'
        if journal.exists() and app_json(journal) != []:
            raise RuntimeError('Existing PinGleam recovery pending')
    settings = CONFIG / 'settings.json'
    if settings.exists():
        cfg = app_json(settings)
        if (cfg['defaultOpacity'] != 80 or cfg['hotkeys'].get('picker', 'Ctrl+Alt+Shift+W') !=
                'Ctrl+Alt+Shift+W' or cfg['hotkeys']['pin'] != 'Ctrl+Alt+Shift+P'):
            raise RuntimeError('Needs default picker, pin shortcut and 80% initial opacity')
    if any(u.GetAsyncKeyState(k) & 0x8000 for k in (1, 2, 16, 17, 18, 91, 92)):
        raise RuntimeError('A mouse button or modifier is held')
    if u.GetSystemMetrics(80) != 1:
        raise RuntimeError('The meeting receiver requires a single display')


def end_process(process):
    if process.poll() is None:
        process.terminate()
        process.wait(5)


def end_browser(process):
    if process.poll() is None:
        for h in windows(process):
            if u.IsWindowVisible(h):
                u.PostMessageW(h, 0x10, 0, 0)  # WM_CLOSE, our temporary profile only
        try:
            process.wait(2)
        except sp.TimeoutExpired:
            end_process(process)


def drag_path(stage, host):
    # Same pointer positions, waits and slide changes on both takes.
    x, y, _, _ = NOTES
    grip, end = stage.point(x + 190, y + 19), stage.point(x + 64, y - 26)
    move(stage.point(97, 215), .62)
    click(stage.slides)
    wait('second slide', lambda: 'The corona' in title(stage.slides))
    sleep(.42)
    before = rect(host)
    move(grip, .72)
    click(host, end, 1.09)
    wait('caption drag', lambda: rect(host)[0] < before[0] - stage.px(90))
    sleep(.35)
    move(stage.point(520, 206), .65)
    click(stage.slides)
    wait('third slide', lambda: 'First light' in title(stage.slides))
    sleep(.42)
    move(end, .68)
    click(host, grip, 1.03)
    wait('return drag', lambda: abs(rect(host)[0] - before[0]) <= 6)
    move(stage.point(106, 411), .49)
    sleep(.5)


class Stage:
    def __init__(self, trailer=False):
        self.scale = u.GetDpiForSystem() / 96
        w, h = u.GetSystemMetrics(0), u.GetSystemMetrics(1)
        self.w, self.h = self.px(1104), self.px(608)
        self.x, self.y = (w - self.w) // 2, (h - self.h) // 2
        if self.x < 8 or self.y < self.px(54 if trailer else 58):
            raise RuntimeError('Needs at least 1120 by 724 logical pixels')
        self.meta = dict(display=(w, h), region=(self.x, self.y, self.px(688), self.h),
                         width=self.w, clips={}, stills={}, receivers=[])

    def px(self, n):
        return round(n * self.scale)

    def point(self, x, y):
        return self.x + self.px(x), self.y + self.px(y)

    def box(self, x, y, w, h):
        return *self.point(x, y), self.px(w), self.px(h)

    def control(self, x, y):
        left, top_y, _, _ = client(self.board)
        return left + self.px(x), top_y + self.px(y)

    def panel(self, window, x, y, w, h):
        frame, inner = rect(window), client(window)
        a, b, width, height = self.box(x, y, w, h)
        place(window, (a - inner[0] + frame[0], b - inner[1] + frame[1],
                       width + frame[2] - inner[2], height + frame[3] - inner[3]))

    def open_notes(self, stack, exe, script, box):
        self.notepad = sp.Popen([exe, script])
        stack.callback(end_process, self.notepad)
        self.notes = wait('private Notepad', lambda: find(self.notepad, 'talk-notes'), 8)
        place(self.notes, self.box(*box))

    def launch(self, stack, tmp, *, trailer=False, app=APP, deck=DECK, notes=NOTES):
        def browser(exe, page, caption, box):
            p = sp.Popen([exe, f'--user-data-dir={tmp / page}', '--no-first-run',
                          '--no-default-browser-check', '--disable-background-mode',
                          '--disable-sync', '--disable-extensions', '--disable-session-crashed-bubble',
                          '--app=' + (SCENE / (page + '.html')).as_uri()])
            stack.callback(end_browser, p)
            h = wait(caption, lambda: find(p, caption), 16)
            place(h, box)
            return h

        w, h = self.meta['display']
        if not trailer:
            self.wall = browser(EDGE, 'backdrop', 'Orchid dusk', (-30, -120, w + 60, h + 160))
        self.slides = browser(CHROME, 'slides', 'Totality', self.box(*deck))

        # Run the classic Windows binary from a disposable directory so a
        # packaged Notepad session cannot absorb the notes into an existing tab.
        system = Path(os.environ['SystemRoot']) / 'System32'
        exe = tmp / 'Presenter.exe'
        shutil.copy2(system / 'notepad.exe', exe)
        for mui in system.glob('*/notepad.exe.mui'):
            lang = tmp / mui.parent.name
            lang.mkdir(exist_ok=True)
            shutil.copy2(mui, lang / (exe.name + '.mui'))
        self.script = tmp / 'talk-notes.txt'
        shutil.copyfile(SCENE / self.script.name, self.script)
        self.open_notes(stack, exe, self.script, notes)
        env = dict(os.environ, WEBVIEW2_USER_DATA_FOLDER=str(tmp / 'webview'))
        self.app = sp.Popen([app], env=env)
        stack.callback(self.quit)
        wait('both panels', lambda: len(self.panels()) == 2, 12)
        self.board, self.flyout = sorted(self.panels(), key=lambda h: -rect(h)[2])
        self.panel(self.board, *BOARD, 380, 300)
        wait('board WebView', lambda: top(self.control(118, 24)) == self.board)
        if trailer:
            return
        move(self.control(118, 24), .3)
        click(self.board)
        sleep(.55)
        if client(self.board)[3] > self.px(200):
            move(self.control(340, 26), .25)
            click(self.board)  # Skip the first-run tour in this temporary WebView2 profile
        self.height(140)
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER,
                            r'Software\Microsoft\Windows\CurrentVersion\Themes\Personalize') as k:
            if winreg.QueryValueEx(k, 'AppsUseLightTheme')[0]:
                self.theme()
        wait('acrylic', lambda: acrylic(self.board))
        self.check_scene()
        print('Scene ready', self.meta['display'], self.scale,
              [rect(h) for h in (self.slides, self.notes, self.board)])

    def panels(self):
        return [h for h in windows(self.app) if title(h) == 'PinGleam' and rect(h)[2] >= self.px(310)]

    def check_scene(self):
        for x, y, h in [(10, 15, self.wall), (1093, 595, self.wall), (120, 214, self.slides),
                        (783, 188, self.board)]:
            if top(self.point(x, y)) != h:
                raise RuntimeError(f'Scene obstructed at {x}, {y}')

    def height(self, logical):
        wait(f'board height {logical}', lambda: abs(client(self.board)[3] - self.px(logical)) <= 3)

    def quit(self):
        # The release app hides on WM_CLOSE. Unpin via its own button first.
        try:
            if self.app.poll() is None and hasattr(self, 'board'):
                if u.IsWindowVisible(self.flyout):
                    u.ShowWindow(self.flyout, 0)
                u.ShowWindow(self.board, 5)
                if alpha(self.notes) and u.IsWindowVisible(self.board):
                    point = self.control(190, client(self.board)[3] / self.scale - 25)
                    if top(point) == self.board:
                        move(point, .2)
                        click(self.board)
                        self.height(140)
        finally:
            end_process(self.app)

    def theme(self):
        move(self.control(319, 26), .23)
        click(self.board)
        move(self.point(680, 122), .23)
        sleep(.42)

    def still(self, name, window):
        x, y, w, h = rect(window)
        margin = self.px(19)
        wait('active acrylic panel', lambda: u.GetForegroundWindow() == window and acrylic(window))
        sleep(.38)
        self.grab(name, (x - margin, y - margin, w + 2 * margin, h + 2 * margin))
        self.meta['stills'][name] = [name + '.png', w + 2 * margin, None, 0]

    def grab(self, name, box):
        sp.run([FFMPEG, '-v', 'error', '-y', *self.source(box, 0),
                '-frames:v', '1', '-update', '1', TAKE / (name + '.png')], check=True)

    def source(self, box, mouse, fps=30):
        x, y, w, h = box
        return ['-f', 'gdigrab', '-framerate', str(fps), '-draw_mouse', str(mouse),
                '-offset_x', str(x), '-offset_y', str(y), '-video_size', f'{w}x{h}',
                '-probesize', '32', '-i', 'desktop']

    @contextmanager
    def rolling(self, name, *, raw=None):
        self.check_scene()
        box = self.x, self.y, self.w, self.h
        args = ['-y', *self.source(box, 1), '-t', '24', '-fps_mode', 'cfr', '-c:v', 'libx264rgb',
                '-preset', 'ultrafast', '-tune', 'zerolatency', '-crf', '0', TAKE / (name + '.mkv')]
        if raw:
            args = ['-n', *self.source((0, 0, *self.meta['display']), 1, 60), '-t', '60',
                    '-fps_mode', 'cfr', '-c:v', 'libx264', '-preset', 'ultrafast',
                    '-tune', 'zerolatency', '-crf', '18', '-pix_fmt', 'yuv420p', raw]
        print('Recording', name)
        # The first progress packet timestamps the start. Keep subsequent
        # packets well below the Windows pipe buffer throughout a 24s take.
        with sp.Popen([FFMPEG, '-v', 'error', '-progress', 'pipe:1', '-stats_period', '3', *args],
                      stdin=sp.PIPE, stdout=sp.PIPE, text=True) as p:
            try:
                for line in p.stdout:
                    if line.startswith('out_time_us=') and line.strip().split('=')[1].isdigit():
                        origin = monotonic() - int(line.split('=')[1]) / 1e6
                        break
                else:
                    raise RuntimeError('ffmpeg did not start')
                sleep(.32)
                yield lambda: round(monotonic() - origin, 3)
                sleep(.25)
            finally:
                p.communicate('q\n', timeout=10)
                if p.returncode:
                    raise RuntimeError(f'ffmpeg error {p.returncode}')

    def off_record(self, enabled):
        move(self.control(344, 183), .54)
        sleep(.35)
        click(self.board)
        self.mirror = wait('Off-record host', lambda: find(self.app, 'PinGleam Off-record')) if enabled else None
        if enabled:
            wait('Windows capture exclusion', lambda: excluded(self.mirror))
        else:
            wait('source restoration', lambda: not find(self.app, 'PinGleam Off-record'))
        move(self.point(674, 284), .38)

    def hero(self):
        move(self.control(132, 72))
        with self.rolling('hero') as clock:
            start = clock()
            sleep(.64)
            hotkey('W', [self.board])
            picker = wait('picker', lambda: find(self.app, 'Pick a window'))
            move(self.point(375, 401), .93)
            sleep(.57)
            self.meta['stills']['picker'] = ['hero.mkv', self.px(688),
                                             f'{self.px(688)}:{self.h}:0:0', clock()]
            sleep(.58)
            click(picker)
            self.height(260)
            wait('pinned notes', lambda: alpha(self.notes) == 204)
            opacity = clock()
            sleep(.76)
            move(self.control(241, 152), .74)
            click(self.board, self.control(99, 152), 1.34)
            wait('notes faded', lambda: (alpha(self.notes) or 255) < 115)
            sleep(.46)
            click(self.board, self.control(190, 152), .75)
            wait('opacity raised', lambda: 150 < (alpha(self.notes) or 0) < 185)
            ghost = clock()
            move(self.control(320, 123), .58)
            sleep(.47)
            click(self.board)
            wait('click-through', lambda: through(self.notes))
            move(self.point(453, 431), .84)
            click(self.slides)
            wait('slide advanced through notes', lambda: 'The corona' in title(self.slides))
            sleep(.77)
            move(self.point(368, 413), .35)
            click(self.slides)
            wait('third slide', lambda: 'First light' in title(self.slides))
            sleep(.51)
            move(self.control(320, 123), .65)
            click(self.board)
            wait('interactive notes', lambda: not through(self.notes))
            self.off_record(True)
            sleep(.92)
            end = clock()
        self.meta['clips'].update({
            'hero': ['hero.mkv', start, end - start],
            'pick': ['hero.mkv', start, max(4.3, opacity + 1.25 - start)],
            'opacity': ['hero.mkv', opacity + .55, ghost - .02 - opacity],
            'click-through': ['hero.mkv', ghost - .2, end - ghost - 2.8],
        })
        self.off_record(False)

    def stills(self):
        self.still('app-dark', self.board)
        self.theme()
        self.still('app-light', self.board)
        self.theme()
        # Both WebViews already exist. Present the actual compact panel in
        # the scene without opening the owner's system tray or overflow menu.
        u.ShowWindow(self.board, 0)
        try:
            self.panel(self.flyout, 726, 178, 320, 210)
            self.still('flyout', self.flyout)
        finally:
            u.ShowWindow(self.flyout, 0)
            u.ShowWindow(self.board, 5)

    def reset_slides(self):
        move(self.point(97, 215), .4)
        click(self.slides)
        wait('deck reset', lambda: 'Totality' in title(self.slides))
        move(self.point(106, 411), .46)
        sleep(.27)

    def compare(self):
        self.reset_slides()
        with self.rolling('local') as clock:
            self.meta['local'] = clock()
            drag_path(self, self.notes)
            self.meta['duration'] = round(clock() - self.meta['local'], 3)
        self.off_record(True)
        self.reset_slides()
        with sp.Popen(['node', HERE / 'meeting/run.mjs', '12'], stdout=sp.PIPE, text=True) as meeting:
            for line in meeting.stdout:
                print(line.strip())
                if line.startswith('RECORDING '):
                    epoch = json.loads(line.split(' ', 1)[1])['startedAt'] / 1000
                    break
            else:
                raise RuntimeError('Meeting receiver did not start')
            with self.rolling('recording') as clock:
                share = round(time() - epoch, 3)
                recording = clock()
                drag_path(self, self.mirror)
                wait('mirror still excluded', lambda: excluded(self.mirror))
            output, _ = meeting.communicate(timeout=20)
            if meeting.returncode or 'SAVED' not in output:
                raise RuntimeError('Meeting receiver failed')
            print(output)
        self.meta['receivers'] = [['Screen recording', 'recording.mkv', recording],
                                  ['What the meeting receives', '../meeting/out/meeting.webm', share]]
        self.off_record(False)

    def unpin(self):
        self.reset_slides()
        hotkey('P', [self.slides])
        self.height(372)
        wait('slides pinned', lambda: alpha(self.slides) == 204)
        move(self.point(558, 227))
        with self.rolling('unpin-all') as clock:
            start = clock()
            sleep(.88)
            move(self.control(190, 347), 1.04)
            sleep(.67)
            click(self.board)
            self.height(140)
            wait('both sources restored', lambda: alpha(self.notes) is None and alpha(self.slides) is None)
            move(self.point(663, 286), .62)
            sleep(1.24)
            self.meta['clips']['unpin-all'] = ['unpin-all.mkv', start, clock() - start]


def capture():
    if not u.SetProcessDpiAwarenessContext(c.c_void_p(-4)):
        raise c.WinError()
    preflight()
    TAKE.mkdir(exist_ok=True)
    scene = Stage()
    with ExitStack() as stack:
        focus = u.GetForegroundWindow()
        stack.callback(u.SetForegroundWindow, focus)
        stack.callback(u.SetCursorPos, *cursor())
        tmp = stack.enter_context(tempfile.TemporaryDirectory(prefix='PinGleam-', ignore_cleanup_errors=True))
        scene.launch(stack, Path(tmp))
        scene.hero()
        scene.stills()
        scene.compare()
        scene.unpin()
        (TAKE / 'timeline.json').write_text(json.dumps(scene.meta, indent=2))
    print('Desktop released')


SETTINGS = CONFIG / 'settings.json'


def app_json(path):
    # The app atomically replaces both files. Windows may briefly deny opens
    # while Rust is renaming the new version over the old one.
    for attempt in range(6):
        try:
            return json.loads(path.read_bytes())
        except PermissionError:
            if attempt == 5:
                raise
            sleep(.035)


def settings():
    return app_json(SETTINGS)


def check_defaults():
    preflight()
    if SETTINGS.exists():
        cfg = settings()
        keys = dict(pin='P', unpin='U', increase='ArrowUp', decrease='ArrowDown',
                    toggle='T', unpinAll='Backspace', picker='W', peek='Space')
        if (cfg.get('remembered') or cfg['step'] != 5 or any(
                cfg['hotkeys'].get(k, 'Ctrl+Alt+Shift+' + v) != 'Ctrl+Alt+Shift+' + v
                for k, v in keys.items())):
            raise RuntimeError('Trailer needs default shortcuts, step and no Remember rules')


def tray_point():
    data = sp.check_output(['powershell.exe', '-NoProfile', '-ExecutionPolicy', 'Bypass',
                            '-File', HERE / 'tray.ps1'], creationflags=sp.CREATE_NO_WINDOW, timeout=10)
    x, y = map(int, data.split())
    return x, y


class Trailer(Stage):
    def __init__(self, take, app):
        super().__init__(trailer=True)
        self.take = take
        self.release = app
        self.receiver = None
        self.original = SETTINGS.read_bytes() if SETTINGS.exists() else None

    def quit(self):
        # Only ever terminate our Popen handle. Even a failed take must leave
        # D1/D2 settings and the recovery journal in a usable state.
        try:
            if self.app.poll() is None and hasattr(self, 'board'):
                if any(alpha(h) is not None for h in (self.notes, self.slides)):
                    hotkey('Backspace', [self.board, self.notes, self.slides, self.flyout,
                                        find(self.app, 'PinGleam Off-record')])
                    wait('empty journal', self.restored)
        finally:
            end_process(self.app)
            if self.take.shot in ('D1', 'D2') and self.original and SETTINGS.exists():
                self.restore_settings()

    def restore_settings(self):
        if SETTINGS.read_bytes() == self.original:
            return
        # Only undo this shoot's temporary changes and serde's default fields.
        cfg, before = settings(), json.loads(self.original)
        before.setdefault('remembered', [])
        before['hotkeys'].setdefault('peek', 'Ctrl+Alt+Shift+Space')
        before['hotkeys'].setdefault('picker', 'Ctrl+Alt+Shift+W')
        if self.take.shot == 'D1' and all(
                Path(r['exe']) == self.tmp / 'Presenter.exe' for r in cfg.get('remembered', [])):
            cfg['remembered'] = []
        if self.take.shot == 'D2' and cfg['hotkeys']['picker'] == 'Ctrl+Alt+Shift+K':
            cfg['hotkeys']['picker'] = before['hotkeys']['picker']
        if cfg != before:
            raise RuntimeError('Unexpected settings change, inspect settings.json')
        with tempfile.NamedTemporaryFile(dir=CONFIG, delete=False) as replacement:
            replacement.write(self.original)
        os.replace(replacement.name, SETTINGS)

    def restored(self):
        journal = CONFIG / 'restore.json'
        return (not journal.exists() or app_json(journal) == []) and all(
            alpha(h) is None and not through(h) for h in (self.notes, self.slides))

    def check_scene(self):
        if top(self.point(132, 210)) != self.slides:
            raise RuntimeError('Slides obstructed')
        if self.take.shot not in ('A1', *shots.TRAY) and top(self.control(120, 24)) != self.board:
            raise RuntimeError('Board obstructed')
        if self.take.shot not in ('B2', 'E2') and not find(self.app, 'PinGleam Off-record'):
            if top(self.point(400, 406)) != self.notes:
                raise RuntimeError('Notes obstructed')

    def verify(self, name, expected):
        if name == 'picker':
            self.picker = wait('picker', lambda: find(self.app, 'Pick a window'))
            return
        if name == 'Off-record':
            def correct():
                host = find(self.app, 'PinGleam Off-record')
                if expected:
                    return host and excluded(host) and top(self.point(400, 406)) == host
                return not host and not excluded(self.notes) and top(self.point(400, 406)) == self.notes
            wait('Off-record ' + str(expected), correct)
            return
        checks = {
            'opacity': lambda: abs((alpha(self.notes) or 0) - expected * 2.55) < 3.5,
            'through': lambda: through(self.notes) == expected,
            'covered': lambda: top(self.point(360, 400)) == (self.slides if expected else self.notes),
            'slide': lambda: expected in title(self.slides),
            'board': lambda: bool(u.IsWindowVisible(self.board)) == expected,
            'flyout': lambda: u.IsWindowVisible(self.flyout) and u.GetForegroundWindow() == self.flyout,
            'two pins': lambda: alpha(self.slides) == 204 and through(self.notes),
            'restored': self.restored,
            'remembered': lambda: bool(settings().get('remembered')) == expected,
            'shortcuts': lambda: u.IsWindowVisible(self.board) and client(self.board)[3] > self.px(350),
            'picker key': lambda: settings()['hotkeys']['picker'] == 'Ctrl+Alt+Shift+' + expected,
        }
        wait(f'{name} {expected}', checks[name])

    def receiver_done(self):
        if self.receiver is not None:
            output, _ = self.receiver.communicate(timeout=38)
            self.receiver = None
            if 'SAVED' not in output:
                raise RuntimeError('Meeting receiver did not finish')
            print(output, flush=True)

    def run(self):
        with ExitStack() as stack:
            tmp = stack.enter_context(tempfile.TemporaryDirectory(prefix='PinGleam-', ignore_cleanup_errors=True))
            self.tmp = Path(tmp)
            for step in self.take.steps:
                op, args, seconds = step.action, step.args, step.seconds
                print(op, *args, flush=True)
                if op == 'stage':
                    self.launch(stack, self.tmp, trailer=True, app=self.release, deck=self.take.deck)
                    stack.callback(self.receiver_done)
                elif op == 'onboarding':
                    sleep(.7)
                    if client(self.board)[3] > self.px(200):
                        move(self.control(*args[1]))
                        click(self.board)
                    self.height(140)
                elif op == 'theme':
                    with winreg.OpenKey(winreg.HKEY_CURRENT_USER,
                                        r'Software\Microsoft\Windows\CurrentVersion\Themes\Personalize') as k:
                        light = bool(winreg.QueryValueEx(k, 'AppsUseLightTheme')[0])
                    if light != (args[0] == 'light'):
                        self.theme()
                    wait('acrylic', lambda: acrylic(self.board))
                elif op == 'minimise board':
                    u.ShowWindow(self.board, 0)
                elif op == 'reveal':
                    w, h = self.meta['display']
                    move((round(w * .85), h - 1), .75)
                    sleep(.45)
                elif op == 'locate':
                    self.tray_xy = tray_point()
                    self.tray = u.FindWindowW('Shell_TrayWnd', None)
                    if top(self.tray_xy) != self.tray:
                        raise RuntimeError('Tray icon obstructed')
                elif op == 'receiver':
                    self.receiver = sp.Popen(['node', HERE / 'meeting/run.mjs', str(args[1]), args[0]],
                                             stdout=sp.PIPE, text=True)
                    for line in self.receiver.stdout:
                        print(line.strip())
                        if line.startswith('RECORDING '):
                            break
                    else:
                        raise RuntimeError('Receiver failed to start')
                elif op == 'record':
                    self.film = ExitStack()
                    stack.callback(self.film.close)
                    self.film.enter_context(self.rolling(args[0].stem, raw=args[0]))
                elif op == 'stop':
                    self.film.close()
                    self.receiver_done()
                elif op == 'move':
                    area, x, y = args
                    if area == 'scene':
                        point = self.point(x, y)
                    elif area == 'PinGleam tray centre':
                        point = self.tray_xy[0] + self.px(x), self.tray_xy[1] + self.px(y)
                    else:
                        left, upper, _, _ = client(getattr(self, area))
                        point = left + self.px(x), upper + self.px(y)
                    move(point, seconds)
                elif op == 'still':
                    sleep(seconds)
                elif op == 'click':
                    target, drag = args
                    click(getattr(self, target), self.control(*drag) if drag else None, seconds)
                elif op == 'hotkey':
                    key, target = args
                    expected = [self.board, self.notes, self.slides] if target == 'scene' else [getattr(self, target)]
                    hotkey(key.split('+')[-1], expected, hold=seconds,
                           during=lambda: self.verify('opacity', 10))
                elif op == 'check':
                    self.verify(*args)
                elif op == 'reopen':
                    self.notepad.wait(timeout=4)
                    sleep(.6)
                    self.open_notes(stack, self.tmp / 'Presenter.exe', self.script, args[0])
                elif op == 'wheel':
                    wheel(self.slides)
                elif op == 'type':
                    type_line(self.notes, args[1], seconds / len(args[1]))
                elif op != 'cleanup':
                    raise ValueError(op)
        if not self.restored():
            raise RuntimeError('Inspect recovery journal before continuing')


def trailer(args):
    ids = shots.IDS if args.shot == 'all' else [args.shot]
    takes = [shots.Take(s, n, args.out) for s in ids for n in range(args.first, args.first + args.takes)]
    if args.dry_run:
        seconds = sum(t.describe() for t in takes)
        print(f'{len(takes)} takes, {seconds:.1f}s plus launch, checks, encoding and cleanup')
        return
    if not args.app.is_file():
        raise FileNotFoundError(args.app)
    if 'C2' in ids and not (HERE / 'meeting/node_modules/playwright-core').is_dir():
        raise RuntimeError('Install the receiver first: npm ci --prefix demo/meeting --ignore-scripts')
    if not u.SetProcessDpiAwarenessContext(c.c_void_p(-4)):
        raise c.WinError()
    check_defaults()
    args.out.mkdir(parents=True, exist_ok=True)
    for take in takes:
        for file in take.files:
            if file.exists():
                raise FileExistsError(file)
    with ExitStack() as stack:
        stack.callback(u.SetForegroundWindow, u.GetForegroundWindow())
        stack.callback(u.SetCursorPos, *cursor())
        for take in takes:
            check_defaults()
            Trailer(take, args.app).run()
    print('Desktop released')


def main():
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--capture', action='store_true', help='legacy cropped demo and encodes')
    mode.add_argument('--shot', choices=shots.IDS + ['E1-tray', 'all'])
    parser.add_argument('--dry-run', action='store_true')
    parser.add_argument('--takes', type=int, default=1)
    parser.add_argument('--first', type=int, default=1)
    parser.add_argument('--out', type=Path, default=Path('D:/PinGleamFootage'))
    parser.add_argument('--app', type=Path, default=APP)
    args = parser.parse_args()
    if args.capture:
        if args.dry_run:
            parser.error('--dry-run requires --shot')
        capture()
        encode()
    elif min(args.first, args.takes) < 1:
        parser.error('--first and --takes must be positive')
    else:
        trailer(args)


if __name__ == '__main__':
    main()
