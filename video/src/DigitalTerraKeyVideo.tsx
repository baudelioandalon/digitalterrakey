import React from 'react';
import { AbsoluteFill, Audio, staticFile, useCurrentFrame } from 'remotion';
import { SceneTransition } from './components/SceneTransition';
import { Scene01Context } from './scenes/Scene01Context';
import { Scene02PhysicalLayer } from './scenes/Scene02PhysicalLayer';
import { Scene03DigitalLayer } from './scenes/Scene03DigitalLayer';
import { Scene04CoreLayer } from './scenes/Scene04CoreLayer';
import { Scene05ProductsDepths } from './scenes/Scene05ProductsDepths';
import { Scene06CryptoClosing } from './scenes/Scene06CryptoClosing';
import { TIMELINE } from './timeline.generated';
import { COLORS } from './tokens';

export const DigitalTerraKeyVideo: React.FC = () => {
  const frame = useCurrentFrame();
  const [s1, s2, s3, s4, s5, s6] = TIMELINE.scenes;

  return (
    <AbsoluteFill style={{ backgroundColor: COLORS.bgAbyss }}>
      {/* Mastered Voice (DTK-Narrator-Clone) + Ambient-Tech Oceanic Music + Beat SFX */}
      <Audio src={staticFile('audio/master_audio.wav')} />

      {/* Linear Layer-by-Layer Scenes */}
      {frame >= s1.startFrame && frame < s1.endFrame && <Scene01Context />}
      {frame >= s2.startFrame && frame < s2.endFrame && <Scene02PhysicalLayer />}
      {frame >= s3.startFrame && frame < s3.endFrame && <Scene03DigitalLayer />}
      {frame >= s4.startFrame && frame < s4.endFrame && <Scene04CoreLayer />}
      {frame >= s5.startFrame && frame < s5.endFrame && <Scene05ProductsDepths />}
      {frame >= s6.startFrame && frame <= s6.endFrame && <Scene06CryptoClosing />}

      {/* Continuous Spatial Transitions Between Every Scene */}
      {TIMELINE.scenes.slice(0, -1).map((sc) => (
        <SceneTransition
          key={sc.id}
          kind={sc.transitionOut}
          boundaryFrame={sc.endFrame}
        />
      ))}
    </AbsoluteFill>
  );
};
