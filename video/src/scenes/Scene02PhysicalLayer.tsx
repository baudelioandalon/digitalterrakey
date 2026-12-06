import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import { AbyssBackground } from '../components/AbyssBackground';
import {
  clamp01,
  easeInOutCubic,
  easeOutCubic,
  getActiveBeatForScene,
  getBeatState,
  pulse1Hz,
  seededRand,
} from '../components/BeatHelpers';
import { LayerChrome } from '../components/LayerChrome';
import { SafeFooterCard } from '../components/SafeFooterCard';
import { TIMELINE } from '../timeline.generated';
import { COLORS, FONTS, SAFE_ZONE } from '../tokens';

const STAGE_W = SAFE_ZONE.contentWidth;
const STAGE_H = SAFE_ZONE.stageHeight;

const FishGlyph: React.FC<{
  x: number;
  y: number;
  scale?: number;
  color: string;
  opacity?: number;
  flip?: boolean;
  crown?: boolean;
  wagPhase?: number;
}> = ({
  x,
  y,
  scale = 1,
  color,
  opacity = 1,
  flip = false,
  crown = false,
  wagPhase = 0,
}) => {
  const tailWag = Math.sin(wagPhase) * 9;
  return (
    <g
      transform={`translate(${x}, ${y}) scale(${flip ? -scale : scale}, ${scale})`}
      opacity={opacity}
    >
      {/* Tail fin */}
      <path
        d={`M -44 0 L -78 ${-24 + tailWag} L -68 0 L -78 ${24 + tailWag} Z`}
        fill={color}
        opacity={0.78}
      />
      {/* Body */}
      <path
        d="M -46 0 C -30 -32, 24 -34, 58 0 C 24 34, -30 32, -46 0 Z"
        fill={`${color}33`}
        stroke={color}
        strokeWidth={3.2}
      />
      {/* Dorsal fin */}
      <path
        d="M -10 -26 Q 8 -46 24 -22"
        fill="none"
        stroke={color}
        strokeWidth={2.5}
      />
      {/* Glowing Eye */}
      <circle cx={34} cy={-5} r={5} fill="#FFFFFF" />
      <circle cx={35} cy={-5} r={2.2} fill={COLORS.bgAbyss} />
      {/* Master Crown */}
      {crown && (
        <path
          d="M -4 -36 L 4 -56 L 14 -42 L 24 -58 L 32 -36 Z"
          fill={COLORS.layerCommerce}
          stroke="#FFF3C4"
          strokeWidth={1.5}
        />
      )}
    </g>
  );
};

