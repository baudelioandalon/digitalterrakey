import React, { useMemo } from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import { COLORS, VIDEO_HEIGHT, VIDEO_WIDTH } from '../tokens';
import { seededRand } from './BeatHelpers';

interface AbyssBackgroundProps {
  depth: number; // 0 = orbit, 0.25 = surface, 0.65 = core, 0.9 = Matrix depths
  accent: string;
}

export const AbyssBackground: React.FC<AbyssBackgroundProps> = ({
  depth,
  accent,
}) => {
  const frame = useCurrentFrame();

  const motes = useMemo(() => {
    const rng = seededRand(42077);
    return Array.from({ length: 44 }, (_, i) => ({
      id: i,
      x: rng() * VIDEO_WIDTH,
      y: rng() * VIDEO_HEIGHT,
      r: 1.4 + rng() * 3.2,
      speed: 0.35 + rng() * 0.95,
      drift: (rng() - 0.5) * 28,
      phase: rng() * Math.PI * 2,
      opacity: 0.14 + rng() * 0.42,
    }));
  }, []);

  const topHex = depth > 0.7 ? '#010D11' : depth > 0.4 ? '#02121E' : '#030B1A';
  const midHex = depth > 0.7 ? '#021C22' : depth > 0.4 ? '#041E2F' : '#051A30';
  const botHex = COLORS.bgAbyss;

  const gridShift = (frame * 0.35) % 80;
  const glowY = 520 + Math.sin(frame * 0.015) * 90;

  return (
    <AbsoluteFill
      style={{
        background: `linear-gradient(180deg, ${topHex} 0%, ${midHex} 52%, ${botHex} 100%)`,
        overflow: 'hidden',
      }}
    >
      {/* Ambient radial depth halo */}
      <div
        style={{
          position: 'absolute',
          left: -140,
          top: glowY - 400,
          width: 1360,
          height: 1100,
          borderRadius: '50%',
          background: `radial-gradient(circle, ${accent}18 0%, ${accent}06 42%, transparent 72%)`,
          pointerEvents: 'none',
        }}
      />

      {/* Geodesic sonar grid + subtle underwater light shafts */}
      <svg
        width={VIDEO_WIDTH}
        height={VIDEO_HEIGHT}
        style={{ position: 'absolute', inset: 0, opacity: 0.9 }}
      >
        <defs>
          <linearGradient id="causticRay" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor={accent} stopOpacity="0.11" />
            <stop offset="100%" stopColor={accent} stopOpacity="0" />
          </linearGradient>
        </defs>

        {/* Subtle caustic shafts */}
        {[0, 1, 2].map((idx) => {
          const baseX = 180 + idx * 320 + Math.sin(frame * 0.012 + idx * 1.9) * 45;
          return (
            <polygon
              key={idx}
              points={`${baseX - 45},0 ${baseX + 65},0 ${baseX + 190},1120 ${baseX - 160},1120`}
              fill="url(#causticRay)"
              opacity={0.45 - depth * 0.15}
            />
          );
        })}

        {/* Geodesic grid */}
        {Array.from({ length: 14 }, (_, i) => {
          const x = i * 80;
          return (
            <line
              key={`v-${i}`}
              x1={x}
              y1={0}
              x2={x}
              y2={VIDEO_HEIGHT}
              stroke={COLORS.gridLine}
              strokeWidth={1}
            />
          );
        })}
        {Array.from({ length: 26 }, (_, i) => {
          const y = i * 80 + gridShift;
          return (
            <line
              key={`h-${i}`}
              x1={0}
              y1={y}
              x2={VIDEO_WIDTH}
              y2={y}
              stroke={COLORS.gridLine}
              strokeWidth={1}
            />
          );
        })}

        {/* Concentric sonar rings centered in stage */}
        {[240, 410, 580].map((r, i) => (
          <circle
            key={`s-${i}`}
            cx={510}
            cy={840}
            r={r}
            fill="none"
            stroke={`${accent}14`}
            strokeWidth={1.2}
            strokeDasharray={i === 1 ? '6 10' : undefined}
          />
        ))}

        {/* Bioluminescent drifting motes */}
        {motes.map((m) => {
          const y =
            ((m.y - frame * m.speed) % VIDEO_HEIGHT + VIDEO_HEIGHT) % VIDEO_HEIGHT;
          const x = m.x + Math.sin(frame * 0.02 + m.phase) * m.drift;
          const twinkle = 0.65 + 0.35 * Math.sin(frame * 0.06 + m.phase);
          return (
            <circle
              key={m.id}
              cx={x}
              cy={y}
              r={m.r}
              fill={m.id % 3 === 0 ? accent : COLORS.layerPhysical}
              opacity={m.opacity * twinkle}
            />
          );
        })}
      </svg>
    </AbsoluteFill>
  );
};
