import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import { clamp01, easeInOutCubic } from '../../components/BeatHelpers';
import type { TransitionKind } from '../../tokens';
import { COLORS, FONTS, WIDE_HEIGHT, WIDE_WIDTH } from './Tokens16x9';

interface WidescreenTransitionProps {
  kind: TransitionKind;
  boundaryFrame: number;
}

const HALF_WINDOW = 15;

export const WidescreenTransition: React.FC<WidescreenTransitionProps> = ({
  kind,
  boundaryFrame,
}) => {
  const frame = useCurrentFrame();
  if (kind === 'none') return null;

  const dist = frame - boundaryFrame;
  if (Math.abs(dist) > HALF_WINDOW) return null;

  const u = (dist + HALF_WINDOW) / (HALF_WINDOW * 2);
  const intensity = Math.sin(Math.PI * u);
  const eased = easeInOutCubic(u);

  if (kind === 'orbital-drop') {
    return (
      <AbsoluteFill style={{ pointerEvents: 'none', zIndex: 40 }}>
        <svg width={WIDE_WIDTH} height={WIDE_HEIGHT}>
          <rect
            width={WIDE_WIDTH}
            height={WIDE_HEIGHT}
            fill={COLORS.bgAbyss}
            opacity={intensity * 0.56}
          />
          {Array.from({ length: 24 }, (_, i) => {
            const x = 60 + i * 78;
            const y = -280 + eased * 1560 + (i % 4) * 90;
            return (
              <line
                key={i}
                x1={x}
                y1={y}
                x2={x}
                y2={y + 220}
                stroke={COLORS.layerPhysical}
                strokeWidth={2.5}
                opacity={intensity * 0.72}
              />
            );
          })}
          <line
            x1={0}
            y1={eased * WIDE_HEIGHT}
            x2={WIDE_WIDTH}
            y2={eased * WIDE_HEIGHT}
            stroke={COLORS.layerPhysical}
            strokeWidth={5}
            opacity={intensity * 0.9}
          />
        </svg>
      </AbsoluteFill>
    );
  }

  if (kind === 'lighthouse-sweep') {
    const sweepX = -320 + eased * (WIDE_WIDTH + 640);
    return (
      <AbsoluteFill style={{ pointerEvents: 'none', zIndex: 40 }}>
        <div
          style={{
            position: 'absolute',
            top: 0,
            bottom: 0,
            left: sweepX,
            width: 340,
            background: `linear-gradient(90deg, transparent 0%, ${COLORS.layerCommerce}44 35%, ${COLORS.layerPhysical}88 55%, transparent 100%)`,
            opacity: intensity,
          }}
        />
      </AbsoluteFill>
    );
  }

  if (kind === 'twochar-funnel') {
    const pairs = ['7f', '0a', '9c', '4e', '2b', '8d', '1f', '6a', '3c', '5e'];
    return (
      <AbsoluteFill style={{ pointerEvents: 'none', zIndex: 40 }}>
        <svg width={WIDE_WIDTH} height={WIDE_HEIGHT}>
          <rect
            width={WIDE_WIDTH}
            height={WIDE_HEIGHT}
            fill={COLORS.bgAbyss}
            opacity={intensity * 0.6}
          />
          {pairs.map((p, i) => {
            const angle = (i / pairs.length) * Math.PI * 2 + eased * 1.4;
            const radius = (1 - eased) * 580 + 30;
            return (
              <text
                key={p + i}
                x={960 + Math.cos(angle) * radius}
                y={540 + Math.sin(angle) * radius * 0.65}
                textAnchor="middle"
                fill={COLORS.layerCommerce}
                fontFamily={FONTS.mono}
                fontSize={36}
                fontWeight={900}
                opacity={intensity}
              >
                {p}
              </text>
            );
          })}
        </svg>
      </AbsoluteFill>
    );
  }

  // submarine-dive / default sonar transition
  return (
    <AbsoluteFill style={{ pointerEvents: 'none', zIndex: 40 }}>
      <svg width={WIDE_WIDTH} height={WIDE_HEIGHT}>
        <rect
          width={WIDE_WIDTH}
          height={WIDE_HEIGHT}
          fill="#02101A"
          opacity={intensity * 0.65}
        />
        {[0, 1, 2, 3].map((k) => {
          const r = clamp01(eased * 1.3 - k * 0.16) * 860;
          return (
            <circle
              key={k}
              cx={960}
              cy={540}
              r={r}
              fill="none"
              stroke={k % 2 === 0 ? COLORS.layerBio : COLORS.layerBioTeal}
              strokeWidth={4}
              opacity={intensity * (1 - k * 0.2)}
            />
          );
        })}
      </svg>
    </AbsoluteFill>
  );
};
