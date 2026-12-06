import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  COLORS,
  FONTS,
  VIDEO_HEIGHT,
  VIDEO_WIDTH,
  type TransitionKind,
} from '../tokens';
import { clamp01, easeInOutCubic } from './BeatHelpers';

interface SceneTransitionProps {
  kind: TransitionKind;
  boundaryFrame: number;
}

const HALF_WINDOW = 14;

export const SceneTransition: React.FC<SceneTransitionProps> = ({
  kind,
  boundaryFrame,
}) => {
  const frame = useCurrentFrame();
  if (kind === 'none') return null;

  const dist = frame - boundaryFrame;
  if (Math.abs(dist) > HALF_WINDOW) return null;

  const u = (dist + HALF_WINDOW) / (HALF_WINDOW * 2); // 0..1 across boundary
  const intensity = Math.sin(Math.PI * u); // peaks at 1.0 right on boundary
  const eased = easeInOutCubic(u);

  if (kind === 'orbital-drop') {
    // Vertical orbital descent lines accelerating downward into ocean horizon
    return (
      <AbsoluteFill style={{ pointerEvents: 'none', zIndex: 40 }}>
        <svg width={VIDEO_WIDTH} height={VIDEO_HEIGHT}>
          <rect
            width={VIDEO_WIDTH}
            height={VIDEO_HEIGHT}
            fill={COLORS.bgAbyss}
            opacity={intensity * 0.58}
          />
          {Array.from({ length: 18 }, (_, i) => {
            const x = 60 + i * 56;
            const y = -300 + eased * 2400 + (i % 4) * 140;
            return (
              <line
                key={i}
                x1={x}
                y1={y}
                x2={x}
                y2={y + 260}
                stroke={COLORS.layerPhysical}
                strokeWidth={2.5}
                opacity={intensity * 0.72}
              />
            );
          })}
          <line
            x1={0}
            y1={eased * VIDEO_HEIGHT}
            x2={VIDEO_WIDTH}
            y2={eased * VIDEO_HEIGHT}
            stroke={COLORS.layerPhysical}
            strokeWidth={5}
            opacity={intensity * 0.9}
          />
        </svg>
      </AbsoluteFill>
    );
  }

  if (kind === 'lighthouse-sweep') {
    // Sweeping golden-emerald lighthouse beam rising upward turning water into data
    const sweepY = VIDEO_HEIGHT - eased * (VIDEO_HEIGHT + 300);
    return (
      <AbsoluteFill style={{ pointerEvents: 'none', zIndex: 40 }}>
        <div
          style={{
            position: 'absolute',
            left: 0,
            right: 0,
            top: sweepY,
            height: 260,
            background: `linear-gradient(180deg, transparent 0%, ${COLORS.layerCommerce}44 35%, ${COLORS.layerMatrix}88 50%, ${COLORS.layerPhysical}44 65%, transparent 100%)`,
            opacity: intensity,
          }}
        />
      </AbsoluteFill>
    );
  }

  if (kind === 'twochar-funnel') {
    // 2-char hex fragments converging magnetically to center reactor
    const pairs = ['7f', '0a', '9c', '4e', '2b', '8d', '1f', '6a', '3c', '5e', '9a', '0f'];
    return (
      <AbsoluteFill style={{ pointerEvents: 'none', zIndex: 40 }}>
        <svg width={VIDEO_WIDTH} height={VIDEO_HEIGHT}>
          <rect
            width={VIDEO_WIDTH}
            height={VIDEO_HEIGHT}
            fill={COLORS.bgAbyss}
            opacity={intensity * 0.62}
          />
          {pairs.map((p, i) => {
            const angle = (i / pairs.length) * Math.PI * 2 + eased * 1.4;
            const radius = (1 - eased) * 560 + 20;
            const x = 510 + Math.cos(angle) * radius;
            const y = 840 + Math.sin(angle) * radius;
            return (
              <text
                key={p + i}
                x={x}
                y={y}
                textAnchor="middle"
                fill={COLORS.layerMatrix}
                fontFamily={FONTS.mono}
                fontSize={36}
                fontWeight={800}
                opacity={intensity}
              >
                {p}
              </text>
            );
          })}
          <circle
            cx={510}
            cy={840}
            r={30 + intensity * 120}
            fill="none"
            stroke={COLORS.layerMatrix}
            strokeWidth={4}
            opacity={intensity * 0.85}
          />
        </svg>
      </AbsoluteFill>
    );
  }

  if (kind === 'submarine-dive') {
    // Deep sonar rings & rising bubbles penetrating ocean surface into Matrix depths
    return (
      <AbsoluteFill style={{ pointerEvents: 'none', zIndex: 40 }}>
        <svg width={VIDEO_WIDTH} height={VIDEO_HEIGHT}>
          <rect
            width={VIDEO_WIDTH}
            height={VIDEO_HEIGHT}
            fill="#011216"
            opacity={intensity * 0.68}
          />
          {[0, 1, 2, 3].map((k) => {
            const r = clamp01(eased * 1.3 - k * 0.16) * 720;
            return (
              <circle
                key={k}
                cx={510}
                cy={840}
                r={r}
                fill="none"
                stroke={k % 2 === 0 ? COLORS.layerMatrix : COLORS.layerPhysical}
                strokeWidth={4}
                opacity={intensity * (1 - k * 0.2)}
              />
            );
          })}
          {Array.from({ length: 16 }, (_, i) => {
            const bx = 120 + (i * 58) % 860;
            const by = 1750 - eased * 1550 - (i % 5) * 90;
            return (
              <circle
                key={`b-${i}`}
                cx={bx}
                cy={by}
                r={6 + (i % 4) * 4}
                fill="none"
                stroke={COLORS.layerBioTeal}
                strokeWidth={2}
                opacity={intensity * 0.8}
              />
            );
          })}
        </svg>
      </AbsoluteFill>
    );
  }

  // block-ascent
  return (
    <AbsoluteFill style={{ pointerEvents: 'none', zIndex: 40 }}>
      <svg width={VIDEO_WIDTH} height={VIDEO_HEIGHT}>
        <rect
          width={VIDEO_WIDTH}
          height={VIDEO_HEIGHT}
          fill={COLORS.bgAbyss}
          opacity={intensity * 0.55}
        />
        {Array.from({ length: 8 }, (_, i) => {
          const y = 1600 - eased * 1300 - i * 110;
          return (
            <rect
              key={i}
              x={210 + (i % 2) * 320}
              y={y}
              width={260}
              height={46}
              rx={10}
              fill="none"
              stroke={COLORS.layerCommerce}
              strokeWidth={3}
              opacity={intensity * 0.85}
            />
          );
        })}
      </svg>
    </AbsoluteFill>
  );
};
