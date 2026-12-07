import React from 'react';
import { AbsoluteFill, Audio, staticFile, useCurrentFrame } from 'remotion';
import { COLORS } from '../shared/Tokens16x9';
import { WidescreenTransition } from '../shared/WidescreenTransition';
import { Ep4Act1SurfaceDepths } from './scenes/Ep4Act1SurfaceDepths';
import { Ep4Act2FirstPerson } from './scenes/Ep4Act2FirstPerson';
import { Ep4Act3MercaditosSurveys } from './scenes/Ep4Act3MercaditosSurveys';
import { Ep4Act4DaaSEconomy } from './scenes/Ep4Act4DaaSEconomy';
import { Ep4Act5OpenSourceFinale } from './scenes/Ep4Act5OpenSourceFinale';
import { TIMELINE } from './timeline.generated';

export const Episode04Video: React.FC = () => {
  const frame = useCurrentFrame();
  const [a1, a2, a3, a4, a5] = TIMELINE.scenes;

  return (
    <AbsoluteFill style={{ backgroundColor: COLORS.bgAbyss }}>
      <Audio src={staticFile('audio/ep04/master_audio.wav')} />

      {frame >= a1.startFrame && frame < a1.endFrame && <Ep4Act1SurfaceDepths />}
      {frame >= a2.startFrame && frame < a2.endFrame && <Ep4Act2FirstPerson />}
      {frame >= a3.startFrame && frame < a3.endFrame && <Ep4Act3MercaditosSurveys />}
      {frame >= a4.startFrame && frame < a4.endFrame && <Ep4Act4DaaSEconomy />}
      {frame >= a5.startFrame && frame <= a5.endFrame && <Ep4Act5OpenSourceFinale />}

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
