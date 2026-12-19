"""Run without opening a window, taking screenshots or sending input."""
from pathlib import Path
from tempfile import TemporaryDirectory
from contextlib import redirect_stdout
from io import StringIO
from unittest.mock import Mock, patch
import ctypes
import unittest

from encode import comparison, ff, probe, still, video
from record import Stage, DECK, NOTES, app_json, main
from shots import IDS, Take
from windows import Input, ease, hotkey


class Tests(unittest.TestCase):
    def test_shortcut_editor_receives_scan_codes(self):
        with patch('windows.u') as api, patch('windows.send') as sender:
            api.GetForegroundWindow.return_value = 42
            api.MapVirtualKeyW.side_effect = lambda vk, _: {17: 29, 18: 56, 16: 42, 75: 37}[vk]
            hotkey('K', [42])
            pressed, released = ([event.payload.key for event in call.args[0]]
                                 for call in sender.call_args_list)
            self.assertEqual([event.scan for event in pressed], [29, 56, 42, 37])
            self.assertEqual([event.scan for event in released], [37, 42, 56, 29])
            self.assertTrue(all(event.flags & 2 for event in released))

    def test_dry_run(self):
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / 'untouched'
            command = ['record.py', '--dry-run', '--shot', 'all', '--takes', '3', '--out', str(out)]
            with patch('sys.argv', command), patch('record.u', spec_set=[]), \
                    patch('record.preflight', side_effect=AssertionError), \
                    patch('subprocess.Popen', side_effect=AssertionError), redirect_stdout(StringIO()) as log:
                main()
            self.assertFalse(out.exists())
            self.assertIn('42 takes', log.getvalue())
            self.assertIn('C2-receiver-take3.webm', log.getvalue())

    def test_safety(self):
        with patch('record.capture', side_effect=AssertionError), \
                patch('sys.argv', ['record.py', '--capture', '--dry-run']), \
                patch('sys.stderr', StringIO()), self.assertRaises(SystemExit):
            main()
        journal = Mock()
        journal.read_bytes.side_effect = [PermissionError(), b'[]']
        with patch('record.sleep'):
            self.assertEqual(app_json(journal), [])
            journal.read_bytes.side_effect = PermissionError()
            with self.assertRaises(PermissionError):
                app_json(journal)

    def test_shot_coverage(self):
        names = set()
        for shot in IDS:
            take = Take(shot, 2, 'out')
            for path in take.files:
                self.assertNotIn(path, names)
                names.add(path)
            clips = []
            for i, step in enumerate(take.steps):
                if step.action == 'record':
                    start = i + 1
                elif step.action == 'stop':
                    clip = take.steps[start:i]
                    self.assertEqual([(v.action, v.seconds) for v in (clip[0], clip[-1])],
                                     [('still', 2), ('still', 2)])
                    self.assertLess(sum(v.seconds for v in clip), 60)
                    clips.append([v for v in clip if v.args[:1] != ('Off-record',)])
                elif step.action == 'click':
                    for neighbour in (take.steps[i - 1], take.steps[i + 1]):
                        self.assertEqual(neighbour.action, 'still')
                        self.assertGreaterEqual(neighbour.seconds, .9)
            if shot in ('C1', 'C2'):
                self.assertEqual(len(clips), 2)
                self.assertEqual(*clips)
            else:
                self.assertEqual(len(clips), 1)
        self.assertEqual(len(names), 17)

    def test_extra_tray_hold(self):
        take = Take('E1-tray', 2, 'out')
        self.assertEqual(take.files, [Path('out/E1-tray-take2.mp4')])
        actions = [v.action for v in take.steps]
        self.assertIn('locate', actions)
        self.assertNotIn('hotkey', actions)
        self.assertEqual([s.seconds for s in take.steps[actions.index('record') + 1:actions.index('stop')]],
                         [2, 3, 2])

    def test_input(self):
        self.assertEqual(ctypes.sizeof(Input), 40 if ctypes.sizeof(ctypes.c_void_p) == 8 else 28)
        path = [ease((90, 10), (-10, 10), n / 10, -5) for n in range(11)]
        self.assertEqual((path[0], path[5], path[-1]), ((90, 10), (40, 5), (-10, 10)))
        self.assertLess(90 - path[1][0], path[4][0] - 40)

    def test_layout(self):
        stage = Stage.__new__(Stage)
        stage.x, stage.y = 400, 100
        for stage.scale in (1, 1.25, 1.5, 2):
            for box in (DECK, NOTES):
                x, y, w, h = stage.box(*box)
                self.assertLess(x + w, stage.point(688, 0)[0])
                self.assertLess(y + h, stage.point(0, 608)[1])
                x1, y1 = stage.point(453, 431)
                self.assertTrue(x < x1 < x + w and y < y1 < y + h)

    def test_pipeline(self):
        with TemporaryDirectory() as folder:
            out = Path(folder)
            src = out / 'testsrc.mkv'
            ff('-f', 'lavfi', '-i', 'testsrc=size=640x360:rate=30:duration=1.4',
               '-c:v', 'libx264rgb', '-crf', '0', '-preset', 'ultrafast', src)
            still(src, out / 'test.png', 1000, '600:340:10:10', .33)
            video('pick', ['-i', src], '[0:v]scale=1440:-2', out)
            comparison(src, src, 'What the meeting receives', .1, .2, 640, 360,
                       (140, 0, 450, 360), 1, out)
            for name, width in [('pick', 900), ('off-record-meeting', 1000)]:
                gif = probe(out / (name + '.gif'))['streams'][0]
                self.assertEqual(gif['width'], width)
                mp4 = out / (name + '.mp4')
                stream = probe(mp4)['streams'][0]
                self.assertEqual(stream['pix_fmt'], 'yuv420p')
                self.assertEqual(stream['codec_name'], 'h264')
                self.assertEqual(stream['r_frame_rate'], '30/1')
                data = mp4.read_bytes()
                self.assertLess(data.index(b'moov'), data.index(b'mdat'))


if __name__ == '__main__':
    unittest.main()
