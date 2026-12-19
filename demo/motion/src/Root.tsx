import React from 'react';
import {Composition, Still} from 'remotion';
import T from './timeline.json';
import {Film, Poster, Thumb} from './Film';

export const Root: React.FC = () => (
  <>
    <Composition id="Trailer" component={Film} durationInFrames={T.trailer.frames} fps={T.fps}
      width={T.trailer.width} height={T.trailer.height} defaultProps={{cut: 'trailer' as const}} />
    <Composition id="Short" component={Film} durationInFrames={T.short.frames} fps={T.fps}
      width={T.short.width} height={T.short.height} defaultProps={{cut: 'short' as const}} />
    <Still id="Poster" component={Poster} width={1920} height={1080} />
    <Still id="Thumb" component={Thumb} width={1280} height={720} />
  </>
);
