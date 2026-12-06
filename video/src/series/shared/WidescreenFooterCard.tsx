import React from 'react';
import { clamp01, easeOutCubic } from '../../components/BeatHelpers';
import { COLORS, FONTS, WIDE_ZONE } from './Tokens16x9';

interface WidescreenFooterCardProps {
  label: string;
  value: string;
  accent: string;
  beatProgress: number;
  beatLocalFrame: number;
}

export const WidescreenFooterCard: React.FC<WidescreenFooterCardProps> = ({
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
        top: WIDE_ZONE.footerTop,
        left: WIDE_ZONE.left,
        width: WIDE_ZONE.contentWidth,
        height: WIDE_ZONE.footerHeight,
        zIndex: 20,
        borderRadius: 20,
        background: COLORS.surfaceGlass,
        border: `1.5px solid ${accent}48`,
        boxShadow: '0 14px 36px rgba(0, 0, 0, 0.5)',
        overflow: 'hidden',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        padding: '0 34px 4px 38px',
        boxSizing: 'border-box',
        opacity: 0.4 + enter * 0.6,
        transform: `translateY(${(1 - enter) * 10}px)`,
      }}
    >
      <div
        style={{
          position: 'absolute',
          left: 0,
          top: 0,
          bottom: 0,
          width: 8,
          background: accent,
          boxShadow: `0 0 18px ${accent}`,
        }}
      />

      <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
        <div
          style={{
            fontFamily: FONTS.mono,
            fontSize: 16,
            fontWeight: 800,
            letterSpacing: 1.6,
            color: accent,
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
            color: COLORS.textPrimary,
            letterSpacing: -0.2,
          }}
        >
          {value}
        </div>
      </div>

      <div
        style={{
          fontFamily: FONTS.mono,
          fontSize: 16,
          fontWeight: 800,
          color: COLORS.textSecondary,
          padding: '8px 18px',
          borderRadius: 999,
          border: `1px solid ${accent}44`,
          background: `${accent}12`,
          whiteSpace: 'nowrap',
        }}
      >
        digitalterrakey.com · $DTK
      </div>

      <div
        style={{
          position: 'absolute',
          left: 8,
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
