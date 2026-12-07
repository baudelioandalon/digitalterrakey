import React from 'react';
import { Img, staticFile, useCurrentFrame } from 'remotion';
import { TIMELINE } from '../timeline.generated';
import { COLORS, FONTS, SAFE_ZONE } from '../tokens';
import { clamp01, formatClock, pulse1Hz } from './BeatHelpers';

interface LayerChromeProps {
  sceneIndex: number;
  layerTag: string;
  title: string;
  accent: string;
  sceneStartFrame: number;
  sceneDurationFrames: number;
}

const STEP_LABELS = ['INTRO', 'CAPA 1', 'CAPA 2', 'CAPA 3', 'CAPA 4', '$DTK'];

export const LayerChrome: React.FC<LayerChromeProps> = ({
  sceneIndex,
  layerTag,
  title,
  accent,
  sceneStartFrame,
  sceneDurationFrames,
}) => {
  const frame = useCurrentFrame();
  const hb = pulse1Hz(frame);
  const sceneProgress = clamp01((frame - sceneStartFrame) / Math.max(1, sceneDurationFrames));
  const localIn = clamp01((frame - sceneStartFrame) / 14);

  return (
    <div
      style={{
        position: 'absolute',
        top: SAFE_ZONE.top,
        left: SAFE_ZONE.left,
        width: SAFE_ZONE.contentWidth,
        zIndex: 20,
        pointerEvents: 'none',
      }}
    >
      {/* 6-step linear layer bar */}
      <div
        style={{
          display: 'flex',
          gap: 8,
          marginBottom: 14,
          alignItems: 'center',
        }}
      >
        {STEP_LABELS.map((lbl, idx) => {
          const isDone = idx < sceneIndex;
          const isCurrent = idx === sceneIndex;
          const fillPct = isDone ? 100 : isCurrent ? sceneProgress * 100 : 0;
          return (
            <div key={lbl} style={{ flex: 1 }}>
              <div
                style={{
                  fontFamily: FONTS.mono,
                  fontSize: 15,
                  fontWeight: 700,
                  letterSpacing: 1,
                  color: isCurrent
                    ? accent
                    : isDone
                      ? COLORS.textSecondary
                      : COLORS.textMuted,
                  marginBottom: 5,
                  textAlign: 'center',
                }}
              >
                {lbl}
              </div>
              <div
                style={{
                  height: 5,
                  borderRadius: 4,
                  background: 'rgba(158, 197, 220, 0.16)',
                  overflow: 'hidden',
                }}
              >
                <div
                  style={{
                    width: `${fillPct}%`,
                    height: '100%',
                    borderRadius: 4,
                    background: isCurrent ? accent : COLORS.layerPhysical,
                    boxShadow: isCurrent ? `0 0 10px ${accent}` : undefined,
                  }}
                />
              </div>
            </div>
          );
        })}
      </div>

      {/* Telemetry status line */}
      <div
        style={{
          display: 'flex',
          justifyContent: 'space-between',
          alignItems: 'center',
          marginBottom: 8,
        }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 10,
            padding: '5px 12px',
            borderRadius: 999,
            background: `${accent}18`,
            border: `1px solid ${accent}55`,
          }}
        >
          <Img
            src={staticFile('brand/p4_espejo.svg')}
            alt="DigitalTerraKey"
            style={{ width: 22, height: 22, display: 'block' }}
          />
          <div
            style={{
              width: 10,
              height: 10,
              borderRadius: '50%',
              background: accent,
              boxShadow: `0 0 ${6 + hb * 14}px ${accent}`,
              transform: `scale(${0.88 + hb * 0.35})`,
            }}
          />
          <span
            style={{
              fontFamily: FONTS.mono,
              fontSize: 17,
              fontWeight: 700,
              letterSpacing: 1.2,
              color: accent,
            }}
          >
            {layerTag}
          </span>
        </div>

        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 12,
            fontFamily: FONTS.mono,
            fontSize: 17,
            color: COLORS.textSecondary,
          }}
        >
          <span style={{ color: COLORS.layerMatrix, fontWeight: 700 }}>
            1.0 Hz
          </span>
          <span>|</span>
          <span>{TIMELINE.architectVersion}</span>
          <span>|</span>
          <span style={{ color: COLORS.textPrimary, fontWeight: 700 }}>
            {formatClock(frame)}
          </span>
        </div>
      </div>

      {/* Scene Title */}
      <div
        style={{
          fontFamily: FONTS.display,
          fontSize: 39,
          fontWeight: 800,
          lineHeight: 1.12,
          color: COLORS.textPrimary,
          letterSpacing: -0.6,
          opacity: localIn,
          transform: `translateY(${(1 - localIn) * 10}px)`,
          textShadow: '0 4px 24px rgba(0, 0, 0, 0.7)',
        }}
      >
        {title}
      </div>
    </div>
  );
};
