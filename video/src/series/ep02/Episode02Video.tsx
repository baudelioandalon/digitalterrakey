import React from 'react';
import { AbsoluteFill, Audio, staticFile, useCurrentFrame } from 'remotion';
import { COLORS } from '../shared/Tokens16x9';
import { WidescreenTransition } from '../shared/WidescreenTransition';
import { Ep2Act1TideStreams } from './scenes/Ep2Act1TideStreams';
import { Ep2Act2WebhooksBrands } from './scenes/Ep2Act2WebhooksBrands';
import { Ep2Act3Symbionts } from './scenes/Ep2Act3Symbionts';
import { Ep2Act4TwoCharRule } from './scenes/Ep2Act4TwoCharRule';
import { Ep2Act5PingKrakensBridge } from './scenes/Ep2Act5PingKrakensBridge';
import { TIMELINE } from './timeline.generated';

export const Episode02Video: React.FC = () => {
  const frame = useCurrentFrame();
  const [a1, a2, a3, a4, a5] = TIMELINE.scenes;

  return (
    <AbsoluteFill style={{ backgroundColor: COLORS.bgAbyss }}>
      <Audio src={staticFile('audio/ep02/master_audio.wav')} />

      {frame >= a1.startFrame && frame < a1.endFrame && <Ep2Act1TideStreams />}
      {frame >= a2.startFrame && frame < a2.endFrame && <Ep2Act2WebhooksBrands />}
      {frame >= a3.startFrame && frame < a3.endFrame && <Ep2Act3Symbionts />}
      {frame >= a4.startFrame && frame < a4.endFrame && <Ep2Act4TwoCharRule />}
      {frame >= a5.startFrame && frame <= a5.endFrame && <Ep2Act5PingKrakensBridge />}

      {TIMELINE.scenes.slice(0, -1).map((sc) => (
        <WidescreenTransition
          key={sc.id}
          kind={sc.transitionOut}
          boundaryFrame={sc.endFrame}
        />
      ))}
    </AbsoluteFill>
  );
};
