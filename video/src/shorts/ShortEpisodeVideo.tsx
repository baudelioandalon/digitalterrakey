import React from 'react';
import {
  AbsoluteFill,
  Audio,
  Img,
  staticFile,
  useCurrentFrame,
  type CalculateMetadataFunction,
} from 'remotion';
import { AbyssBackground } from '../components/AbyssBackground';
import {
  clamp01,
  formatClock,
  getActiveBeatForScene,
  pulse1Hz,
} from '../components/BeatHelpers';
import { SafeFooterCard } from '../components/SafeFooterCard';
import type { VideoTimeline } from '../timeline.generated';
import { COLORS, FONTS, SAFE_ZONE, VIDEO_FPS, VIDEO_HEIGHT, VIDEO_WIDTH } from '../tokens';
import type { ShortCompositionProps, ShortVisualMeta } from './ShortTypes';
import { ShortVisualStage } from './ShortVisualStage';

export const DEFAULT_SHORT_TIMELINE: VideoTimeline = {
  brand: 'DigitalTerraKey',
  ticker: '$DTK',
  domain: 'digitalterrakey.com',
  architectVersion: 'ARCHITECT:v1.0.0',
  voice: 'DTK-Narrator-Clone (Qwen3-TTS)',
  fps: VIDEO_FPS,
  totalFrames: 1350,
  totalSeconds: 45,
  totalSpeechSeconds: 41,
  scenes: [
    {
      id: 's01_scene',
      index: 0,
      layerTag: 'ACTO I · INICIO',
      title: '¿De dónde salen tus llaves privadas?',
      accent: COLORS.layerPhysical,
      depth: 0.1,
      transitionOut: 'none',
      beatIds: ['s01_b1'],
      startFrame: 0,
      endFrame: 1350,
      durationFrames: 1350,
      startSec: 0,
      endSec: 45,
    },
  ],
  beats: {
    s01_b1: {
      id: 's01_b1',
      sceneId: 's01_scene',
      text: 'Imagina que toda tu seguridad digital depende de un generador encerrado en silicio.',
      footerLabel: 'DIGITALTERRAKEY · SHORT 01/85',
      footerValue: 'Inicio: La paradoja del azar determinista',
      sfx: 'ocean_ping',
      audioDurationSec: 40,
      startSec: 0.5,
      endSec: 40.5,
      startFrame: 15,
      endFrame: 1215,
      durationFrames: 1200,
    },
  },
};

export const DEFAULT_SHORT_VISUAL: ShortVisualMeta = {
  shortId: 's01',
  number: 1,
  totalShorts: 85,
  actLabel: 'ACTO I · INICIO',
  title: '¿De dónde salen tus llaves privadas?',
  hookBadge: 'SHORTS 01/85 · INICIO',
  accent: COLORS.layerPhysical,
  depth: 0.1,
  visualKind: 'prng-trap',
  keyNodes: ['PRNG SILICIO', 'SEMILLA FIJA', 'OLA OCEÁNICA'],
  metricLabel: 'ENTROPÍA',
  metricValue: 'Silicio vs. Planeta',
  nextHint: 'Sigue: S02 · Cajas negras en la nube',
};

export const calculateShortMetadata: CalculateMetadataFunction<ShortCompositionProps> = ({
  props,
}) => {
  const tl = props.timeline ?? DEFAULT_SHORT_TIMELINE;
  return {
    durationInFrames: Math.max(60, tl.totalFrames),
    fps: tl.fps || VIDEO_FPS,
    width: VIDEO_WIDTH,
    height: VIDEO_HEIGHT,
  };
};

export const ShortEpisodeVideo: React.FC<ShortCompositionProps> = ({
  shortId,
  timeline = DEFAULT_SHORT_TIMELINE,
  visual = DEFAULT_SHORT_VISUAL,
}) => {
  const frame = useCurrentFrame();
  const hb = pulse1Hz(frame);
  const scene = timeline.scenes[0];
  const { beat, index: beatIndex, progress } = getActiveBeatForScene(
    frame,
    scene,
    timeline.beats,
  );
  const localFrame = Math.max(0, frame - beat.startFrame);
  const totalProgress = clamp01(frame / Math.max(1, timeline.totalFrames));
  const sid = visual.shortId || shortId || 's01';

  return (
    <AbsoluteFill style={{ backgroundColor: COLORS.bgAbyss }}>
      <Audio src={staticFile(`audio/shorts/${sid}/master_audio.wav`)} />
      <AbyssBackground depth={visual.depth} accent={visual.accent} />

      {/* Top Safe-Zone HUD with Official P4 Espejo Brand Emblem */}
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
        <div
          style={{
            height: 5,
            borderRadius: 4,
            background: 'rgba(158, 197, 220, 0.16)',
            overflow: 'hidden',
            marginBottom: 12,
          }}
        >
          <div
            style={{
              width: `${totalProgress * 100}%`,
              height: '100%',
              background: visual.accent,
              boxShadow: `0 0 12px ${visual.accent}`,
            }}
          />
        </div>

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
              padding: '6px 14px',
              borderRadius: 999,
              background: `${visual.accent}1A`,
              border: `1.5px solid ${visual.accent}66`,
            }}
          >
            <Img
              src={staticFile('brand/p4_espejo.svg')}
              alt="DigitalTerraKey"
              style={{ width: 24, height: 24, display: 'block' }}
            />
            <div
              style={{
                width: 9,
                height: 9,
                borderRadius: '50%',
                background: visual.accent,
                boxShadow: `0 0 ${6 + hb * 12}px ${visual.accent}`,
              }}
            />
            <span
              style={{
                fontFamily: FONTS.mono,
                fontSize: 16,
                fontWeight: 800,
                letterSpacing: 1.1,
                color: visual.accent,
              }}
            >
              {visual.hookBadge}
            </span>
          </div>

          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 10,
              fontFamily: FONTS.mono,
              fontSize: 16,
              color: COLORS.textSecondary,
            }}
          >
            <span style={{ color: COLORS.layerMatrix, fontWeight: 800 }}>1.0 Hz</span>
            <span>|</span>
            <span>{visual.actLabel}</span>
            <span>|</span>
            <span style={{ color: COLORS.textPrimary, fontWeight: 800 }}>
              {formatClock(frame)}
            </span>
          </div>
        </div>

        <div
          style={{
            fontFamily: FONTS.display,
            fontSize: 38,
            fontWeight: 900,
            lineHeight: 1.12,
            color: COLORS.textPrimary,
            letterSpacing: -0.6,
            textShadow: '0 4px 20px rgba(0, 0, 0, 0.72)',
          }}
        >
          {visual.title}
        </div>
      </div>

      {/* Stage Zone */}
      <div
        style={{
          position: 'absolute',
          left: SAFE_ZONE.left,
          top: SAFE_ZONE.stageTop,
          width: SAFE_ZONE.contentWidth,
          height: SAFE_ZONE.stageHeight,
          zIndex: 10,
        }}
      >
        <ShortVisualStage
          visual={visual}
          beat={beat}
          beatIndex={beatIndex}
          beatProgress={progress}
          beatLocalFrame={localFrame}
        />
      </div>

      <SafeFooterCard
        label={
          beat.footerValue.startsWith('Sigue:')
            ? beat.footerLabel
            : `${beat.footerLabel} · ${visual.nextHint}`
        }
        value={beat.footerValue}
        accent={visual.accent}
        beatProgress={progress}
        beatLocalFrame={localFrame}
      />
    </AbsoluteFill>
  );
};
