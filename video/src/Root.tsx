import React from 'react';
import { Composition } from 'remotion';
import { DigitalTerraKeyVideo } from './DigitalTerraKeyVideo';
import { Episode01Video } from './series/ep01/Episode01Video';
import { TIMELINE as EP01_TIMELINE } from './series/ep01/timeline.generated';
import { Episode02Video } from './series/ep02/Episode02Video';
import { TIMELINE as EP02_TIMELINE } from './series/ep02/timeline.generated';
import { Episode03Video } from './series/ep03/Episode03Video';
import { TIMELINE as EP03_TIMELINE } from './series/ep03/timeline.generated';
import { Episode04Video } from './series/ep04/Episode04Video';
import { TIMELINE as EP04_TIMELINE } from './series/ep04/timeline.generated';
import { WIDE_FPS, WIDE_HEIGHT, WIDE_WIDTH } from './series/shared/Tokens16x9';
import {
  DEFAULT_SHORT_TIMELINE,
  DEFAULT_SHORT_VISUAL,
  ShortEpisodeVideo,
  calculateShortMetadata,
} from './shorts/ShortEpisodeVideo';
import { TIMELINE } from './timeline.generated';
import { VIDEO_FPS, VIDEO_HEIGHT, VIDEO_WIDTH } from './tokens';

export const RemotionRoot: React.FC = () => {
  return (
    <>
      <Composition
        id="DigitalTerraKeyExplainer"
        component={DigitalTerraKeyVideo}
        durationInFrames={TIMELINE.totalFrames}
        fps={VIDEO_FPS}
        width={VIDEO_WIDTH}
        height={VIDEO_HEIGHT}
      />
      <Composition
        id="DigitalTerraKeyEp01"
        component={Episode01Video}
        durationInFrames={EP01_TIMELINE.totalFrames}
        fps={WIDE_FPS}
        width={WIDE_WIDTH}
        height={WIDE_HEIGHT}
      />
      <Composition
        id="DigitalTerraKeyEp02"
        component={Episode02Video}
        durationInFrames={EP02_TIMELINE.totalFrames}
        fps={WIDE_FPS}
        width={WIDE_WIDTH}
        height={WIDE_HEIGHT}
      />
      <Composition
        id="DigitalTerraKeyEp03"
        component={Episode03Video}
        durationInFrames={EP03_TIMELINE.totalFrames}
        fps={WIDE_FPS}
        width={WIDE_WIDTH}
        height={WIDE_HEIGHT}
      />
      <Composition
        id="DigitalTerraKeyEp04"
        component={Episode04Video}
        durationInFrames={EP04_TIMELINE.totalFrames}
        fps={WIDE_FPS}
        width={WIDE_WIDTH}
        height={WIDE_HEIGHT}
      />
      <Composition
        id="DigitalTerraKeyShort"
        component={ShortEpisodeVideo}
        durationInFrames={DEFAULT_SHORT_TIMELINE.totalFrames}
        fps={VIDEO_FPS}
        width={VIDEO_WIDTH}
        height={VIDEO_HEIGHT}
        defaultProps={{
          shortId: 's01',
          timeline: DEFAULT_SHORT_TIMELINE,
          visual: DEFAULT_SHORT_VISUAL,
        }}
        calculateMetadata={calculateShortMetadata}
      />
    </>
  );
};
