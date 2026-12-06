import React from 'react';
import { AbsoluteFill, Audio, staticFile, useCurrentFrame } from 'remotion';
import { COLORS } from '../shared/Tokens16x9';
import { WidescreenTransition } from '../shared/WidescreenTransition';
import { Ep1Act1Prologue } from './scenes/Ep1Act1Prologue';
import { Ep1Act2Buoys } from './scenes/Ep1Act2Buoys';
import { Ep1Act3Lighthouses } from './scenes/Ep1Act3Lighthouses';
import { Ep1Act4FishPulse } from './scenes/Ep1Act4FishPulse';
import { Ep1Act5EconomyBridge } from './scenes/Ep1Act5EconomyBridge';
import { TIMELINE } from './timeline.generated';

export const Episode01Video: React.FC = () => {
  const frame = useCurrentFrame();
  const [a1, a2, a3, a4, a5] = TIMELINE.scenes;

  return (
    <AbsoluteFill style={{ backgroundColor: COLORS.bgAbyss }}>
      <Audio src={staticFile('audio/ep01/master_audio.wav')} />

      {frame >= a1.startFrame && frame < a1.endFrame && <Ep1Act1Prologue />}
      {frame >= a2.startFrame && frame < a2.endFrame && <Ep1Act2Buoys />}
      {frame >= a3.startFrame && frame < a3.endFrame && <Ep1Act3Lighthouses />}
      {frame >= a4.startFrame && frame < a4.endFrame && <Ep1Act4FishPulse />}
      {frame >= a5.startFrame && frame <= a5.endFrame && <Ep1Act5EconomyBridge />}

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
