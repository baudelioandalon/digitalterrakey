import React from 'react';
import { AbsoluteFill, Audio, staticFile, useCurrentFrame } from 'remotion';
import { COLORS } from '../shared/Tokens16x9';
import { WidescreenTransition } from '../shared/WidescreenTransition';
import { Ep3Act1RustCrates } from './scenes/Ep3Act1RustCrates';
import { Ep3Act2WaveEngine } from './scenes/Ep3Act2WaveEngine';
import { Ep3Act3QuadkeyTiers } from './scenes/Ep3Act3QuadkeyTiers';
import { Ep3Act4StealthZeroize } from './scenes/Ep3Act4StealthZeroize';
import { Ep3Act5DualOutputBridge } from './scenes/Ep3Act5DualOutputBridge';
import { TIMELINE } from './timeline.generated';

export const Episode03Video: React.FC = () => {
  const frame = useCurrentFrame();
  const [a1, a2, a3, a4, a5] = TIMELINE.scenes;

  return (
    <AbsoluteFill style={{ backgroundColor: COLORS.bgAbyss }}>
      <Audio src={staticFile('audio/ep03/master_audio.wav')} />

      {frame >= a1.startFrame && frame < a1.endFrame && <Ep3Act1RustCrates />}
      {frame >= a2.startFrame && frame < a2.endFrame && <Ep3Act2WaveEngine />}
      {frame >= a3.startFrame && frame < a3.endFrame && <Ep3Act3QuadkeyTiers />}
      {frame >= a4.startFrame && frame < a4.endFrame && <Ep3Act4StealthZeroize />}
      {frame >= a5.startFrame && frame <= a5.endFrame && <Ep3Act5DualOutputBridge />}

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
