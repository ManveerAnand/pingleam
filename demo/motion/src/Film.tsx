import React from 'react';
import {
  AbsoluteFill, Easing, Img, OffthreadVideo, Sequence, continueRender, delayRender, interpolate, spring,
  staticFile, useCurrentFrame, useVideoConfig,
} from 'remotion';
import T from './timeline.json';

// ---------- brand ----------
const C = {
  bg: '#140923', orchid: '#AD63EE', deep: '#6E20A8', light: '#F4BAFF', ink: '#FDF9FF',
  orange: 'linear-gradient(90deg,#FF8E36,#FFD373)',
  rim: 'linear-gradient(100deg,#F4BAFF,#AD63EE,#6E20A8,#FFBD4C,#FF7D2F,#CD78FF)',
};
const SYNE = 'Syne, sans-serif', SANS = 'Jakarta, sans-serif', MONO = 'Mono, monospace';

const fontHandle = delayRender('fonts');
Promise.all([
  ['Syne', 'fonts/syne-latin.woff2'], ['Jakarta', 'fonts/plus-jakarta-sans-latin.woff2'],
  ['Mono', 'fonts/jetbrains-mono-latin.woff2'],
].map(([name, file]) => {
  const face = new FontFace(name, `url(${staticFile(file)})`, {weight: '200 800'});
  document.fonts.add(face);
  return face.load();
})).then(() => continueRender(fontHandle));

