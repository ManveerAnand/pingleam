"""Physical pixel coordinates throughout. Only the recording entry point sends input."""
import ctypes as c
from ctypes import wintypes as w
from math import sin, pi
from time import monotonic, sleep

u = c.windll.user32
dwm = c.windll.dwmapi
# A handle is pointer-sized even on a mixed-DPI desktop.
u.WindowFromPoint.argtypes = [w.POINT]
u.WindowFromPoint.restype = u.GetAncestor.restype = u.GetForegroundWindow.restype = w.HWND
u.GetAncestor.argtypes = [w.HWND, w.UINT]


def wait(message, predicate, timeout=4):
    end = monotonic() + timeout
    while monotonic() < end:
        value = predicate()
        if value:
            return value
        sleep(.025)
    raise RuntimeError('Timed out waiting for ' + message)


def pid(hwnd):
    p = w.DWORD()
    u.GetWindowThreadProcessId(hwnd, c.byref(p))
    return p.value


def title(hwnd):
    text = c.create_unicode_buffer(512)
    u.GetWindowTextW(hwnd, text, len(text))
    return text.value


def rect(hwnd):
    r = w.RECT()
    if not u.GetWindowRect(hwnd, c.byref(r)):
        raise c.WinError()
    return r.left, r.top, r.right - r.left, r.bottom - r.top


def client(hwnd):
    r, p = w.RECT(), w.POINT()
    if not u.GetClientRect(hwnd, c.byref(r)) or not u.ClientToScreen(hwnd, c.byref(p)):
        raise c.WinError()
    return p.x, p.y, r.right, r.bottom


def windows(process):
    found = []

    @c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def check(h, _):
        if pid(h) == process.pid:
            found.append(h)
        return True

    if process.poll() is not None:
        raise RuntimeError(f'{process.args[0]} exited with {process.returncode}')
    u.EnumWindows(check, 0)
    return found


def find(process, part, visible=True):
    return next((h for h in windows(process)
                 if (not visible or u.IsWindowVisible(h)) and part in title(h)), None)


def place(hwnd, box):
    if u.IsZoomed(hwnd) or u.IsIconic(hwnd):
        u.ShowWindow(hwnd, 9)
    if not u.SetWindowPos(hwnd, 0, *box, 0x0040):  # SWP_SHOWWINDOW
        raise c.WinError()
    u.SetForegroundWindow(hwnd)


def top(point):
    return u.GetAncestor(u.WindowFromPoint(w.POINT(*point)), 2)  # GA_ROOT


def alpha(hwnd):
    a = c.c_ubyte()
    if u.GetLayeredWindowAttributes(hwnd, None, c.byref(a), None):
        return a.value
    return None


def through(hwnd):
    return bool(u.GetWindowLongW(hwnd, -20) & 0x20)


def acrylic(hwnd):
    kind = w.DWORD()
    return dwm.DwmGetWindowAttribute(hwnd, 38, c.byref(kind), 4) == 0 and kind.value == 3


def excluded(hwnd):
    value = w.DWORD()
    return u.GetWindowDisplayAffinity(hwnd, c.byref(value)) and value.value == 0x11


class Mouse(c.Structure):
    _fields_ = [('x', w.LONG), ('y', w.LONG), ('data', w.DWORD),
                ('flags', w.DWORD), ('time', w.DWORD), ('info', c.c_size_t)]


class Key(c.Structure):
    _fields_ = [('vk', w.WORD), ('scan', w.WORD), ('flags', w.DWORD),
                ('time', w.DWORD), ('info', c.c_size_t)]


class Payload(c.Union):
    _fields_ = [('mouse', Mouse), ('key', Key)]


class Input(c.Structure):
    _fields_ = [('type', w.DWORD), ('payload', Payload)]


def send(events):
    batch = (Input * len(events))(*events)
    if u.SendInput(len(batch), batch, c.sizeof(Input)) != len(batch):
        raise c.WinError()


def chord(keys, expected, hold=0, during=None):
    if u.GetForegroundWindow() not in expected:
        raise RuntimeError('Focus left the scene before a shortcut')

    # WebView2's shortcut recorder reads KeyboardEvent.code. A virtual key
    # without a scan code triggers global hotkeys but gives it no physical key.
    scans = {k: u.MapVirtualKeyW(k, 0) for k in keys}
    if not all(scans.values()):
        raise RuntimeError('No keyboard scan code for shortcut')

    def events(seq, flags):
        return [Input(1, Payload(key=Key(k, scans[k], flags | int(k in (0x23, 0x28))))) for k in seq]

    try:
        send(events(keys, 0))
        if hold:
            until = monotonic() + hold
            if during:
                during()
            sleep(max(0, until - monotonic()))
    finally:
        send(events(reversed(keys), 2))


def hotkey(letter, expected, **kwargs):
    key = ord(letter) if len(letter) == 1 else {'Down': 0x28, 'Backspace': 8, 'Space': 32}[letter]
    chord([0x11, 0x12, 0x10, key], expected, **kwargs)


def type_line(hwnd, line, interval):
    chord([0x11, 0x23], [hwnd])  # Ctrl+End
    chord([13], [hwnd])
    for char in line:
        if u.GetForegroundWindow() != hwnd or u.GetAsyncKeyState(27) & 0x8000:
            raise RuntimeError('Stopped typing in demo Notepad')
        send([Input(1, Payload(key=Key(0, ord(char), flag))) for flag in (4, 6)])
        sleep(interval)


def wheel(hwnd):
    if top(cursor()) != hwnd:
        raise RuntimeError('Unexpected window under wheel')
    send([Input(0, Payload(mouse=Mouse(data=-120, flags=0x0800)))])


def cursor():
    p = w.POINT()
    if not u.GetCursorPos(c.byref(p)):
        raise c.WinError()
    return p.x, p.y


def ease(a, b, t, arc):
    progress = t * t * (3 - 2 * t)
    x, y = (start + (end - start) * progress for start, end in zip(a, b))
    return round(x), round(y + arc * sin(pi * progress))


def move(point, seconds=.55, arc=-12):
    start = cursor()
    t0 = monotonic()
    while True:
        if u.GetAsyncKeyState(0x1b) & 0x8000:
            raise RuntimeError('Escape pressed')
        t = min((monotonic() - t0) / seconds, 1)
        if not u.SetCursorPos(*ease(start, point, t, arc)):
            raise c.WinError()
        if t == 1:
            return
        sleep(.008)


def click(hwnd, drag_to=None, duration=.85):
    if not hwnd or top(cursor()) != hwnd:
        raise RuntimeError('Unexpected window at click target')
    send([Input(0, Payload(mouse=Mouse(flags=2)))])
    try:
        sleep(.065)
        if drag_to:
            move(drag_to, duration, arc=0)
            sleep(.06)
    finally:
        send([Input(0, Payload(mouse=Mouse(flags=4)))])
