"""Run without opening a window, taking screenshots or sending input."""
from pathlib import Path
from tempfile import TemporaryDirectory
import ctypes
import unittest

from encode import comparison, ff, probe, still, video
from record import Stage, DECK, NOTES
from windows import Input, ease


class Tests(unittest.TestCase):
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
