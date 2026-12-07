import React from 'react';
import { Img, staticFile, useCurrentFrame } from 'remotion';
import { clamp01, formatClock, pulse1Hz } from '../../components/BeatHelpers';
import { COLORS, FONTS, WIDE_ZONE } from './Tokens16x9';

interface WidescreenChromeProps {
  episodeLabel: string;
  architectVersion: string;
  totalLabel: string;
  actLabels: string[];
  sceneIndex: number;
  layerTag: string;
  title: string;
  accent: string;
  sceneStartFrame: number;
  sceneDurationFrames: number;
}

export const WidescreenChrome: React.FC<WidescreenChromeProps> = ({
  episodeLabel,
  architectVersion,
  totalLabel,
  actLabels,
  sceneIndex,
  layerTag,
  title,
  accent,
  sceneStartFrame,
  sceneDurationFrames,
}) => {
  const frame = useCurrentFrame();
  const hb = pulse1Hz(frame);
  const actProgress = clamp01(
    (frame - sceneStartFrame) / Math.max(1, sceneDurationFrames),
  );
  const titleIn = clamp01((frame - sceneStartFrame) / 14);

  return (
    <div
      style={{
        position: 'absolute',
        top: WIDE_ZONE.top,
        left: WIDE_ZONE.left,
        width: WIDE_ZONE.contentWidth,
        height: WIDE_ZONE.headerHeight,
        zIndex: 20,
        pointerEvents: 'none',
        display: 'flex',
        flexDirection: 'column',
        justifyContent: 'space-between',
      }}
    >
      {/* Top Row: Episode Badge + 5-Act Progress Bar + Live 1Hz Telemetry */}
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: 22,
        }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 10,
            padding: '6px 16px',
            borderRadius: 999,
            background: `${accent}18`,
            border: `1.5px solid ${accent}66`,
            whiteSpace: 'nowrap',
          }}
        >
          <Img
            src={staticFile('brand/p4_espejo.svg')}
            alt="DigitalTerraKey"
            style={{ width: 24, height: 24, display: 'block' }}
          />
          <div
            style={{
              width: 10,
              height: 10,
              borderRadius: '50%',
              background: accent,
              boxShadow: `0 0 ${6 + hb * 14}px ${accent}`,
              transform: `scale(${0.86 + hb * 0.36})`,
            }}
          />
          <span
            style={{
              fontFamily: FONTS.mono,
              fontSize: 16,
              fontWeight: 800,
              letterSpacing: 1.2,
              color: accent,
            }}
          >
            {episodeLabel}
          </span>
        </div>

        {/* 5-Act Horizontal Progress Bar */}
        <div style={{ display: 'flex', gap: 10, flex: 1 }}>
          {actLabels.map((lbl, idx) => {
            const isDone = idx < sceneIndex;
            const isCurrent = idx === sceneIndex;
            const pct = isDone ? 100 : isCurrent ? actProgress * 100 : 0;
            return (
              <div key={lbl} style={{ flex: 1 }}>
                <div
                  style={{
                    fontFamily: FONTS.mono,
                    fontSize: 13,
                    fontWeight: 700,
                    letterSpacing: 1,
                    color: isCurrent
                      ? accent
                      : isDone
                        ? COLORS.textSecondary
                        : COLORS.textMuted,
                    marginBottom: 4,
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
                      width: `${pct}%`,
                      height: '100%',
                      borderRadius: 4,
                      background: isCurrent ? accent : COLORS.layerPhysical,
                    }}
                  />
                </div>
              </div>
            );
          })}
        </div>

        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 12,
            fontFamily: FONTS.mono,
            fontSize: 16,
            color: COLORS.textSecondary,
            whiteSpace: 'nowrap',
          }}
        >
          <span style={{ color: COLORS.layerMatrix, fontWeight: 800 }}>
            1.0 Hz
          </span>
          <span>|</span>
          <span>{architectVersion}</span>
          <span>|</span>
          <span style={{ color: COLORS.textPrimary, fontWeight: 800 }}>
            {formatClock(frame)} / {totalLabel}
          </span>
        </div>
      </div>

      {/* Bottom Row of Header: Layer Tag + Act Title */}
      <div
        style={{
          display: 'flex',
          alignItems: 'baseline',
          gap: 18,
          opacity: titleIn,
          transform: `translateY(${(1 - titleIn) * 8}px)`,
        }}
      >
        <span
          style={{
            fontFamily: FONTS.mono,
            fontSize: 17,
            fontWeight: 800,
            letterSpacing: 1.4,
            color: accent,
          }}
        >
          {layerTag}
        </span>
        <span style={{ color: COLORS.textMuted, fontSize: 22 }}>—</span>
        <span
          style={{
            fontFamily: FONTS.display,
            fontSize: 34,
            fontWeight: 800,
            letterSpacing: -0.6,
            color: COLORS.textPrimary,
          }}
        >
          {title}
        </span>
      </div>
    </div>
  );
};