export const Scene02PhysicalLayer: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[1];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
  );
  const hb = pulse1Hz(frame);

  const bBuoys = getBeatState(frame, 's2_buoys');
  const bLight = getBeatState(frame, 's2_lighthouses');
  const bPriv = getBeatState(frame, 's2_fish_privacy');
  const bCons = getBeatState(frame, 's2_fish_consume');
  const bDeath = getBeatState(frame, 's2_pulse_death');
  const bPlay = getBeatState(frame, 's2_players');

  const currentId = activeBeat.id;

  const wavePath = (baseY: number, amp: number, freq: number, phaseShift: number) => {
    const pts: string[] = [];
    for (let x = 0; x <= STAGE_W; x += 16) {
      const y = baseY + Math.sin(x * freq + frame * 0.08 + phaseShift) * amp;
      pts.push(`${x},${y.toFixed(1)}`);
    }
    return `M 0 ${STAGE_H} L 0 ${baseY} L ${pts.join(' L ')} L ${STAGE_W} ${STAGE_H} Z`;
  };

  return (
    <AbsoluteFill>
      <AbyssBackground
        depth={currentId === 's2_pulse_death' ? 0.55 : scene.depth}
        accent={
          currentId.startsWith('s2_fish') || currentId === 's2_pulse_death'
            ? COLORS.layerBio
            : currentId === 's2_lighthouses'
              ? COLORS.layerCommerce
              : COLORS.layerPhysical
        }
      />

      <LayerChrome
        sceneIndex={scene.index}
        layerTag={scene.layerTag}
        title={scene.title}
        accent={
          currentId.startsWith('s2_fish') || currentId === 's2_pulse_death'
            ? COLORS.layerBio
            : currentId === 's2_lighthouses'
              ? COLORS.layerCommerce
              : COLORS.layerPhysical
        }
        sceneStartFrame={scene.startFrame}
        sceneDurationFrames={scene.durationFrames}
      />

      <div
        style={{
          position: 'absolute',
          left: SAFE_ZONE.left,
          top: SAFE_ZONE.stageTop,
          width: STAGE_W,
          height: STAGE_H,
          zIndex: 10,
        }}
      >
        {/* 2A: Real Physical Buoys (NOAA, Open-Meteo, USGS) -> BuoyRoot */}
        {currentId === 's2_buoys' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bBuoys.fadeIn }}
          >
            {(() => {
              const p = bBuoys.progress;
              const buoys = [
                {
                  name: 'NOAA NDBC',
                  metric: 'OLA 3.4m · 11s',
                  x: 175,
                  color: COLORS.layerPhysical,
                },
                {
                  name: 'OPEN-METEO',
                  metric: '1008 hPa · 24 kt',
                  x: 456,
                  color: COLORS.layerBioTeal,
                },
                {
                  name: 'USGS SEISMIC',
                  metric: 'M 2.8 · 14 km',
                  x: 737,
                  color: COLORS.layerCommerce,
                },
              ];

              return (
                <>
                  {/* Animated Ocean Cross-Section */}
                  <path
                    d={wavePath(430, 18, 0.011, 0)}
                    fill="rgba(0, 229, 255, 0.11)"
                    stroke={COLORS.layerPhysical}
                    strokeWidth={3}
                  />
                  <path
                    d={wavePath(462, 13, 0.015, 2.1)}
                    fill="rgba(0, 140, 210, 0.14)"
                    stroke={`${COLORS.layerPhysical}77`}
                    strokeWidth={2}
                  />

                  {buoys.map((b, i) => {
                    const y = 420 + Math.sin(b.x * 0.011 + frame * 0.08) * 18;
                    const tilt = Math.cos(b.x * 0.011 + frame * 0.08) * 10;
                    const packetY = y + 60 + ((frame * 5 + i * 110) % 340);
                    return (
                      <g key={b.name}>
                        {/* Telemetry stream down to BuoyRoot */}
                        <line
                          x1={b.x}
                          y1={y + 36}
                          x2={STAGE_W / 2}
                          y2={860}
                          stroke={b.color}
                          strokeWidth={2.5}
                          strokeDasharray="6 8"
                          opacity={0.65}
                        />
                        <circle
                          cx={b.x + ((STAGE_W / 2 - b.x) * ((packetY - y) / 440))}
                          cy={Math.min(850, packetY)}
                          r={7}
                          fill={b.color}
                        />

                        {/* Buoy Body */}
                        <g transform={`translate(${b.x}, ${y}) rotate(${tilt})`}>
                          <line x1={0} y1={-84} x2={0} y2={-18} stroke={b.color} strokeWidth={4} />
                          <circle cx={0} cy={-88} r={9 + hb * 5} fill={b.color} opacity={0.9} />
                          <path
                            d="M -32 0 L -22 -24 L 22 -24 L 32 0 Z"
                            fill={b.color}
                            stroke="#FFFFFF"
                            strokeWidth={2}
                          />
                          <rect x={-26} y={0} width={52} height={14} rx={6} fill="#041524" stroke={b.color} strokeWidth={2} />
                        </g>

                        {/* Metric Tag above Buoy */}
                        <rect
                          x={b.x - 118}
                          y={165 + (i % 2) * 56}
                          width={236}
                          height={84}
                          rx={16}
                          fill="rgba(4, 20, 38, 0.92)"
                          stroke={b.color}
                          strokeWidth={2}
                        />
                        <text
                          x={b.x}
                          y={198 + (i % 2) * 56}
                          textAnchor="middle"
                          fontFamily={FONTS.mono}
                          fontSize={18}
                          fontWeight={800}
                          fill={b.color}
                        >
                          {b.name}
                        </text>
                        <text
                          x={b.x}
                          y={230 + (i % 2) * 56}
                          textAnchor="middle"
                          fontFamily={FONTS.mono}
                          fontSize={18}
                          fill={COLORS.textPrimary}
                        >
                          {b.metric}
                        </text>
                      </g>
                    );
                  })}

                  {/* Central BuoyRoot Anchor Box */}
                  <g opacity={easeOutCubic(clamp01(p * 2.2))}>
                    <rect
                      x={136}
                      y={848}
                      width={640}
                      height={156}
                      rx={24}
                      fill="rgba(4, 18, 34, 0.94)"
                      stroke={COLORS.layerMatrix}
                      strokeWidth={3}
                    />
                    <text
                      x={STAGE_W / 2}
                      y={898}
                      textAnchor="middle"
                      fontFamily={FONTS.mono}
                      fontSize={22}
                      fontWeight={800}
                      fill={COLORS.layerMatrix}
                    >
                      BUOY_ROOT · RAÍZ FÍSICA INCONTROLABLE
                    </text>
                    <text
                      x={STAGE_W / 2}
                      y={940}
                      textAnchor="middle"
                      fontFamily={FONTS.mono}
                      fontSize={21}
                      fill={COLORS.textPrimary}
                    >
                      BLAKE3(buoy_id || observed_at || raw_telemetry)
                    </text>
                    <text
                      x={STAGE_W / 2}
                      y={978}
                      textAnchor="middle"
                      fontFamily={FONTS.mono}
                      fontSize={19}
                      fill={COLORS.layerPhysical}
                    >
                      0x9e4b71a2...c803f4d1  ·  ACTUALIZADO EN VIVO
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 2B: Coastal Lighthouses UN/LOCODE + AIS Vessels + Hashed Customs */}
        {currentId === 's2_lighthouses' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bLight.fadeIn }}
          >
            {(() => {
              const p = bLight.progress;
              const beamAngle = Math.sin(frame * 0.055) * 18;
              const shipX = 790 - easeInOutCubic(clamp01(p * 1.15)) * 465;
              const docked = p > 0.55;
              const ringR = docked ? ((frame - bLight.beat.startFrame) * 6) % 420 : 0;

              return (
                <>
                  {/* Coastal Ocean Surface */}
                  <path
                    d={wavePath(690, 14, 0.012, 1.4)}
                    fill="rgba(0, 229, 255, 0.10)"
                    stroke={COLORS.layerPhysical}
                    strokeWidth={2.5}
                  />

                  {/* Expanding Wave from Lighthouse on Vessel Dock */}
                  {docked &&
                    [0, 140, 280].map((offset) => {
                      const r = (ringR + offset) % 420;
                      return (
                        <circle
                          key={offset}
                          cx={210}
                          cy={685}
                          r={r}
                          fill="none"
                          stroke={COLORS.layerCommerce}
                          strokeWidth={3}
                          opacity={Math.max(0, 1 - r / 420)}
                        />
                      );
                    })}

                  {/* Sweeping Golden Lighthouse Beam */}
                  <g transform={`translate(210, 290) rotate(${beamAngle})`}>
                    <polygon
                      points="0,0 740,-150 740,170"
                      fill="url(#lhBeam)"
                      opacity={0.55}
                    />
                  </g>

                  {/* Lighthouse Tower */}
                  <g transform="translate(210, 690)">
                    <path d="M -70 0 L -50 -36 L 75 -36 L 90 0 Z" fill="#0B2A42" stroke={COLORS.layerCommerce} strokeWidth={2} />
                    <path d="M -36 -36 L -22 -360 L 22 -360 L 36 -36 Z" fill="rgba(12, 34, 56, 0.96)" stroke={COLORS.layerCommerce} strokeWidth={3} />
                    <rect x={-26} y={-280} width={52} height={36} fill={COLORS.layerCommerce} opacity={0.85} />
                    <rect x={-31} y={-170} width={62} height={36} fill={COLORS.layerCommerce} opacity={0.85} />
                    {/* Lantern room */}
                    <rect x={-24} y={-414} width={48} height={54} rx={6} fill="rgba(255, 184, 0, 0.25)" stroke={COLORS.layerCommerce} strokeWidth={3} />
                    <circle cx={0} cy={-388} r={14 + hb * 5} fill="#FFF2B2" />
                    <path d="M -30 -414 L 0 -454 L 30 -414 Z" fill={COLORS.layerCommerce} />
                  </g>

                  {/* Port UN/LOCODE Badge */}
                  <rect x={80} y={115} width={330} height={92} rx={16} fill="rgba(6, 22, 38, 0.92)" stroke={COLORS.layerCommerce} strokeWidth={2.5} />
                  <text x={106} y={154} fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.layerCommerce}>
                    FARO · UN/LOCODE
                  </text>
                  <text x={106} y={188} fontFamily={FONTS.mono} fontSize={20} fill={COLORS.textPrimary}>
                    MXZLO · NLRTM · SGSIN
                  </text>

                  {/* AIS Vessel gliding to dock */}
                  <g transform={`translate(${shipX}, 676)`}>
                    {/* Hull */}
                    <path d="M -95 0 L -75 28 L 88 28 L 112 -6 L -85 -6 Z" fill="#0B2E48" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                    {/* Containers */}
                    <rect x={-62} y={-34} width={38} height={28} rx={3} fill={COLORS.layerCommerce} opacity={0.85} />
                    <rect x={-18} y={-34} width={38} height={28} rx={3} fill={COLORS.layerPhysical} opacity={0.85} />
                    <rect x={26} y={-34} width={38} height={28} rx={3} fill={COLORS.layerMatrix} opacity={0.85} />
                    {/* Bridge */}
                    <rect x={-76} y={-62} width={22} height={56} rx={3} fill="#D9ECFA" />
                    <text x={10} y={-50} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={700} fill={COLORS.layerPhysical}>
                      AIS LIVE VESSEL
                    </text>
                  </g>

                  {/* Hashed Customs Drop Card */}
                  <g opacity={easeOutCubic(clamp01((p - 0.35) / 0.25))}>
                    <rect x={116} y={818} width={680} height={186} rx={22} fill="rgba(5, 22, 38, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={2.5} />
                    <text x={STAGE_W / 2} y={866} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={800} fill={COLORS.layerCommerce}>
                      MARITIME_DROP · ADUANAS & AIS SIN PII
                    </text>
                    <text x={STAGE_W / 2} y={910} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fill={COLORS.textPrimary}>
                      SHA3-256(port_unlocode || vessel_ref || pedimento_hash)
                    </text>
                    <rect x={260} y={934} width={392} height={46} rx={23} fill="rgba(0, 255, 157, 0.16)" stroke={COLORS.layerMatrix} strokeWidth={1.8} />
                    <text x={STAGE_W / 2} y={964} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.layerMatrix}>
                      0 DATOS COMERCIALES · 2-CHAR: "4e"
                    </text>
                  </g>

                  <defs>
                    <linearGradient id="lhBeam" x1="0" y1="0" x2="1" y2="0">
                      <stop offset="0%" stopColor={COLORS.layerCommerce} stopOpacity="0.85" />
                      <stop offset="100%" stopColor={COLORS.layerCommerce} stopOpacity="0" />
                    </linearGradient>
                  </defs>
                </>
              );
            })()}
          </svg>
        )}

        {/* 2C: FaceCheck Fish & HMAC Zero-PII Shield */}
        {currentId === 's2_fish_privacy' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bPriv.fadeIn }}
          >
            {(() => {
              const p = bPriv.progress;
              const cx = STAGE_W / 2;
              const shieldY = 520;
              const fishReveal = easeOutCubic(clamp01((p - 0.35) / 0.3));
              const fishX = 240 + easeInOutCubic(clamp01((p - 0.4) / 0.6)) * 420;

              return (
                <>
                  {/* Top Private Zone: FaceCheck Local */}
                  <rect x={106} y={90} width={700} height={310} rx={24} fill="rgba(255, 59, 92, 0.08)" stroke={`${COLORS.layerAlert}88`} strokeWidth={2} strokeDasharray="8 8" />
                  <text x={cx} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.layerAlert}>
                    ZONA PRIVADA FACECHECK (NUNCA ENTRA A DTK)
                  </text>

                  {/* Face & ID Icons Dissolving */}
                  <g opacity={1 - clamp01((p - 0.22) / 0.3) * 0.55}>
                    <rect x={170} y={174} width={250} height={175} rx={18} fill="rgba(10, 22, 36, 0.9)" stroke={COLORS.layerAlert} strokeWidth={2} />
                    <circle cx={295} cy={236} r={34} fill="none" stroke={COLORS.textSecondary} strokeWidth={3} />
                    <path d="M 248 312 Q 295 276 342 312" fill="none" stroke={COLORS.textSecondary} strokeWidth={3} />
                    <text x={295} y={338} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fill={COLORS.layerAlert}>
                      BIOMETRÍA FACIAL ✕
                    </text>

                    <rect x={492} y={174} width={250} height={175} rx={18} fill="rgba(10, 22, 36, 0.9)" stroke={COLORS.layerAlert} strokeWidth={2} />
                    <rect x={534} y={208} width={166} height={96} rx={10} fill="none" stroke={COLORS.textSecondary} strokeWidth={3} />
                    <line x1={554} y1={240} x2={668} y2={240} stroke={COLORS.textSecondary} strokeWidth={3} />
                    <line x1={554} y1={266} x2={640} y2={266} stroke={COLORS.textSecondary} strokeWidth={3} />
                    <text x={617} y={338} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fill={COLORS.layerAlert}>
                      INE / CURP / PII ✕
                    </text>
                  </g>

                  {/* Glowing HMAC-SHA256 Barrier */}
                  <g>
                    <rect x={64} y={shieldY - 46} width={784} height={92} rx={46} fill="rgba(168, 85, 247, 0.22)" stroke={COLORS.layerBio} strokeWidth={3.5} />
                    <text x={cx} y={shieldY - 6} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.textPrimary}>
                      ESCUDO HMAC-SHA256 · ZERO-PII
                    </text>
                    <text x={cx} y={shieldY + 26} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.layerBioTeal}>
                      fish_id = HMAC(secret_key, user_id)  →  64 HEX OPACOS
                    </text>
                  </g>

                  {/* Bottom Zone: DigitalTerraKey Ocean with Pseudonymized Fish */}
                  <g opacity={fishReveal}>
                    <rect x={106} y={634} width={700} height={386} rx={24} fill="rgba(45, 212, 191, 0.08)" stroke={COLORS.layerBioTeal} strokeWidth={2.5} />
                    <text x={cx} y={682} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.layerBioTeal}>
                      OCÉANO DIGITALTERRAKEY · SOLO IDENTIDAD PSEUDONIMIZADA
                    </text>

                    <FishGlyph
                      x={fishX}
                      y={815 + Math.sin(frame * 0.1) * 14}
                      scale={1.45}
                      color={COLORS.layerBioTeal}
                      wagPhase={frame * 0.25}
                    />

                    <rect x={186} y={910} width={540} height={74} rx={16} fill="rgba(3, 18, 30, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2} />
                    <text x={cx} y={942} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={700} fill={COLORS.layerMatrix}>
                      fish_id: 9f4c81e2...7b30a4
                    </text>
                    <text x={cx} y={970} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fill={COLORS.textSecondary}>
                      ✓ 0 FOTOS   ·   ✓ 0 INE   ·   ✓ 0 BIOMETRÍA
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 2D: Birth, Heartbeat & Biological Consume (Master > Age) + Verification Diet */}
        {currentId === 's2_fish_consume' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bCons.fadeIn }}
          >
            {(() => {
              const p = bCons.progress;
              const cx = STAGE_W / 2;
              const mergeP = easeInOutCubic(clamp01((p - 0.26) / 0.30));
              const masterX = 240 + mergeP * 216;
              const dupX = 720 - mergeP * 264;
              const absorbed = p > 0.56;
              const dietIn = easeOutCubic(clamp01((p - 0.58) / 0.22));
              const dietBars = [
                { label: 'HORA', val: 0.35, count: '4' },
                { label: 'DÍA', val: 0.62, count: '18' },
                { label: 'SEMANA', val: 0.84, count: '92' },
                { label: 'MES', val: 1.0, count: '384' },
              ];

              return (
                <>
                  {/* Top status pills: birth + heartbeat */}
                  <g>
                    <rect x={86} y={70} width={350} height={78} rx={18} fill="rgba(168, 85, 247, 0.16)" stroke={COLORS.layerBio} strokeWidth={2} />
                    <text x={261} y={104} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.layerBio}>
                      ✦ BIRTH (ENROLAMIENTO)
                    </text>
                    <text x={261} y={132} textAnchor="middle" fontFamily={FONTS.body} fontSize={19} fill={COLORS.textPrimary}>
                      Nace un nuevo pez en el mapa
                    </text>

                    <rect x={476} y={70} width={350} height={78} rx={18} fill="rgba(45, 212, 191, 0.16)" stroke={COLORS.layerBioTeal} strokeWidth={2} />
                    <text x={651} y={104} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.layerBioTeal}>
                      ♥ HEARTBEAT (CHECADA)
                    </text>
                    <text x={651} y={132} textAnchor="middle" fontFamily={FONTS.body} fontSize={19} fill={COLORS.textPrimary}>
                      Cada verificación suma latido
                    </text>
                  </g>

                  {/* Absorption Arena */}
                  <rect x={76} y={182} width={760} height={410} rx={28} fill="rgba(5, 20, 36, 0.85)" stroke={absorbed ? COLORS.layerCommerce : COLORS.layerBio} strokeWidth={2.5} />
                  <text x={cx} y={230} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={800} fill={COLORS.layerCommerce}>
                    {absorbed
                      ? 'ABSORCIÓN COMPLETADA · MASTER SIEMPRE GANA > EDAD'
                      : 'DUPLICADO DETECTADO → RESOLUCIÓN BIOLÓGICA (CONSUME)'}
                  </text>

                  {/* Shockwave ring on absorption moment */}
                  {absorbed && (
                    <circle
                      cx={cx}
                      cy={395}
                      r={70 + clamp01((p - 0.56) * 3.5) * 150}
                      fill="none"
                      stroke={COLORS.layerCommerce}
                      strokeWidth={4}
                      opacity={Math.max(0, 1 - (p - 0.56) * 3.5)}
                    />
                  )}

                  {/* Duplicate fish approaching and entering Master */}
                  {!absorbed && (
                    <g>
                      <FishGlyph
                        x={dupX}
                        y={395}
                        scale={1.15 * (1 - mergeP * 0.45)}
                        color={COLORS.layerPhysical}
                        flip={true}
                        wagPhase={frame * 0.3}
                      />
                      <text x={dupX} y={462} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerPhysical}>
                        DUPLICADO
                      </text>
                    </g>
                  )}

                  {/* Master Fish (grows slightly after consuming and shows inner lineage fish) */}
                  <FishGlyph
                    x={masterX}
                    y={395}
                    scale={absorbed ? 2.05 : 1.55}
                    color={COLORS.layerBio}
                    crown={true}
                    wagPhase={frame * 0.2}
                  />
                  {absorbed && (
                    <g>
                      <FishGlyph x={masterX - 24} y={392} scale={0.44} color={COLORS.layerPhysical} wagPhase={frame * 0.32} />
                      <FishGlyph x={masterX + 18} y={404} scale={0.38} color={COLORS.layerBioTeal} wagPhase={frame * 0.28 + 1} />
                      <text x={cx} y={536} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={700} fill={COLORS.layerBioTeal}>
                        PECES ABSORBIDOS ADENTRO · LINAJE PRESERVADO
                      </text>
                    </g>
                  )}
                  {!absorbed && (
                    <text x={masterX} y={476} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.layerCommerce}>
                      PEZ MASTER
                    </text>
                  )}

                  {/* Verification Diet Window Chart */}
                  <g opacity={dietIn} transform={`translate(0, ${(1 - dietIn) * 28})`}>
                    <rect x={76} y={634} width={760} height={382} rx={24} fill="rgba(4, 18, 34, 0.92)" stroke={COLORS.layerBioTeal} strokeWidth={2.5} />
                    <text x={cx} y={684} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={800} fill={COLORS.layerBioTeal}>
                      DIETA DE VERIFICACIONES ("COMIDA DEL PEZ")
                    </text>
                    {dietBars.map((bar, idx) => {
                      const bx = 148 + idx * 165;
                      const barH = 210 * bar.val * dietIn;
                      return (
                        <g key={bar.label}>
                          <rect x={bx} y={932 - barH} width={116} height={barH} rx={14} fill={idx === 3 ? COLORS.layerCommerce : COLORS.layerBioTeal} opacity={0.85} />
                          <text x={bx + 58} y={918 - barH} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={800} fill={COLORS.textPrimary}>
                            {bar.count}
                          </text>
                          <text x={bx + 58} y={972} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={700} fill={COLORS.textSecondary}>
                            {bar.label}
                          </text>
                        </g>
                      );
                    })}
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 2E: DigitalPulseStream — Life Pulse Gently Fading When Someone Passes Away */}
        {currentId === 's2_pulse_death' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bDeath.fadeIn }}
          >
            {(() => {
              const p = bDeath.progress;
              const cx = STAGE_W / 2;
              // Vitality goes 1.0 -> 0.0 smoothly between p=0.35 and p=0.78
              const vitality = 1 - easeInOutCubic(clamp01((p - 0.34) / 0.44));
              const isFlat = p >= 0.78;
              const waveY = 560;

              // Build DigitalPulseStream ECG curve decaying from left to right as vitality fades
              const pts: string[] = [];
              for (let x = 76; x <= STAGE_W - 76; x += 5) {
                const u = (x - 76) / (STAGE_W - 152);
                // Left side shows recent alive beats, right side reflects current vitality
                const localAmp = Math.max(0, vitality * 1.15 - u * (1 - vitality) * 0.9);
                const phase = ((u * 4.2 - (frame / 30) * 0.55) % 1 + 1) % 1;
                let dy = 0;
                if (phase > 0.45 && phase < 0.49) dy = -18 * localAmp;
                else if (phase >= 0.49 && phase < 0.52) dy = 26 * localAmp;
                else if (phase >= 0.52 && phase < 0.56) dy = -130 * localAmp;
                else if (phase >= 0.56 && phase < 0.60) dy = 42 * localAmp;
                else if (phase >= 0.64 && phase < 0.72)
                  dy = -22 * localAmp * Math.sin(((phase - 0.64) / 0.08) * Math.PI);
                pts.push(`${x},${(waveY + dy).toFixed(1)}`);
              }

              // Dissolving bioluminescent memory particles as fish fades
              const rng = seededRand(2026);
              const particles = Array.from({ length: 30 }, (_, i) => ({
                ox: (rng() - 0.5) * 160,
                oy: (rng() - 0.5) * 70,
                driftX: (rng() - 0.5) * 140,
                driftY: 30 + rng() * 170,
                r: 2.5 + rng() * 4.5,
                i,
              }));

              const dissolve = easeOutCubic(clamp01((p - 0.52) / 0.42));

              return (
                <>
                  <text
                    x={cx}
                    y={92}
                    textAnchor="middle"
                    fontFamily={FONTS.mono}
                    fontSize={24}
                    fontWeight={800}
                    letterSpacing={2.5}
                    fill={isFlat ? COLORS.layerAlert : COLORS.layerBioTeal}
                  >
                    DIGITALPULSESTREAM
                  </text>

                  {/* Status Pill */}
                  <rect
                    x={216}
                    y={122}
                    width={480}
                    height={56}
                    rx={28}
                    fill={
                      isFlat
                        ? 'rgba(255, 59, 92, 0.16)'
                        : vitality > 0.5
                          ? 'rgba(45, 212, 191, 0.16)'
                          : 'rgba(255, 184, 0, 0.16)'
                    }
                    stroke={
                      isFlat
                        ? COLORS.layerAlert
                        : vitality > 0.5
                          ? COLORS.layerBioTeal
                          : COLORS.layerCommerce
                    }
                    strokeWidth={2}
                  />
                  <text
                    x={cx}
                    y={158}
                    textAnchor="middle"
                    fontFamily={FONTS.mono}
                    fontSize={20}
                    fontWeight={800}
                    fill={
                      isFlat
                        ? COLORS.layerAlert
                        : vitality > 0.5
                          ? COLORS.layerBioTeal
                          : COLORS.layerCommerce
                    }
                  >
                    {isFlat
                      ? '● PULSO APAGADO · VERIFICABLE SIN PII'
                      : vitality > 0.5
                        ? '● PULSO VITAL ACTIVO EN CORRIENTE'
                        : '● ATENUACIÓN PROGRESIVA DEL PULSO...'}
                  </text>

                  {/* Living Fish Gently Dissolving into Stardust */}
                  <g>
                    <FishGlyph
                      x={cx}
                      y={316}
                      scale={1.85}
                      color={vitality > 0.35 ? COLORS.layerBioTeal : COLORS.layerCommerce}
                      opacity={Math.max(0.08, vitality)}
                      wagPhase={frame * (0.22 * Math.max(0.15, vitality))}
                    />
                    {dissolve > 0.02 &&
                      particles.map((pt) => (
                        <circle
                          key={pt.i}
                          cx={cx + pt.ox + pt.driftX * dissolve}
                          cy={316 + pt.oy + pt.driftY * dissolve}
                          r={pt.r * (1 - dissolve * 0.45)}
                          fill={pt.i % 2 === 0 ? COLORS.layerBioTeal : COLORS.layerBio}
                          opacity={Math.sin(Math.PI * Math.min(0.95, dissolve)) * 0.85}
                        />
                      ))}
                  </g>

                  {/* ECG DigitalPulseStream Container */}
                  <rect
                    x={64}
                    y={434}
                    width={784}
                    height={252}
                    rx={24}
                    fill="rgba(3, 14, 28, 0.92)"
                    stroke={isFlat ? `${COLORS.layerAlert}88` : `${COLORS.layerBioTeal}66`}
                    strokeWidth={2.5}
                  />
                  <line x1={76} y1={waveY} x2={STAGE_W - 76} y2={waveY} stroke="rgba(158,197,220,0.16)" strokeWidth={1.5} />
                  <polyline
                    points={pts.join(' ')}
                    fill="none"
                    stroke={isFlat ? COLORS.layerAlert : vitality > 0.4 ? COLORS.layerBioTeal : COLORS.layerCommerce}
                    strokeWidth={4.5}
                    strokeLinecap="round"
                  />

                  {/* Dignified Explanation Card */}
                  <g opacity={easeOutCubic(clamp01((p - 0.45) / 0.25))}>
                    <rect
                      x={96}
                      y={744}
                      width={720}
                      height={264}
                      rx={24}
                      fill="rgba(5, 18, 34, 0.92)"
                      stroke={COLORS.layerBio}
                      strokeWidth={2.2}
                    />
                    <text x={cx} y={802} textAnchor="middle" fontFamily={FONTS.display} fontSize={30} fontWeight={800} fill={COLORS.textPrimary}>
                      Ciclo Completo de la Vida en lo Digital
                    </text>
                    <text x={cx} y={854} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textSecondary}>
                      • Mientras vivimos: latidos continuos iluminan el océano
                    </text>
                    <text x={cx} y={898} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textSecondary}>
                      • Al morir: el DigitalPulseStream se apaga sin exponer datos
                    </text>
                    <text x={cx} y={946} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={700} fill={COLORS.layerMatrix}>
                      BASE PARA CONTINUIDAD Y HERENCIA CRIPTOGRÁFICA
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 2F: In-Game Player Probes Stamping Local Businesses with Ed25519 */}
        {currentId === 's2_players' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bPlay.fadeIn }}
          >
            {(() => {
              const p = bPlay.progress;
              const cx = STAGE_W / 2;
              const cy = 490;
              const sweepDeg = (frame * 5.2) % 360;
              const places = [
                { name: 'CAFÉ PUERTO', x: 240, y: 290, hash: 'a4f9', at: 0.12 },
                { name: 'TALLER MARINO', x: 675, y: 310, hash: '7c2e', at: 0.28 },
                { name: 'PANADERÍA SOL', x: 225, y: 660, hash: '0d8b', at: 0.45 },
                { name: 'LIBRERÍA SUR', x: 685, y: 680, hash: '9e1a', at: 0.62 },
              ];

              return (
                <>
                  {/* Radar Disc */}
                  {[130, 250, 370].map((r) => (
                    <circle
                      key={r}
                      cx={cx}
                      cy={cy}
                      r={r}
                      fill="none"
                      stroke={`${COLORS.layerMatrix}33`}
                      strokeWidth={2}
                    />
                  ))}
                  <g transform={`translate(${cx}, ${cy}) rotate(${sweepDeg})`}>
                    <path d="M 0 0 L 370 0 A 370 370 0 0 1 320 185 Z" fill="rgba(0, 255, 157, 0.18)" />
                    <line x1={0} y1={0} x2={370} y2={0} stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                  </g>

                  {/* Center Player Beacon */}
                  <circle cx={cx} cy={cy} r={26} fill={COLORS.layerPhysical} opacity={0.25} />
                  <circle cx={cx} cy={cy} r={14} fill={COLORS.layerPhysical} stroke="#FFF" strokeWidth={3} />
                  <text x={cx} y={cy + 46} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.layerPhysical}>
                    JUGADOR SONDEADOR
                  </text>

                  {/* Signed Physical Places */}
                  {places.map((pl) => {
                    const lit = easeOutCubic(clamp01((p - pl.at) / 0.18));
                    return (
                      <g key={pl.name} opacity={0.25 + lit * 0.75}>
                        <circle cx={pl.x} cy={pl.y} r={12 + lit * 6} fill={COLORS.layerMatrix} />
                        <rect
                          x={pl.x - 122}
                          y={pl.y - 84}
                          width={244}
                          height={66}
                          rx={14}
                          fill="rgba(4, 20, 34, 0.94)"
                          stroke={COLORS.layerMatrix}
                          strokeWidth={2}
                        />
                        <text x={pl.x} y={pl.y - 54} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.textPrimary}>
                          {pl.name}
                        </text>
                        <text x={pl.x} y={pl.y - 28} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={700} fill={COLORS.layerMatrix}>
                          ✓ Ed25519 · #{pl.hash}
                        </text>
                      </g>
                    );
                  })}

                  <rect x={126} y={914} width={660} height={96} rx={20} fill="rgba(4, 20, 36, 0.92)" stroke={COLORS.layerMatrix} strokeWidth={2} />
                  <text x={cx} y={954} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.layerMatrix}>
                    SIGNED PLACE BEACON · CERO HISTORIAL GPS PRIVADO
                  </text>
                  <text x={cx} y={988} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                    Opera anónimo o verificado con FaceCheck · Alimenta la marea
                  </text>
                </>
              );
            })()}
          </svg>
        )}
      </div>

      <SafeFooterCard
        label={activeBeat.footerLabel}
        value={activeBeat.footerValue}
        accent={
          currentId.startsWith('s2_fish') || currentId === 's2_pulse_death'
            ? COLORS.layerBio
            : currentId === 's2_lighthouses'
              ? COLORS.layerCommerce
              : COLORS.layerPhysical
        }
        beatProgress={activeProgress}
        beatLocalFrame={frame - activeBeat.startFrame}
      />
    </AbsoluteFill>
  );
};