type Box = number[];
type Seg = any;
type Rect = {x: number; y: number; w: number; h: number};
const ease = Easing.bezier(.65, 0, .35, 1);
const clamp = {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'} as const;
const boxOf = (s: Seg): Box => (s.cam ? s.cam[0] : (T.boxes as any)[s.box]);

// ---------- layout per cut ----------
const L = {
  trailer: {
    card: {x: 176, y: 44, w: 1568, h: 882}, hook: {x: 700, y: 214, w: 1160, h: 653},
    band: 1003, caption: 42, keys: {x: 176, y: 970}, tall: false,
  },
  short: {
    card: {x: 40, y: 380, w: 1000, h: 1240}, hook: {x: 40, y: 380, w: 1000, h: 1240},
    band: 196, caption: 62, keys: {x: 540, y: 262}, tall: true,
  },
};
type Cut = 'trailer' | 'short';

// ---------- background: deep orchid with slow glows and light grain ----------
const Background: React.FC<{freezeAt?: number}> = ({freezeAt}) => {
  const raw = useCurrentFrame();
  const f = freezeAt !== undefined ? Math.min(raw, freezeAt) : raw;
  const {width, height} = useVideoConfig();
  const g = (ph: number, r: number) => [Math.sin(f / 170 + ph) * r, Math.cos(f / 210 + ph) * r];
  const [ax, ay] = g(0, 60), [bx, by] = g(2, 80), [cx, cy] = g(4, 50);
  return (
    <AbsoluteFill style={{background: C.bg, overflow: 'hidden'}}>
      <AbsoluteFill style={{background: `radial-gradient(${width * .55}px ${height * .5}px at ${width * .22 + ax}px ${height * .18 + ay}px, rgba(173,99,238,.30), transparent 70%)`}} />
      <AbsoluteFill style={{background: `radial-gradient(${width * .6}px ${height * .55}px at ${width * .85 + bx}px ${height * .9 + by}px, rgba(110,32,168,.45), transparent 70%)`}} />
      <AbsoluteFill style={{background: `radial-gradient(${width * .35}px ${height * .3}px at ${width * .7 + cx}px ${height * .25 + cy}px, rgba(255,142,54,.08), transparent 70%)`}} />
      <svg width={width} height={height} style={{position: 'absolute', opacity: .07, mixBlendMode: 'overlay'}}>
        <filter id="grain"><feTurbulence type="fractalNoise" baseFrequency=".85" numOctaves={2} seed={f % 12} /></filter>
        <rect width="100%" height="100%" filter="url(#grain)" />
      </svg>
    </AbsoluteFill>
  );
};

// ---------- footage card with camera ----------
const Card: React.FC<{rect: Rect; children: React.ReactNode; glow?: number}> = ({rect, children, glow = .22}) => (
  <div style={{
    position: 'absolute', left: rect.x, top: rect.y, width: rect.w, height: rect.h, borderRadius: 22, overflow: 'hidden',
    boxShadow: `0 40px 90px rgba(5,0,15,.55), 0 0 0 1px rgba(244,186,255,.22), 0 0 70px rgba(173,99,238,${glow})`,
    background: '#000',
  }}>{children}</div>
);

const Ripple: React.FC<{at: number; x: number; y: number; k: number}> = ({at, x, y, k}) => {
  const f = useCurrentFrame() - at;
  if (f < 0 || f > 40) return null;
  return (
    <>
      {[0, 7].map(d => {
        const p = interpolate(f - d, [0, 30], [0, 1], clamp);
        const r = (18 + 110 * Easing.out(Easing.cubic)(p)) / k;
        return <div key={d} style={{
          position: 'absolute', left: x - r, top: y - r, width: 2 * r, height: 2 * r, borderRadius: '50%',
          border: `${5 / k}px solid ${C.light}`, boxShadow: `0 0 ${24 / k}px ${C.orchid}`, opacity: (1 - p) * (f - d >= 0 ? 1 : 0),
        }} />;
      })}
    </>
  );
};

const Footage: React.FC<{seg: Seg; rect: Rect; suffix?: string; box?: Box}> = ({seg, rect, suffix = '', box}) => {
  const f = useCurrentFrame();
  const {fps} = useVideoConfig();
  const region = box || boxOf(seg);
  // Camera box (source px) eases between keyframes for b-roll pushes.
  let cam = region;
  if (seg.cam) {
    const p = ease(interpolate(f, [0, seg.dur], [0, 1], clamp));
    cam = seg.cam[0].map((v: number, i: number) => v + (seg.cam[1][i] - v) * p);
  }
  const k = rect.w / cam[2];
  // Punch on the cut, slow drift, and a spring bump at marked moments.
  let z = 1 + .03 * spring({frame: f, fps, config: {damping: 200}, durationInFrames: 14}) + .015 * f / seg.dur;
  for (const p of seg.punch || []) z += .035 * spring({frame: f - p, fps, config: {damping: 14, mass: .6}});
  if (seg.cam) z = 1;
  const click = seg.clicks?.[seg.clicks.length - 1];
  const ox = ((click ? click.x : cam[0] + cam[2] / 2) - cam[0]) * k;
  const oy = ((click ? click.y : cam[1] + cam[3] / 2) - cam[1]) * k;
  return (
    <div style={{position: 'absolute', inset: 0, transform: `scale(${z})`, transformOrigin: `${ox}px ${oy}px`}}>
      <div style={{position: 'absolute', left: -(cam[0] - region[0]) * k, top: -(cam[1] - region[1]) * k,
        width: region[2] * k, height: region[3] * k}}>
        <OffthreadVideo src={staticFile(`clips/${seg.id}${suffix}.mp4`)} muted
          style={{width: '100%', height: '100%', display: 'block'}} />
        {seg.glow && <PulseRect at={seg.glow.at} r={seg.glow.rect.map((v: number, i: number) => (v - region[i % 2]) * k)} />}
        {(seg.clicks || []).map((c: any) => <Ripple key={c.at} at={c.at} x={(c.x - region[0]) * k} y={(c.y - region[1]) * k} k={z} />)}
      </div>
      {seg.flash !== undefined && <Flash at={seg.flash} />}
    </div>
  );
};

const PulseRect: React.FC<{at: number; r: number[]}> = ({at, r}) => {
  const f = useCurrentFrame() - at;
  if (f < 0 || f > 70) return null;
  const o = interpolate(f, [0, 6, 70], [0, 1, 0], clamp);
  return <div style={{position: 'absolute', left: r[0], top: r[1], width: r[2], height: r[3], borderRadius: 10,
    boxShadow: `0 0 0 3px rgba(244,186,255,${o * .9}), 0 0 ${30 + f}px rgba(173,99,238,${o})`}} />;
};

const Flash: React.FC<{at: number}> = ({at}) => {
  const f = useCurrentFrame() - at;
  if (f < 0 || f > 14) return null;
  return <AbsoluteFill style={{background: C.light, opacity: interpolate(f, [0, 2, 14], [0, .28, 0])}} />;
};

// ---------- type ----------
const Words: React.FC<{text: string; at: number; size: number; font?: string; weight?: number; stagger?: number;
  color?: string; gradient?: string; align?: string}> = ({text, at, size, font = SANS, weight = 650, stagger = 7,
  color = C.ink, gradient, align = 'center'}) => {
  const f = useCurrentFrame();
  return (
    <div style={{display: 'flex', flexWrap: 'wrap', justifyContent: align, columnGap: size * .28, fontFamily: font,
      fontSize: size, fontWeight: weight, color, lineHeight: 1.12, letterSpacing: font === SYNE ? -.5 : 0}}>
      {text.split(' ').map((w, i) => {
        const p = interpolate(f - at - i * stagger, [0, 16], [0, 1], {...clamp, easing: Easing.out(Easing.cubic)});
        return <span key={i} style={{display: 'inline-block', opacity: p, transform: `translateY(${(1 - p) * 26}px)`,
          filter: `blur(${(1 - p) * 8}px)`, ...(gradient ? {backgroundImage: gradient, WebkitBackgroundClip: 'text',
            color: 'transparent'} : {})}}>{w}</span>;
      })}
    </div>
  );
};

const Caption: React.FC<{seg: Seg; cut: Cut}> = ({seg, cut}) => {
  const l = L[cut];
  return (
    <div style={{position: 'absolute', left: 0, right: 0, top: l.band - l.caption * .62, display: 'flex',
      justifyContent: 'center', textShadow: '0 2px 18px rgba(10,0,20,.6)'}}>
      <Words text={seg.caption} at={seg.captionAt || 0} size={l.caption} weight={l.tall ? 700 : 600} />
    </div>
  );
};

// ---------- keycaps ----------
const Keycaps: React.FC<{keys: any; cut: Cut}> = ({keys, cut}) => {
  const f = useCurrentFrame() - keys.at;
  const {fps} = useVideoConfig();
  const l = L[cut];
  if (f < 0) return null;
  const out = keys.out !== undefined ? interpolate(f + keys.at, [keys.out - 10, keys.out], [1, 0], clamp) : 1;
  const press = keys.press || [];
  const staggered = press.length === keys.caps.length;
  const fl = keys.flip ? f + keys.at - keys.flip.at : -1;
  const h = cut === 'short' ? 72 : 64;
  return (
    <div style={{position: 'absolute', left: l.keys.x, top: l.keys.y, display: 'flex', gap: 12, opacity: out,
      transform: cut === 'short' ? 'translateX(-50%)' : undefined, alignItems: 'flex-start'}}>
      {keys.caps.map((cap: string, i: number) => {
        const pop = spring({frame: f - i * 4, fps, config: {damping: 13, mass: .5}});
        const local = f + keys.at;
        let down = false;
        if (staggered) down = local >= press[i] && local < (keys.up ?? 1e9);
        else down = press.some((p: number) => local >= p && local < p + 9);
        if (keys.hold) down = local >= keys.hold[0] && local < keys.hold[1];
        const last = i === keys.caps.length - 1;
        const label = last && keys.flip && fl >= 0 ? keys.flip.to : cap;
        const flipAngle = last && keys.flip ? interpolate(fl, [-6, 0, 6], [0, 90, 0], clamp) : 0;
        const slam = last && keys.slam && down;
        const wide = cap.length > 1;
        return (
          <div key={i} style={{transform: `scale(${pop}) translateY(${down ? 5 : 0}px) scale(${slam ? 1.08 : 1})`,
            perspective: 400}}>
            <div style={{
              height: h, minWidth: h, padding: wide ? '0 22px' : 0, boxSizing: 'border-box', display: 'flex',
              alignItems: 'center', justifyContent: 'center', borderRadius: 14,
              fontFamily: cap.length === 1 ? MONO : SANS, fontWeight: 600, fontSize: cap.length === 1 ? h * .44 : h * .36,
              color: C.ink, transform: `rotateX(${flipAngle}deg)`,
              background: down ? 'linear-gradient(180deg,rgba(173,99,238,.55),rgba(110,32,168,.45))'
                : 'linear-gradient(180deg,rgba(255,255,255,.16),rgba(255,255,255,.05))',
              border: '1px solid rgba(255,255,255,.14)', borderTop: '1px solid rgba(255,255,255,.55)',
              boxShadow: down ? '0 1px 0 rgba(0,0,0,.4), 0 0 26px rgba(173,99,238,.55)'
                : '0 6px 0 rgba(10,2,25,.65), 0 10px 24px rgba(0,0,0,.35)',
              backdropFilter: 'blur(10px)',
            }}>{label === '↓' ? <svg width={h * .34} height={h * .4} viewBox="0 0 12 14"><path d="M6 1v11M1.5 7.5 6 12l4.5-4.5"
              stroke={C.ink} strokeWidth="1.8" fill="none" strokeLinecap="round" strokeLinejoin="round" /></svg> : label}</div>
          </div>
        );
      })}
      {keys.hold && <HoldBar keys={keys} />}
    </div>
  );
};

const HoldBar: React.FC<{keys: any}> = ({keys}) => {
  const f = useCurrentFrame();
  const p = interpolate(f, keys.hold, [0, 1], clamp) * (f < keys.hold[1] ? 1 : interpolate(f, [keys.hold[1], keys.hold[1] + 8], [1, 0], clamp));
  return <div style={{position: 'absolute', left: 0, right: 0, bottom: -16, height: 5, borderRadius: 3,
    background: 'rgba(255,255,255,.12)'}}>
    <div style={{width: `${p * 100}%`, height: '100%', borderRadius: 3, background: C.orange}} />
  </div>;
};

// ---------- small graphics ----------
const Counter: React.FC<{seg: Seg; cut: Cut}> = ({seg, cut}) => {
  const f = useCurrentFrame();
  const t = seg.in + f / T.fps * seg.rate;
  const pts = T.counter;
  let v = pts[pts.length - 1][1];
  for (let i = 1; i < pts.length; i++) if (t < pts[i][0]) {
    const [t0, v0] = pts[i - 1], [t1, v1] = pts[i];
    v = v0 + (v1 - v0) * (t - t0) / (t1 - t0); break;
  }
  const pop = interpolate(f, [10, 24], [0, 1], {...clamp, easing: Easing.out(Easing.cubic)});
  const short = cut === 'short';
  const pos = short ? {left: 290, top: 238, width: 500} : {left: 176 + 1568 - 400, top: 44 + 26, width: 370};
  return (
    <div style={{position: 'absolute', ...pos, padding: short ? '6px 0 0' : '14px 26px 22px', boxSizing: 'border-box',
      borderRadius: 20, opacity: pop, transform: `translateY(${(1 - pop) * 16}px)`,
      background: short ? undefined : 'rgba(20,9,35,.72)', border: short ? undefined : '1px solid rgba(244,186,255,.22)',
      backdropFilter: short ? undefined : 'blur(14px)', textAlign: 'center'}}>
      <div style={{fontFamily: SYNE, fontWeight: 800, fontSize: short ? 96 : 92, lineHeight: 1, color: C.ink,
        fontVariantNumeric: 'tabular-nums'}}>{Math.round(v)}%</div>
      <div style={{marginTop: 12, height: 8, borderRadius: 4, background: 'rgba(255,255,255,.14)'}}>
        <div style={{width: `${v}%`, height: '100%', borderRadius: 4, background: C.orange,
          boxShadow: '0 0 16px rgba(255,142,54,.6)'}} />
      </div>
    </div>
  );
};

const Pill: React.FC<{children: React.ReactNode; size?: number; style?: React.CSSProperties}> = ({children, size = 26, style}) => (
  <div style={{display: 'inline-flex', alignItems: 'center', gap: size * .45, padding: `${size * .36}px ${size * .8}px`,
    borderRadius: 999, background: 'rgba(20,9,35,.72)', border: '1px solid rgba(244,186,255,.25)', color: C.ink,
    fontFamily: SANS, fontWeight: 600, fontSize: size, backdropFilter: 'blur(14px)', whiteSpace: 'nowrap', ...style}}>
    {children}
  </div>
);

const Bookmark: React.FC<{at: number; cut: Cut}> = ({at, cut}) => {
  const f = useCurrentFrame() - at;
  const {fps} = useVideoConfig();
  if (f < 0) return null;
  const s = spring({frame: f, fps, config: {damping: 10, mass: .5}});
  const l = L[cut];
  return (
    <div style={{position: 'absolute', left: l.keys.x, top: l.keys.y, transform: `scale(${s})`}}>
      <Pill size={28}><svg width="26" height="30" viewBox="0 0 24 28"><path d="M4 2h16v24l-8-6-8 6z" fill="url(#bm)" />
        <defs><linearGradient id="bm" x1="0" x2="1"><stop offset="0" stopColor="#FF8E36" /><stop offset="1" stopColor="#FFD373" /></linearGradient></defs>
      </svg>Remembered</Pill>
    </div>
  );
};

// ---------- scenes ----------
const ShotScene: React.FC<{seg: Seg; cut: Cut}> = ({seg, cut}) => {
  const l = L[cut];
  const rect = seg.kind === 'hook' ? l.hook : l.card;
  return (
    <AbsoluteFill>
      <Background />
      <Card rect={rect}><Footage seg={seg} rect={rect} /></Card>
      {seg.caption && <Caption seg={seg} cut={cut} />}
      {seg.keys && <Keycaps keys={seg.keys} cut={cut} />}
      {seg.counter && <Counter seg={seg} cut={cut} />}
      {seg.bookmark !== undefined && <Bookmark at={seg.bookmark} cut={cut} />}
      {seg.facts && <Facts seg={seg} />}
    </AbsoluteFill>
  );
};

const Facts: React.FC<{seg: Seg}> = ({seg}) => {
  const f = useCurrentFrame();
  return (
    <div style={{position: 'absolute', left: 0, right: 0, top: 966, display: 'flex', justifyContent: 'center', gap: 26}}>
      {seg.facts.map((t: string, i: number) => {
        const p = interpolate(f - seg.factsAt[i], [0, 16], [0, 1], {...clamp, easing: Easing.out(Easing.cubic)});
        return <div key={i} style={{opacity: p, transform: `translateY(${(1 - p) * 24}px)`, filter: `blur(${(1 - p) * 6}px)`}}>
          <Pill size={30}><span style={{width: 9, height: 9, borderRadius: 5, background: C.orange}} />{t}</Pill>
        </div>;
      })}
    </div>
  );
};

// Bars 1-2: kinetic headline beside the hook footage (16:9), or above it (9:16, already on screen at frame 0).
const Headline: React.FC<{cut: Cut; drops: number[]}> = ({cut, drops}) => {
  const f = useCurrentFrame();
  const {fps} = useVideoConfig();
  const short = cut === 'short';
  const size = short ? 78 : 62;
  let y = 0, o = 1;
  if (short) {
    for (const d of drops) y += 16 * Math.sin(Math.min(1, Math.max(0, (f - d) / 14)) * Math.PI);
  } else {
    const s = spring({frame: f - drops[0], fps, config: {damping: 11, mass: .7}});
    y = (1 - s) * -90; o = interpolate(f - drops[0], [0, 6], [0, 1], clamp);
    for (const d of drops.slice(1)) y += 14 * Math.sin(Math.min(1, Math.max(0, (f - d) / 14)) * Math.PI);
  }
  return (
    <div style={{position: 'absolute', ...(short ? {left: 0, right: 0, top: 104} : {left: 96, top: 400, width: 610})}}>
      {short
        ? <div style={{fontFamily: SYNE, fontWeight: 700, fontSize: size, color: C.ink, textAlign: 'center', lineHeight: 1.1}}>Your notes keep</div>
        : <Words text="Your notes keep" at={4} size={size} font={SYNE} weight={700} align="flex-start" stagger={8} />}
      <div style={{fontFamily: SYNE, fontWeight: 700, fontSize: size, lineHeight: 1.12, marginTop: 10, textAlign: short ? 'center' : 'left',
        transform: `translateY(${y}px)`, opacity: o, backgroundImage: 'linear-gradient(90deg,#F4BAFF,#CD78FF 60%,#FFBD4C)',
        WebkitBackgroundClip: 'text', color: 'transparent'}}>falling behind.</div>
    </div>
  );
};

const Icon: React.FC<{size: number; at?: number}> = ({size, at = 0}) => {
  const f = useCurrentFrame();
  const {fps} = useVideoConfig();
  const s = spring({frame: f - at, fps, config: {damping: 11, mass: .8}});
  return <Img src={staticFile('icon.svg')} style={{width: size, height: size, transform: `scale(${.4 + .6 * s})`, opacity: Math.min(1, s * 2),
    filter: 'drop-shadow(0 18px 40px rgba(173,99,238,.55))'}} />;
};

const Wordmark: React.FC<{size: number; at: number; sweep?: number}> = ({size, at, sweep}) => {
  const f = useCurrentFrame();
  const p = interpolate(f - at, [0, 18], [0, 1], {...clamp, easing: Easing.out(Easing.cubic)});
  const sw = sweep === undefined ? -1 : interpolate(f, [sweep, sweep + 40], [0, 1], {...clamp, easing: ease});
  return (
    <div style={{position: 'relative', fontFamily: SYNE, fontWeight: 800, fontSize: size, letterSpacing: -2, lineHeight: 1,
      opacity: p, transform: `translateY(${(1 - p) * 30}px)`, filter: `blur(${(1 - p) * 8}px)`}}>
      <span style={{backgroundImage: `linear-gradient(100deg, ${C.ink} 0%, ${C.ink} ${sw * 140 - 30}%, #FFFFFF ${sw * 140 - 20}%, #F4BAFF ${sw * 140 - 10}%, ${C.ink} ${sw * 140}%, ${C.ink} 100%)`,
        WebkitBackgroundClip: 'text', color: 'transparent'}}>PinGleam</span>
    </div>
  );
};

const TitleScene: React.FC = () => (
  <AbsoluteFill>
    <Background />
    <AbsoluteFill style={{alignItems: 'center', justifyContent: 'center', flexDirection: 'column', gap: 26}}>
      <Icon size={190} />
      <Wordmark size={150} at={6} sweep={22} />
      <div style={{marginTop: 6}}><Words text="Keep any window on top." at={26} size={44} stagger={5} color="rgba(253,249,255,.86)" /></div>
    </AbsoluteFill>
  </AbsoluteFill>
);

const OffScene: React.FC = () => {
  const f = useCurrentFrame();
  const p = interpolate(f, [30, 52], [0, 1], {...clamp, easing: Easing.out(Easing.cubic)});
  return (
    <AbsoluteFill>
      <Background />
      <AbsoluteFill style={{alignItems: 'center', justifyContent: 'center', flexDirection: 'column', gap: 20}}>
        <Words text="Now the clever part." at={2} size={46} stagger={6} color="rgba(253,249,255,.8)" />
        <div style={{fontFamily: SYNE, fontWeight: 800, fontSize: 176, letterSpacing: -3, lineHeight: 1.05, opacity: p,
          transform: `scale(${.94 + .06 * p})`, filter: `blur(${(1 - p) * 10}px) drop-shadow(0 0 ${28 * p}px rgba(173,99,238,.7))`,
          backgroundImage: C.rim, WebkitBackgroundClip: 'text', color: 'transparent'}}>Off-record.</div>
      </AbsoluteFill>
    </AbsoluteFill>
  );
};

const RecPill: React.FC<{mode: string; size: number}> = ({mode, size}) => {
  const f = useCurrentFrame();
  const beat = (f % 30) / 30;
  const o = .45 + .55 * Math.exp(-beat * 4);
  const rec = mode === 'recording';
  return <Pill size={size} style={{padding: `${size * .2}px ${size * .6}px`}}>
    <span style={{width: size * .45, height: size * .45, borderRadius: '50%', background: rec ? '#FF3B4E' : '#38D27A',
      opacity: o, boxShadow: `0 0 ${12 * o}px ${rec ? '#FF3B4E' : '#38D27A'}`}} />{rec ? 'REC' : 'Sharing'}</Pill>;
};

const SplitScene: React.FC<{seg: Seg; cut: Cut; first: boolean}> = ({seg, cut, first}) => {
  const f = useCurrentFrame();
  const tall = cut === 'short';
  const box = (T.boxes as any)[seg.box];
  const open = first ? interpolate(f, [0, 22], [0, 1], {...clamp, easing: ease}) : 1;
  const other = seg.mode === 'recording' ? 'What the recording sees' : 'What the meeting sees';
  const cards: Rect[] = tall
    ? [{x: 110, y: 360, w: 860, h: 602}, {x: 110, y: 1030, w: 860, h: 602}]
    : [{x: 60, y: 124, w: 880, h: Math.round(880 * box[3] / box[2])}, {x: 980, y: 124, w: 880, h: Math.round(880 * box[3] / box[2])}];
  const labels = ['Your screen', other];
  const labelSize = tall ? 34 : 30;
  const fade = interpolate(f, [0, 10], [first ? 1 : 0, 1], clamp);
  return (
    <AbsoluteFill>
      <Background />
      {cards.map((r, i) => {
        const clip = tall
          ? (i === 0 ? `inset(${(1 - open) * 100}% 0 0 0 round 22px)` : `inset(0 0 ${(1 - open) * 100}% 0 round 22px)`)
          : (i === 0 ? `inset(0 0 0 ${(1 - open) * 100}% round 22px)` : `inset(0 ${(1 - open) * 100}% 0 0 round 22px)`);
        const shift = (1 - open) * 50 * (i === 0 ? 1 : -1);
        return (
          <React.Fragment key={i}>
            <div style={{position: 'absolute', inset: 0, clipPath: clip, transform: tall ? `translateY(${shift}px)` : `translateX(${shift}px)`}}>
              <Card rect={r} glow={i === 1 ? .32 : .18}>
                <Footage seg={{...seg, punch: [], clicks: []}} rect={r} suffix={i === 0 ? '' : '-b'} box={box} />
              </Card>
            </div>
            <div style={{position: 'absolute', left: r.x, width: r.w, top: r.y - (tall ? 52 : 50), display: 'flex', gap: 14,
              justifyContent: tall ? 'flex-start' : 'center', alignItems: 'center', opacity: open * fade}}>
              <span style={{fontFamily: SANS, fontWeight: 650, fontSize: labelSize, color: C.ink}}>{labels[i]}</span>
              {i === 1 && <RecPill mode={seg.mode} size={tall ? 24 : 22} />}
            </div>
          </React.Fragment>
        );
      })}
      {tall ? (
        <div style={{position: 'absolute', left: 90, right: 90, top: 84, textAlign: 'center'}}>
          <div style={{fontFamily: SYNE, fontWeight: 800, fontSize: 72, lineHeight: 1, backgroundImage: C.rim,
            WebkitBackgroundClip: 'text', color: 'transparent', display: 'inline-block'}}>Off-record.</div>
          <div style={{marginTop: 18}}><Words text="Windows leaves it out of" at={8} size={34} stagger={3} /></div>
          <Words text="screen shares and recordings." at={20} size={34} stagger={3} />
          <div style={{marginTop: 8, fontFamily: SANS, fontSize: 28, fontWeight: 500, color: 'rgba(253,249,255,.72)'}}>Cameras and phones still see it.</div>
        </div>
      ) : (
        <div style={{position: 'absolute', left: 0, right: 0, top: 124 + cards[0].h + 34, textAlign: 'center'}}>
          {first ? <Words text="Windows leaves it out of screen shares and recordings." at={20} size={36} stagger={3} />
            : <div style={{fontFamily: SANS, fontSize: 36, fontWeight: 650, color: C.ink}}>Windows leaves it out of screen shares and recordings.</div>}
          <div style={{marginTop: 10, fontFamily: SANS, fontSize: 27, fontWeight: 500, color: 'rgba(253,249,255,.72)',
            opacity: first ? interpolate(f, [40, 56], [0, 1], clamp) : 1}}>Cameras and phones still see it.</div>
        </div>
      )}
    </AbsoluteFill>
  );
};

const EndScene: React.FC<{cut: Cut; dur: number}> = ({cut, dur}) => {
  const tall = cut === 'short';
  return (
    <AbsoluteFill>
      <Background freezeAt={dur - 200} />
      <AbsoluteFill style={{alignItems: 'center', justifyContent: 'center', flexDirection: 'column', gap: tall ? 30 : 24}}>
        <Icon size={tall ? 260 : 210} />
        <Wordmark size={tall ? 112 : 140} at={6} sweep={30} />
        <div style={{marginTop: 10}}><Words text="Free · Open source · Windows 11" at={24} size={tall ? 46 : 42} stagger={4} color="rgba(253,249,255,.86)" /></div>
        <div style={{marginTop: tall ? 22 : 14}}><Words text="pingleam.manveer.live" at={40} size={tall ? 50 : 46} weight={700} gradient={C.orange} /></div>
      </AbsoluteFill>
    </AbsoluteFill>
  );
};

// ---------- film ----------
export const Film: React.FC<{cut: Cut}> = ({cut}) => {
  const segs: Seg[] = (T as any)[cut].segments;
  const firstSplit = segs.find(s => s.kind === 'split');
  const hooks = segs.filter(s => s.kind === 'hook');
  return (
    <AbsoluteFill style={{background: C.bg}}>
      {segs.map((s, i) => (
        <Sequence key={i} from={s.from} durationInFrames={s.dur}>
          {s.kind === 'title' ? <TitleScene /> : s.kind === 'offcard' ? <OffScene /> : s.kind === 'end' ? <EndScene cut={cut} dur={s.dur} />
            : s.kind === 'split' ? <SplitScene seg={s} cut={cut} first={s === firstSplit} /> : <ShotScene seg={s} cut={cut} />}
        </Sequence>
      ))}
      <Sequence from={0} durationInFrames={hooks.reduce((a, s) => a + s.dur, 0)}>
        <Headline cut={cut} drops={hooks.map(s => s.from + s.punch[0])} />
      </Sequence>
    </AbsoluteFill>
  );
};

// ---------- stills ----------
const still = (id: string, at: number): Seg => ({...(T.trailer.segments as Seg[]).find(s => s.id === id), punch: [], clicks: [], glow: undefined});

export const Poster: React.FC = () => {
  const seg = still('t-b2', 200);
  const rect = {x: 820, y: 186, w: 1000, h: 563};
  return (
    <AbsoluteFill>
      <Background freezeAt={0} />
      <Card rect={rect} glow={.35}><Sequence from={-200}><Footage seg={{...seg, dur: 1e9}} rect={rect} /></Sequence></Card>
      <div style={{position: 'absolute', left: 110, top: 300, width: 600, display: 'flex', flexDirection: 'column', gap: 22}}>
        <Img src={staticFile('icon.svg')} style={{width: 120, height: 120, filter: 'drop-shadow(0 14px 30px rgba(173,99,238,.5))'}} />
        <div style={{fontFamily: SYNE, fontWeight: 800, fontSize: 88, letterSpacing: -2, color: C.ink, lineHeight: 1}}>PinGleam</div>
        <div style={{fontFamily: SANS, fontWeight: 600, fontSize: 40, color: 'rgba(253,249,255,.9)'}}>Keep any window on top.</div>
        <div style={{fontFamily: SANS, fontWeight: 500, fontSize: 28, color: 'rgba(253,249,255,.66)'}}>Free · Open source · Windows 11</div>
      </div>
      <div style={{position: 'absolute', left: 820, top: 800, width: 1000, textAlign: 'center', fontFamily: SANS, fontWeight: 700,
        fontSize: 34, backgroundImage: C.orange, WebkitBackgroundClip: 'text', color: 'transparent'}}>pingleam.manveer.live</div>
    </AbsoluteFill>
  );
};

export const Thumb: React.FC = () => {
  const seg = still('t-a2', 300);
  const rect = {x: 640, y: 160, w: 600, h: 338};
  return (
    <AbsoluteFill>
      <Background freezeAt={0} />
      <Card rect={rect} glow={.45}><Sequence from={-300}><Footage seg={{...seg, dur: 1e9}} rect={rect} /></Sequence></Card>
      <div style={{position: 'absolute', left: 54, top: 150, width: 520}}>
        <div style={{fontFamily: SYNE, fontWeight: 800, fontSize: 84, lineHeight: .98, letterSpacing: -2, color: C.ink}}>Notes</div>
        <div style={{fontFamily: SYNE, fontWeight: 800, fontSize: 84, lineHeight: .98, letterSpacing: -2, color: C.ink}}>stay</div>
        <div style={{fontFamily: SYNE, fontWeight: 800, fontSize: 84, lineHeight: .98, letterSpacing: -2, backgroundImage: C.rim,
          WebkitBackgroundClip: 'text', color: 'transparent'}}>on top.</div>
      </div>
      <div style={{position: 'absolute', left: 54, top: 560, display: 'flex', alignItems: 'center', gap: 16}}>
        <Img src={staticFile('icon.svg')} style={{width: 72, height: 72}} />
        <div style={{fontFamily: SYNE, fontWeight: 800, fontSize: 54, color: C.ink}}>PinGleam</div>
        <div style={{marginLeft: 18}}><Pill size={26}>Free for Windows 11</Pill></div>
      </div>
    </AbsoluteFill>
  );
};
