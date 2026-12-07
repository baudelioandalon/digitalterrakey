import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  getActiveBeatForScene,
  getBeatState,
  pulse1Hz,
} from '../../../components/BeatHelpers';
import { COLORS, FONTS, WIDE_ZONE } from '../../shared/Tokens16x9';
import { WidescreenAbyssBackground } from '../../shared/WidescreenAbyssBackground';
import { WidescreenChrome } from '../../shared/WidescreenChrome';
import { WidescreenFooterCard } from '../../shared/WidescreenFooterCard';
import { TIMELINE } from '../timeline.generated';

const W = WIDE_ZONE.contentWidth;
const H = WIDE_ZONE.stageHeight;
const ACT_LABELS = ['ACTO 1 · CRATES RUST', 'ACTO 2 · ONDA 1 Hz', 'ACTO 3 · QUADKEY T1-T4', 'ACTO 4 · SIGILO WASM', 'ACTO 5 · MERKLE & WALLETS'];

export const Ep3Act2WaveEngine: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[1];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bUtc = getBeatState(frame, 'ep3_s2_utc_heartbeat', TIMELINE.beats);
  const bEpi = getBeatState(frame, 'ep3_s2_epicenters', TIMELINE.beats);
  const bHav = getBeatState(frame, 'ep3_s2_haversine_wave', TIMELINE.beats);
  const bInt = getBeatState(frame, 'ep3_s2_interference', TIMELINE.beats);
  const bSamp = getBeatState(frame, 'ep3_s2_sample_field', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 03/04"
        architectVersion={TIMELINE.architectVersion}
        totalLabel="09:00"
        actLabels={ACT_LABELS}
        sceneIndex={1}
        layerTag={scene.layerTag}
        title={scene.title}
        accent={scene.accent}
        sceneStartFrame={scene.startFrame}
        sceneDurationFrames={scene.durationFrames}
      />

      <div
        style={{
          position: 'absolute',
          left: WIDE_ZONE.left,
          top: WIDE_ZONE.stageTop,
          width: W,
          height: H,
          zIndex: 10,
        }}
      >
        {/* 2.1: UTC 1 Hz Heartbeat */}
        {id === 'ep3_s2_utc_heartbeat' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bUtc.fadeIn }}>
            <rect x={90} y={76} width={1612} height={600} rx={30} fill="rgba(3, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
              RELOJ LÓGICO WAVEENGINE · 1 TICK POR SEGUNDO UTC (1.0 Hz)
            </text>
            {[
              { lbl: 'pending_tide (2-char)', x: 240, y: 270, c: COLORS.layerMatrix },
              { lbl: 'pending_bio (FaceCheck)', x: 240, y: 500, c: COLORS.layerBio },
              { lbl: 'pending_maritime (AIS)', x: 1552, y: 270, c: COLORS.layerCommerce },
              { lbl: 'buoys (BuoyRoot NOAA)', x: 1552, y: 500, c: COLORS.layerPhysical },
            ].map((src) => (
              <g key={src.lbl}>
                <line x1={src.x} y1={src.y} x2={W / 2} y2={386} stroke={src.c} strokeWidth={3} strokeDasharray="8 6" />
                <rect x={src.x - 160} y={src.y - 44} width={320} height={88} rx={16} fill="rgba(4, 20, 36, 0.96)" stroke={src.c} strokeWidth={2.2} />
                <text x={src.x} y={src.y + 8} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={src.c}>
                  {src.lbl}
                </text>
              </g>
            ))}

            <circle cx={W / 2} cy={386} r={160 + hb * 20} fill="#041526" stroke={COLORS.layerPhysical} strokeWidth={4} />
            <circle cx={W / 2} cy={386} r={160 + hb * 20} fill="rgba(0, 229, 255, 0.14)" stroke={COLORS.layerPhysical} strokeWidth={4} />
            <text x={W / 2} y={376} textAnchor="middle" fontFamily={FONTS.mono} fontSize={34} fontWeight={900} fill={COLORS.textPrimary}>
              tick_unix_sec
            </text>
            <text x={W / 2} y={428} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              t = {1796578000 + Math.floor(frame / 30)} s
            </text>
          </svg>
        )}

        {/* 2.2: Deterministic Epicenter Selection */}
        {id === 'ep3_s2_epicenters' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bEpi.fadeIn }}>
            <rect x={80} y={76} width={1632} height={600} rx={30} fill="rgba(3, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.8} />
            <text x={W / 2} y={134} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
              SELECCIÓN DE EPICENTROS ACTIVOS · WAVEENGINE::ADVANCE_TICK
            </text>

            {[
              { name: 'Boya NDBC-46026 (Pacífico)', kind: 'Por prev_pulse_hash', x: 380, y: 310, c: COLORS.layerPhysical },
              { name: 'Faro MXZLO (Manzanillo)', kind: 'Atraque AIS / Aduana 0 PII', x: 920, y: 460, c: COLORS.layerCommerce },
              { name: 'Boya NDBC-42001 (Golfo)', kind: 'Pico de Marea Digital', x: 1380, y: 290, c: COLORS.layerMatrix },
            ].map((ep, idx) => {
              const r = 24 + ((frame * 3 + idx * 32) % 120);
              return (
                <g key={ep.name}>
                  <circle cx={ep.x} cy={ep.y} r={r} fill="none" stroke={ep.c} strokeWidth={3} opacity={1 - r / 144} />
                  <circle cx={ep.x} cy={ep.y} r={14} fill={ep.c} />
                  <rect x={ep.x - 190} y={ep.y - 96} width={380} height={66} rx={14} fill="rgba(2, 12, 22, 0.96)" stroke={ep.c} strokeWidth={2} />
                  <text x={ep.x} y={ep.y - 68} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={900} fill={COLORS.textPrimary}>
                    {ep.name}
                  </text>
                  <text x={ep.x} y={ep.y - 44} textAnchor="middle" fontFamily={FONTS.body} fontSize={17} fill={ep.c}>
                    {ep.kind}
                  </text>
                </g>
              );
            })}
          </svg>
        )}

        {/* 2.3: Haversine Geodesic Wave Propagation */}
        {id === 'ep3_s2_haversine_wave' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bHav.fadeIn }}>
            <rect x={80} y={76} width={920} height={600} rx={28} fill="rgba(2, 16, 30, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.8} />
            <circle cx={540} cy={386} r={240} fill="none" stroke="rgba(0, 229, 255, 0.25)" strokeWidth={2} />
            {[0, 1, 2].map((ring) => {
              const r = 30 + ((frame * 3.8 + ring * 70) % 210);
              return (
                <circle key={ring} cx={540} cy={386} r={r} fill="none" stroke={COLORS.layerPhysical} strokeWidth={6} opacity={1 - r / 240} />
              );
            })}
            <circle cx={540} cy={386} r={14} fill={COLORS.layerCommerce} />
            <text x={540} y={134} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerPhysical}>
              ESFERA HAVERSINE (R = 6,371.0088 km)
            </text>

            <rect x={1036} y={76} width={676} height={600} rx={28} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.8} />
            <text x={1374} y={134} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              PARÁMETROS WAVEFRONT
            </text>
            {[
              { k: 'WAVE_SPEED_KM_S', v: '1,500 km/s', c: COLORS.layerPhysical },
              { k: 'WAVE_BANDWIDTH_KM', v: '900 km (ancho de frente)', c: COLORS.layerMatrix },
              { k: 'WAVE_LIFETIME_SEC', v: '12 s (vida geodésica)', c: COLORS.layerCommerce },
              { k: 'RING_MAX_ITEMS', v: '4,096 fragmentos en ventana', c: COLORS.layerBioTeal },
            ].map((p, i) => (
              <g key={p.k} transform={`translate(1078, ${184 + i * 116})`}>
                <rect x={0} y={0} width={592} height={94} rx={16} fill="rgba(255,255,255,0.03)" stroke={p.c} strokeWidth={2} />
                <text x={24} y={36} fontFamily={FONTS.mono} fontSize={16} fontWeight={800} fill={p.c}>
                  {p.k}
                </text>
                <text x={24} y={72} fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.textPrimary}>
                  {p.v}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 2.4: Constructive Interference across buoys */}
        {id === 'ep3_s2_interference' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bInt.fadeIn }}>
            <rect x={80} y={84} width={1632} height={580} rx={30} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerBioTeal} strokeWidth={2.8} />
            <text x={W / 2} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerBioTeal}>
              INTERFERENCIA CONSTRUCTIVA AL CRUZAR BOYA B_j
            </text>

            {[
              { t: '1. BuoyRoot_j', v: 'Estado físico propio', c: COLORS.layerPhysical, x: 140 },
              { t: '2. WaveFront', v: 'Frente entrante Haversine', c: COLORS.layerCommerce, x: 676 },
              { t: '3. Marea Regional', v: '2-Char de su zona', c: COLORS.layerBio, x: 1212 },
            ].map((box) => (
              <g key={box.t} transform={`translate(${box.x}, 210)`}>
                <rect x={0} y={0} width={440} height={154} rx={20} fill={`${box.c}12`} stroke={box.c} strokeWidth={2.5} />
                <text x={220} y={56} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={box.c}>
                  {box.t}
                </text>
                <text x={220} y={108} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textPrimary}>
                  {box.v}
                </text>
              </g>
            ))}

            <rect x={280} y={436} width={1232} height={164} rx={24} fill="rgba(0, 255, 157, 0.12)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={W / 2} y={504} textAnchor="middle" fontFamily={FONTS.mono} fontSize={30} fontWeight={900} fill={COLORS.layerMatrix}>
              current_fragment_j ← extract_2char(SHA3(BuoyRoot_j || Wave || Marea))
            </text>
            <text x={W / 2} y={558} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textPrimary}>
              Cada boya en el mapa recalcula su dígito vivo en tiempo real a 1.0 Hz
            </text>
          </svg>
        )}

        {/* 2.5: sample_field -> 64B WaveFieldVector */}
        {id === 'ep3_s2_sample_field' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bSamp.fadeIn }}>
            <rect x={90} y={84} width={1612} height={580} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerPhysical}>
              SAMPLE_FIELD(LAT, LON, ZOOM, TICK) → WAVE_FIELD_VECTOR
            </text>
            <rect x={160} y={208} width={660} height={380} rx={22} fill="rgba(0, 229, 255, 0.08)" stroke={COLORS.layerPhysical} strokeWidth={2.2} />
            <text x={490} y={268} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerPhysical}>
              VECINDAD ESPACIAL EXACTA
            </text>
            <text x={204} y={334} fontFamily={FONTS.body} fontSize={24} fill={COLORS.textPrimary}>
              • k boyas más cercanas por Haversine
            </text>
            <text x={204} y={394} fontFamily={FONTS.body} fontSize={24} fill={COLORS.textPrimary}>
              • WaveFronts cruzando ancho 900 km
            </text>
            <text x={204} y={454} fontFamily={FONTS.body} fontSize={24} fill={COLORS.textPrimary}>
              • Pulsos FaceCheck según radio de zoom
            </text>
            <text x={204} y={514} fontFamily={FONTS.mono} fontSize={20} fill={COLORS.layerMatrix}>
              • Determinista en servidor y en WASM
            </text>

            <line x1={830} y1={398} x2={930} y2={398} stroke={COLORS.layerMatrix} strokeWidth={5} />
            <rect x={940} y={208} width={692} height={380} rx={22} fill="rgba(0, 255, 157, 0.1)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={1286} y={272} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
              BLAKE3_XOF → 64 BYTES
            </text>
            <text x={1286} y={366} textAnchor="middle" fontFamily={FONTS.mono} fontSize={44} fontWeight={900} fill={COLORS.textPrimary}>
              [u8; 64]
            </text>
            <text x={1286} y={442} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fill={COLORS.textSecondary}>
              Fotografía exacta del mar digital en (lat, lon, zoom, s)
            </text>
            <text x={1286} y={510} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerCommerce}>
              Entra directo al KDF MASTER_MIX
            </text>
          </svg>
        )}
      </div>

      <WidescreenFooterCard
        label={activeBeat.footerLabel}
        value={activeBeat.footerValue}
        accent={scene.accent}
        beatProgress={activeProgress}
        beatLocalFrame={Math.max(0, frame - activeBeat.startFrame)}
      />
    </AbsoluteFill>
  );
};
