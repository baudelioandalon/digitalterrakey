import React, { useMemo } from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import { seededRand } from '../../components/BeatHelpers';
import { COLORS, WIDE_HEIGHT, WIDE_WIDTH } from './Tokens16x9';

interface WidescreenAbyssBackgroundProps {
  depth: number;
  accent: string;
}

export const WidescreenAbyssBackground: React.FC<
  WidescreenAbyssBackgroundProps
> = ({ depth, accent }) => {
  const frame = useCurrentFrame();

  const motes = useMemo(() => {
    const rng = seededRand(88014);
    return Array.from({ length: 64 }, (_, i) => ({
      id: i,
      x: rng() * WIDE_WIDTH,
      y: rng() * WIDE_HEIGHT,
      r: 1.4 + rng() * 3.0,
      speed: 0.35 + rng() * 0.9,
      drift: (rng() - 0.5) * 32,
      phase: rng() * Math.PI * 2,
      opacity: 0.14 + rng() * 0.36,
    }));
  }, []);

  const topHex = depth > 0.65 ? '#010D14' : depth > 0.35 ? '#021220' : '#030C1B';
  const midHex = depth > 0.65 ? '#021B26' : depth > 0.35 ? '#041E30' : '#051B32';
  const gridShift = (frame * 0.35) % 90;
  const glowX = 960 + Math.sin(frame * 0.012) * 180;

  return (
    <AbsoluteFill
      style={{
        background: `linear-gradient(180deg, ${topHex} 0%, ${midHex} 54%, ${COLORS.bgAbyss} 100%)`,
        overflow: 'hidden',
      }}
    >
      <div
        style={{
          position: 'absolute',
          left: glowX - 800,
          top: -160,
          width: 1600,
          height: 1100,
          borderRadius: '50%',
          background: `radial-gradient(circle, ${accent}17 0%, ${accent}06 44%, transparent 72%)`,
          pointerEvents: 'none',
        }}
      />

      <svg
        width={WIDE_WIDTH}
        height={WIDE_HEIGHT}
        style={{ position: 'absolute', inset: 0 }}
      >
        <defs>
          <linearGradient id="wideCaustic" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor={accent} stopOpacity="0.11" />
            <stop offset="100%" stopColor={accent} stopOpacity="0" />
          </linearGradient>
        </defs>

        {[0, 1, 2, 3, 4].map((idx) => {
          const bx = 240 + idx * 360 + Math.sin(frame * 0.01 + idx * 1.6) * 55;
          return (
            <polygon
              key={idx}
              points={`${bx - 55},0 ${bx + 75},0 ${bx + 210},760 ${bx - 180},760`}
              fill="url(#wideCaustic)"
              opacity={0.42 - depth * 0.14}
            />
          );
        })}

        {Array.from({ length: 22 }, (_, i) => (
          <line
            key={`v-${i}`}
            x1={i * 90}
            y1={0}
            x2={i * 90}
            y2={WIDE_HEIGHT}
            stroke={COLORS.gridLine}
            strokeWidth={1}
          />
        ))}
        {Array.from({ length: 13 }, (_, i) => (
          <line
            key={`h-${i}`}
            x1={0}
            y1={i * 90 + gridShift}
            x2={WIDE_WIDTH}
            y2={i * 90 + gridShift}
            stroke={COLORS.gridLine}
            strokeWidth={1}
          />
        ))}

        {[240, 440, 640].map((r, i) => (
          <circle
            key={`ring-${i}`}
            cx={960}
            cy={524}
            r={r}
            fill="none"
            stroke={`${accent}14`}
            strokeWidth={1.2}
            strokeDasharray={i === 1 ? '8 12' : undefined}
          />
        ))}

        {motes.map((m) => {
          const y =
            ((m.y - frame * m.speed) % WIDE_HEIGHT + WIDE_HEIGHT) % WIDE_HEIGHT;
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
