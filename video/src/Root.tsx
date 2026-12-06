import React from 'react';
import { Composition } from 'remotion';
import { DigitalTerraKeyVideo } from './DigitalTerraKeyVideo';
import { TIMELINE } from './timeline.generated';
import { VIDEO_FPS, VIDEO_HEIGHT, VIDEO_WIDTH } from './tokens';

export const RemotionRoot: React.FC = () => {
  return (
    <Composition
      id="DigitalTerraKeyExplainer"
      component={DigitalTerraKeyVideo}
      durationInFrames={TIMELINE.totalFrames}
      fps={VIDEO_FPS}
      width={VIDEO_WIDTH}
      height={VIDEO_HEIGHT}
    />
  );
};
