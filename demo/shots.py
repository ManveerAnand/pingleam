"""One timeline for rehearsal and capture. Coordinates are logical pixels in the centred scene."""
from dataclasses import dataclass
from pathlib import Path

IDS = 'A1 A2 A2-light A3 B1 B2 B3 C1 C2 D1 D2 E1 E2 F1'.split()
TRAY = ('D2', 'E1', 'E1-tray')
DECK = (24, 34, 650, 535)
NOTES = (185, 306, 479, 241)
BOARD = (696, 154)
SLIDES = ('Totality', 'The corona', 'First light')
LINE = 'Pause. Let the light return.'


@dataclass
class Step:
    action: str
    args: tuple
    seconds: float


class Take:
    def __init__(self, shot, n, out):
        self.shot = shot
        self.n = n
        self.out = Path(out)
        self.steps = []
        self.files = []
        # A1 needs a strip of Notepad to click when the deck covers it.
        self.deck = (24, 34, 650, 443) if shot == 'A1' else DECK
        self.build()

    def add(self, action, *args, seconds=0):
        self.steps.append(Step(action, args, seconds))

    def pause(self, seconds):
        self.add('still', seconds=seconds)

    def aim(self, area, x, y, duration=.75):
        self.add('move', area, x, y, seconds=duration)

    def hit(self, target, x, y, *, area='scene', drag=None):
        self.aim(area, x, y)
        self.pause(.92)
        self.add('click', target, drag, seconds=2.1 if drag else .065)
        self.pause(.92)

    def button(self, x, y, **kwargs):
        self.hit('board', x, y, area='board', **kwargs)

    def key(self, key, target, hold=0):
        self.add('hotkey', 'Ctrl+Alt+Shift+' + key, target, seconds=hold)

    def slide(self, i, x, y):
        self.hit('slides', x, y)
        self.add('check', 'slide', SLIDES[i])

    def tray(self):
        self.add('reveal', 'taskbar', '85% width, bottom edge', seconds=1.2)
        self.hit('tray', 0, 0, area='PinGleam tray centre')
        self.add('check', 'flyout', True)

    def start(self, suffix=''):
        name = f'{self.shot}{suffix}-take{self.n}'
        file = self.out / (name + '.mp4')
        self.files.append(file)
        if self.shot == 'C2' and suffix == '-capture':
            receiver = self.out / f'C2-receiver-take{self.n}.webm'
            self.files.append(receiver)
            self.add('receiver', receiver, 18)
        self.add('record', file)
        self.pause(2)

    def stop(self):
        self.pause(2)
        self.add('stop')

    def build(self):
        s = self.shot
        if s not in IDS and s != 'E1-tray':
            raise ValueError(s)
        self.add('stage', 'Chrome slides', self.deck, 'Notepad', NOTES, 'PinGleam', BOARD)
        self.add('onboarding', 'Skip if needed', (340, 26), 'board')
        self.add('theme', 'light' if s == 'A2-light' else 'dark', 'if needed click board',
                 (319, 26), 'then move to scene', (680, 122))
        if s in ('A1', *TRAY):
            self.add('minimise board')
            self.add('check', 'board', False)
        if s in TRAY:
            self.add('reveal', 'taskbar', '85% width, bottom edge', seconds=1.2)
            self.add('locate', 'PinGleam tray centre via Windows UI Automation')
        if not s.startswith('A') and s not in TRAY:
            self.hit('notes', 377, 324)
            self.key('P', 'notes')
            self.add('check', 'opacity', 80)
            if s in ('B1', 'B2', 'B3', 'D1', 'F1', 'E2'):
                value = 100 if s == 'B1' else 60
                # Slider x=18..314 minus 7px thumb radius, range 15..100.
                self.button(round(25 + (value - 15) * 282 / 85), 152)
                self.add('check', 'opacity', value)
        if s == 'E2':
            self.key('T', 'board')
            self.add('check', 'through', True)
            self.slide(1, 138, 201)
            self.key('P', 'slides')
            self.add('check', 'two pins', True)
            self.button(158, 152)  # Re-raise the notes over the second pin.
            self.add('check', 'opacity', 55)
        if s == 'F1':
            self.hit('slides', 246, 56)  # Focus for the wheel.
        if s in TRAY:
            self.aim('PinGleam tray centre', -34, 0)
        else:
            self.aim('scene', 593, 260)
        if s in ('C1', 'C2'):
            for suffix in ('-screen', '-capture'):
                if suffix == '-capture':
                    self.slide(0, 128, 220)
                    self.button(344, 183)
                    self.aim('scene', 593, 260)
                self.add('check', 'Off-record', suffix == '-capture')
                self.start(suffix)
                self.pause(1.7)
                self.slide(1, 152, 203)
                self.pause(1.3)
                self.slide(2, 534, 201)
                self.pause(1.7)
                self.add('check', 'Off-record', suffix == '-capture')
                self.stop()
            self.button(344, 183)
            self.add('check', 'Off-record', False)
        else:
            self.start()
            if s == 'A1':
                for i in (1, 2):
                    self.slide(i, 124 + i * 40, 226)
                    self.add('check', 'covered', True)
                    self.aim('scene', 512, 395, .54)
                    self.hit('notes', 410, 492)
                    self.add('check', 'covered', False)
            elif s.startswith('A2'):
                self.key('W', 'board')
                self.add('check', 'picker', True)
                self.aim('scene', 151, 185, 1)
                self.pause(1.25)
                self.hit('picker', 380, 402)
                self.add('check', 'opacity', 80)
                self.aim('scene', 734, 274)
            elif s == 'A3':
                self.hit('notes', 363, 325)
                self.key('P', 'notes')
                self.add('check', 'opacity', 80)
                self.slide(1, 126, 231)
                self.add('check', 'covered', False)
            elif s == 'B1':
                self.button(307, 152, drag=(158, 152))
                self.add('check', 'opacity', 55)
                for value in (50, 45):
                    self.pause(.9)
                    self.key('Down', 'board')
                    self.add('check', 'opacity', value)
            elif s == 'B2':
                self.key('T', 'board')
                self.add('check', 'through', True)
                self.pause(.8)
                self.slide(1, 445, 425)
                self.slide(2, 340, 386)
            elif s == 'B3':
                self.pause(1)
                self.key('Space', 'board', 2)
                self.add('check', 'opacity', 60)
                self.pause(1)
            elif s == 'D1':
                self.button(288, 123)
                self.add('check', 'remembered', True)
                self.hit('notes', 638, 325)
                self.add('reopen', NOTES)
                self.add('check', 'opacity', 60)
            elif s == 'E1-tray':
                self.pause(3)
            elif s in ('D2', 'E1'):
                if s == 'E1':
                    self.pause(1)  # Three-second tray still including the opening handle.
                self.tray()
                if s == 'D2':
                    self.hit('flyout', 263, 23, area='flyout')
                    self.add('check', 'shortcuts', True)
                    self.button(252, 73)
                    self.key('K', 'board')
                    self.add('check', 'picker key', 'K')
                    self.pause(1)
                    self.tray()
                    self.aim('flyout', 100, 67)
                else:
                    self.aim('flyout', 100, 67)
                    self.pause(1)
                    self.aim('flyout', 263, 23)
                    self.pause(.8)
                    self.hit('flyout', 296, 23, area='flyout')
                    self.add('check', 'board', True)
            elif s == 'E2':
                self.pause(1.5)
                self.key('Backspace', 'board')
                self.add('check', 'restored', True)
                self.pause(2.5)
            elif s == 'F1':
                for i in (1, 2):
                    self.aim('scene', 132, 236 + i * 34, 1)
                    self.add('wheel', 'slides', -120)
                    self.add('check', 'slide', SLIDES[i])
                    self.pause(1.8)
                self.hit('notes', 386, 444)
                self.add('type', 'Ctrl+End, Enter', LINE, seconds=.14 * len(LINE))
                self.pause(2.8)
            self.stop()
        if s == 'D1':
            self.button(288, 123)
            self.add('check', 'remembered', False)
        if s == 'D2':
            self.button(352, 73)
            self.add('check', 'picker key', 'W')
        if s not in ('A1', *TRAY, 'E2'):
            self.key('Backspace', 'scene')
            self.add('check', 'restored', True)
        self.add('cleanup', 'close only staged processes, check recovery journal, restore cursor and focus')

    def describe(self):
        print(f'\n{self.shot} take {self.n} | full native display 60 fps | centred 1104x608 logical px')
        print('Coordinates relative to scene, panel client origin or Windows notification icon.')
        elapsed = 0
        for step in self.steps:
            args = ' '.join(str(a) for a in step.args if a is not None)
            print(f'{elapsed:6.2f}s {step.action:11} {args}  ({step.seconds:g}s)')
            elapsed += step.seconds
        return elapsed
