import React from 'react';
import { COLORS, FONTS, SAFE_ZONE } from '../tokens';
import { clamp01, easeOutCubic } from './BeatHelpers';

interface SafeFooterCardProps {
  label: string;
  value: string;
  accent: string;
  beatProgress: number;
  beatLocalFrame: number;
}

export const SafeFooterCard: React.FC<SafeFooterCardProps> = ({
  label,
  value,
  accent,
  beatProgress,
  beatLocalFrame,
}) => {
  const enter = easeOutCubic(clamp01(beatLocalFrame / 12));

  return (
    <div
      style={{
        position: 'absolute',
        top: SAFE_ZONE.footerTop,
        left: SAFE_ZONE.left,
        width: SAFE_ZONE.contentWidth,
        height: 184,
        zIndex: 20,
        borderRadius: 22,
        background: COLORS.surfaceGlass,
        border: `1.5px solid ${accent}48`,
        boxShadow: `0 16px 40px rgba(0, 0, 0, 0.55), inset 0 1px 0 rgba(255,255,255,0.08)`,
        overflow: 'hidden',
        display: 'flex',
        flexDirection: 'column',
        justifyContent: 'center',
        padding: '18px 26px 22px 30px',
        boxSizing: 'border-box',
        opacity: 0.35 + enter * 0.65,
        transform: `translateY(${(1 - enter) * 12}px)`,
      }}
    >
      {/* Left accent stripe */}
      <div
        style={{
          position: 'absolute',
          left: 0,
          top: 0,
          bottom: 0,
          width: 7,
          background: accent,
          boxShadow: `0 0 18px ${accent}`,
        }}
      />

      <div
        style={{
          fontFamily: FONTS.mono,
          fontSize: 18,
          fontWeight: 700,
          letterSpacing: 1.5,
          color: accent,
          marginBottom: 10,
          textTransform: 'uppercase',
        }}
      >
        {label}
      </div>

      <div
        style={{
          fontFamily: FONTS.body,
          fontSize: 27,
          fontWeight: 600,
          lineHeight: 1.28,
          color: COLORS.textPrimary,
          letterSpacing: -0.2,
        }}
      >
        {value}
      </div>

      {/* Beat progress bar */}
      <div
        style={{
          position: 'absolute',
          left: 7,
          right: 0,
          bottom: 0,
          height: 5,
          background: 'rgba(255, 255, 255, 0.08)',
        }}
      >
        <div
          style={{
            width: `${clamp01(beatProgress) * 100}%`,
            height: '100%',
            background: `linear-gradient(90deg, ${accent}88, ${accent})`,
          }}
        />
      </div>
    </div>
  );
};
