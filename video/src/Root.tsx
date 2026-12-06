import React from 'react';
import { Composition } from 'remotion';
import { DigitalTerraKeyVideo } from './DigitalTerraKeyVideo';
import { Episode01Video } from './series/ep01/Episode01Video';
import { TIMELINE as EP01_TIMELINE } from './series/ep01/timeline.generated';
import { WIDE_FPS, WIDE_HEIGHT, WIDE_WIDTH } from './series/shared/Tokens16x9';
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
    </>
  );
};
