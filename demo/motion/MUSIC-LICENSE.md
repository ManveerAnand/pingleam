# PinGleam theme — music licence

**Track:** `pingleam-theme.wav` (60 s), `pingleam-short.wav` (30 s), stems `stems/drums.wav`,
`stems/bass.wav`, `stems/music.wav`, `stems/fx.wav`, and the UI sound effects in the trailer mixes.

**Source:** composed and synthesized in code by `demo/motion/music.py` in the PinGleam repository
(numpy/scipy oscillators, filtered noise and envelopes; fixed random seed). No recordings, samples,
sample packs, loops, presets or third-party audio of any kind were used. Every sample is computed by
that script, so the audio is an original work generated for this project.

**Licence:** same as the PinGleam project, MIT. Free to use commercially, edit, re-cut and
publish, including on YouTube and other platforms. No attribution required. The track is not
registered with Content ID or any rights-management service.

To regenerate it byte-for-byte: `python demo/motion/music.py OUT_DIR` (the build script then
normalises it to −14 LUFS with ffmpeg `loudnorm`).

Created 19 December 2026.
