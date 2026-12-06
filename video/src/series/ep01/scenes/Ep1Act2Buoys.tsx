import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  clamp01,
  easeOutCubic,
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
const ACT_LABELS = ['ACTO 1 · PRÓLOGO', 'ACTO 2 · BOYAS', 'ACTO 3 · FAROS', 'ACTO 4 · PECES & PULSO', 'ACTO 5 · ECONOMÍA $DTK'];

export const Ep1Act2Buoys: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[1];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bIntro = getBeatState(frame, 'ep1_s2_intro', TIMELINE.beats);
  const bNoaa = getBeatState(frame, 'ep1_s2_noaa_buoys', TIMELINE.beats);
  const bTriple = getBeatState(frame, 'ep1_s2_tide_meteo_usgs', TIMELINE.beats);
  const bRoot = getBeatState(frame, 'ep1_s2_buoy_root', TIMELINE.beats);
  const bRes = getBeatState(frame, 'ep1_s2_resilience', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 01/04"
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
        {/* 2.1: 4 Open Scientific Networks Map */}
        {id === 'ep1_s2_intro' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bIntro.fadeIn }}>
            {(() => {
              const p = bIntro.progress;
              const stations = [
                { name: 'NOAA NDBC', role: 'Boyas en mar abierto', x: 380, y: 310, c: COLORS.layerPhysical },
                { name: 'NOAA CO-OPS', role: 'Mareógrafos en costas', x: 640, y: 455, c: COLORS.layerBioTeal },
                { name: 'OPEN-METEO / METAR', role: 'Clima en 5 continentes', x: 1090, y: 270, c: COLORS.layerMatrix },
                { name: 'USGS EARTHQUAKES', role: 'Sismos en tiempo real', x: 1380, y: 470, c: COLORS.layerCommerce },
              ];

              return (
                <>
                  {/* Stylized Panoramic World Map Grid */}
                  <rect x={76} y={58} width={1640} height={540} rx={28} fill="rgba(3, 18, 34, 0.88)" stroke={`${COLORS.layerPhysical}66`} strokeWidth={2.5} />
                  {Array.from({ length: 15 }, (_, c) => (
                    <line key={`mc-${c}`} x1={160 + c * 105} y1={84} x2={160 + c * 105} y2={572} stroke="rgba(0, 229, 255, 0.1)" strokeWidth={1.2} />
                  ))}
                  {Array.from({ length: 6 }, (_, r) => (
                    <line key={`mr-${r}`} x1={104} y1={134 + r * 82} x2={1688} y2={134 + r * 82} stroke="rgba(0, 229, 255, 0.1)" strokeWidth={1.2} />
                  ))}
                  {/* Stylized Continent Blobs */}
                  <path d="M 240 200 Q 420 150 510 250 Q 590 360 490 500 Q 340 460 280 310 Z" fill="rgba(0, 255, 157, 0.08)" stroke="rgba(0, 255, 157, 0.25)" strokeWidth={1.8} />
                  <path d="M 880 160 Q 1240 120 1480 230 Q 1560 400 1320 480 Q 1080 460 920 320 Z" fill="rgba(0, 255, 157, 0.08)" stroke="rgba(0, 255, 157, 0.25)" strokeWidth={1.8} />

                  <text x={W / 2} y={108} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} letterSpacing={2.5} fill={COLORS.layerPhysical}>
                    CAPA FÍSICA · RAÍCES REALES IMPOSIBLES DE SOBORNAR
                  </text>

                  {stations.map((st, idx) => {
                    const enter = easeOutCubic(clamp01((p - idx * 0.16) / 0.22));
                    const r = 18 + ((frame * 2.2 + idx * 24) % 58);
                    return (
                      <g key={st.name} opacity={enter}>
                        <circle cx={st.x} cy={st.y} r={r} fill="none" stroke={st.c} strokeWidth={2.5} opacity={1 - r / 76} />
                        <circle cx={st.x} cy={st.y} r={14} fill={st.c} stroke="#FFF" strokeWidth={2.5} />
                        <rect x={st.x - 165} y={st.y + 26} width={330} height={82} rx={16} fill="rgba(4, 18, 34, 0.95)" stroke={st.c} strokeWidth={2.2} />
                        <text x={st.x} y={st.y + 60} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={st.c}>
                          {st.name}
                        </text>
                        <text x={st.x} y={st.y + 90} textAnchor="middle" fontFamily={FONTS.body} fontSize={19} fill={COLORS.textPrimary}>
                          {st.role}
                        </text>
                      </g>
                    );
                  })}

                  <rect x={240} y={634} width={1312} height={96} rx={22} fill="rgba(0, 229, 255, 0.10)" stroke={COLORS.layerPhysical} strokeWidth={2.2} />
                  <text x={W / 2} y={690} textAnchor="middle" fontFamily={FONTS.display} fontSize={28} fontWeight={800} fill={COLORS.textPrimary}>
                    Cuatro redes científicas abiertas alimentando una misma verdad física
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 2.2: NOAA NDBC + BuoyCAM Deep Dive */}
        {id === 'ep1_s2_noaa_buoys' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bNoaa.fadeIn }}>
            {(() => {
              const wavePts: string[] = [];
              for (let x = 72; x <= 900; x += 14) {
                const y = 410 + Math.sin(x * 0.015 + frame * 0.09) * 26;
                wavePts.push(`${x},${y.toFixed(1)}`);
              }
              const buoyX = 486;
              const buoyY = 410 + Math.sin(buoyX * 0.015 + frame * 0.09) * 26;
              const tilt = Math.cos(buoyX * 0.015 + frame * 0.09) * 11;

              const readings = [
                { k: 'ALTURA / PERÍODO DE OLA', v: '3.42 m · 11.4 s', c: COLORS.layerPhysical },
                { k: 'VIENTO Y RÁFAGAS', v: '24.6 kt · Dir 290° WNW', c: COLORS.layerBioTeal },
                { k: 'PRESIÓN BAROMÉTRICA', v: '1008.7 hPa ↓', c: COLORS.layerMatrix },
                { k: 'TEMPERATURA SUPERFICIAL', v: '19.4 °C · Sensor Marino', c: COLORS.layerCommerce },
                { k: 'IMAGEN BUOYCAM (HASH)', v: 'SHA3(frame.jpg) → 9d4e...f12b', c: COLORS.layerBio },
              ];

              return (
                <>
                  {/* Left Ocean Animated Buoy */}
                  <rect x={72} y={62} width={828} height={664} rx={26} fill="rgba(3, 18, 34, 0.9)" stroke={COLORS.layerPhysical} strokeWidth={2.8} />
                  <text x={486} y={118} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
                    ESTACIÓN NOAA NDBC #46042
                  </text>
                  <path d={`M 72 726 L 72 410 L ${wavePts.join(' L ')} L 900 726 Z`} fill="rgba(0, 229, 255, 0.16)" stroke={COLORS.layerPhysical} strokeWidth={4} />
                  <g transform={`translate(${buoyX}, ${buoyY}) rotate(${tilt})`}>
                    <line x1={0} y1={-130} x2={0} y2={-30} stroke={COLORS.layerCommerce} strokeWidth={6} />
                    <circle cx={0} cy={-142} r={15 + hb * 7} fill={COLORS.layerCommerce} />
                    <path d="M -56 0 L -38 -42 L 38 -42 L 56 0 Z" fill={COLORS.layerCommerce} stroke="#FFF" strokeWidth={2.5} />
                    <rect x={-44} y={0} width={88} height={22} rx={8} fill="#041524" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                  </g>
                  <text x={486} y={666} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fill={COLORS.textSecondary}>
                    Dinámica de fluidos oceánica · Refresco continuo 60–600 s
                  </text>

                  {/* Right Live Telemetry Breakdown */}
                  <rect x={944} y={62} width={776} height={664} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke="rgba(158, 197, 220, 0.25)" strokeWidth={2.5} />
                  <text x={1332} y={118} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
                    LECTURAS FÍSICAS EN TIEMPO REAL
                  </text>
                  {readings.map((r, idx) => (
                    <g key={r.k}>
                      <rect x={988} y={154 + idx * 108} width={688} height={88} rx={16} fill="rgba(255,255,255,0.03)" stroke={`${r.c}66`} strokeWidth={2} />
                      <text x={1018} y={190 + idx * 108} fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={r.c}>
                        {r.k}
                      </text>
                      <text x={1018} y={224 + idx * 108} fontFamily={FONTS.mono} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                        {r.v}
                      </text>
                    </g>
                  ))}
                </>
              );
            })()}
          </svg>
        )}

        {/* 2.3: CO-OPS + Open-Meteo + USGS 3-Column Panoramic */}
        {id === 'ep1_s2_tide_meteo_usgs' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bTriple.fadeIn }}>
            {(() => {
              const p = bTriple.progress;
              const cols = [
                {
                  title: 'NOAA CO-OPS',
                  sub: 'Mareógrafos Costeros',
                  x: 74,
                  c: COLORS.layerPhysical,
                  m1: 'Nivel de marea: +1.84 m',
                  m2: 'Corriente costera: 2.3 kt',
                  desc: 'Mide pulsos de pleamar y bajamar alrededor de puertos y costas.',
                },
                {
                  title: 'OPEN-METEO / METAR',
                  sub: 'Estaciones Terrestres',
                  x: 626,
                  c: COLORS.layerMatrix,
                  m1: 'Presión: 1014.2 hPa',
                  m2: 'Viento continental: 18 km/h',
                  desc: 'Cubre los cinco continentes para que el mapa tierra adentro nunca quede ciego.',
                },
                {
                  title: 'USGS EARTHQUAKES',
                  sub: 'Servicio Geológico',
                  x: 1178,
                  c: COLORS.layerCommerce,
                  m1: 'Magnitud: M 4.3 · 16 km',
                  m2: 'Epicentro: Falla del Pacífico',
                  desc: 'Inyecta energía sísmica de la corteza terrestre como pulsos impredecibles.',
                },
              ];

              return (
                <>
                  {cols.map((col, idx) => {
                    const enter = easeOutCubic(clamp01((p - idx * 0.16) / 0.24));
                    return (
                      <g key={col.title} opacity={enter} transform={`translate(0, ${(1 - enter) * 26})`}>
                        <rect x={col.x} y={64} width={540} height={654} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={col.c} strokeWidth={3} />
                        <text x={col.x + 270} y={128} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={col.c}>
                          {col.title}
                        </text>
                        <text x={col.x + 270} y={166} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
                          {col.sub}
                        </text>

                        {/* Dedicated Mini-Graph per Network */}
                        <rect x={col.x + 36} y={200} width={468} height={210} rx={18} fill="rgba(2, 12, 24, 0.92)" stroke={`${col.c}44`} strokeWidth={1.8} />
                        {(() => {
                          const pts: string[] = [];
                          for (let i = 0; i <= 36; i++) {
                            const gx = col.x + 56 + (i / 36) * 428;
                            let gy = 305;
                            if (idx === 0) gy = 305 + Math.sin(i * 0.25 + frame * 0.08) * 54;
                            else if (idx === 1) gy = 305 + Math.cos(i * 0.18 - frame * 0.05) * 32 + Math.sin(i * 0.5) * 14;
                            else {
                              const burst = Math.exp(-Math.pow((i - ((frame * 0.4) % 36)) / 3.5, 2));
                              gy = 305 + Math.sin(i * 1.9) * (6 + burst * 72);
                            }
                            pts.push(`${gx.toFixed(1)},${gy.toFixed(1)}`);
                          }
                          return (
                            <polyline points={pts.join(' ')} fill="none" stroke={col.c} strokeWidth={3.8} strokeLinecap="round" />
                          );
                        })()}

                        <text x={col.x + 42} y={468} fontFamily={FONTS.mono} fontSize={21} fontWeight={800} fill={COLORS.textPrimary}>
                          ▸ {col.m1}
                        </text>
                        <text x={col.x + 42} y={512} fontFamily={FONTS.mono} fontSize={21} fontWeight={800} fill={col.c}>
                          ▸ {col.m2}
                        </text>

                        <foreignObject x={col.x + 38} y={548} width={464} height={140}>
                          <div style={{ fontFamily: FONTS.body, fontSize: 22, lineHeight: 1.38, color: COLORS.textSecondary }}>
                            {col.desc}
                          </div>
                        </foreignObject>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 2.4: Step-by-Step Cryptographic Construction of BuoyRoot */}
        {id === 'ep1_s2_buoy_root' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bRoot.fadeIn }}>
            {(() => {
              const p = bRoot.progress;
              const steps = [
                { k: 'ARCH_DOMAIN', v: '"DTK:ARCH:v1:BUOY_ROOT"', c: COLORS.layerCommerce },
                { k: 'buoy_id', v: '"NOAA-46042-PAC"', c: COLORS.layerPhysical },
                { k: 'observed_at_ms', v: '1796574892104', c: COLORS.layerBioTeal },
                { k: 'raw_telemetry', v: 'ola=3.42m|pres=1008.7|...', c: COLORS.layerMatrix },
              ];
              const hashIn = easeOutCubic(clamp01((p - 0.35) / 0.28));

              return (
                <>
                  <text x={W / 2} y={76} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2} fill={COLORS.layerMatrix}>
                    DE NATURALEZA BRUTA A RAÍZ CRIPTOGRÁFICA INMUTABLE
                  </text>

                  {/* Left Input Components */}
                  {steps.map((s, idx) => (
                    <g key={s.k}>
                      <rect x={80} y={136 + idx * 144} width={520} height={112} rx={20} fill="rgba(4, 18, 34, 0.94)" stroke={s.c} strokeWidth={2.5} />
                      <text x={112} y={180 + idx * 144} fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={s.c}>
                        {s.k}
                      </text>
                      <text x={112} y={220 + idx * 144} fontFamily={FONTS.mono} fontSize={22} fontWeight={700} fill={COLORS.textPrimary}>
                        {s.v}
                      </text>
                      <path
                        d={`M 600 ${192 + idx * 144} C 700 ${192 + idx * 144}, 720 410, 816 410`}
                        fill="none"
                        stroke={s.c}
                        strokeWidth={3}
                        opacity={0.75}
                      />
                      <circle cx={600 + ((frame * 5 + idx * 35) % 210)} cy={192 + idx * 144 + ((410 - (192 + idx * 144)) * (((frame * 5 + idx * 35) % 210) / 210))} r={7} fill={s.c} />
                    </g>
                  ))}

                  {/* Center BLAKE3 Processor */}
                  <g transform="translate(946, 410)">
                    <polygon points="0,-130 114,-65 114,65 0,130 -114,65 -114,-65" fill="rgba(0, 255, 157, 0.14)" stroke={COLORS.layerMatrix} strokeWidth={4} />
                    <text x={0} y={-8} textAnchor="middle" fontFamily={FONTS.mono} fontSize={32} fontWeight={900} fill={COLORS.layerMatrix}>
                      BLAKE3
                    </text>
                    <text x={0} y={28} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fill={COLORS.textPrimary}>
                      256-BIT DIGEST
                    </text>
                  </g>

                  {/* Right Output BuoyRoot */}
                  <g opacity={hashIn} transform={`translate(${(1 - hashIn) * 32}, 0)`}>
                    <line x1={1060} y1={410} x2={1160} y2={410} stroke={COLORS.layerMatrix} strokeWidth={5} />
                    <polygon points="1178,410 1152,394 1152,426" fill={COLORS.layerMatrix} />

                    <rect x={1184} y={208} width={540} height={404} rx={26} fill="rgba(4, 22, 38, 0.96)" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                    <text x={1454} y={268} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerMatrix}>
                      BUOY_ROOT (32 BYTES)
                    </text>
                    <rect x={1224} y={302} width={460} height={114} rx={16} fill="rgba(0,0,0,0.45)" stroke="rgba(0,255,157,0.35)" strokeWidth={1.8} />
                    <text x={1454} y={350} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={700} fill={COLORS.layerPhysical}>
                      0x9e4b71a2d904c381
                    </text>
                    <text x={1454} y={388} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={700} fill={COLORS.layerPhysical}>
                      55ef08b7c803f4d1a0
                    </text>

                    <text x={1454} y={472} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                      ✓ Imposible de falsificar sin alterar el océano
                    </text>
                    <text x={1454} y={516} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
                      ✓ Entra al árbol Merkle de cada segundo UTC
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 2.5: Circuit Breakers & Resilient Ingestion */}
        {id === 'ep1_s2_resilience' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bRes.fadeIn }}>
            {(() => {
              const connectors = [
                { name: 'NOAA NDBC', status: 'HEALTHY · 240 ms', ok: true, x: 96 },
                { name: 'TORMENTA / TIMEOUT', status: 'CIRCUIT OPEN · BACKOFF 16 s', ok: false, x: 518 },
                { name: 'OPEN-METEO', status: 'HEALTHY · 180 ms', ok: true, x: 940 },
                { name: 'USGS SEISMIC', status: 'HEALTHY · 310 ms', ok: true, x: 1362 },
              ];
              return (
                <>
                  <text x={W / 2} y={76} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2} fill={COLORS.layerPhysical}>
                    AISLAMIENTO DE FALLAS Y CIRCUIT BREAKERS (TOKIO ASYNC)
                  </text>

                  {connectors.map((c) => {
                    const col = c.ok ? COLORS.layerMatrix : COLORS.layerAlert;
                    return (
                      <g key={c.name}>
                        <rect x={c.x} y={136} width={340} height={240} rx={22} fill={c.ok ? 'rgba(0, 255, 157, 0.08)' : 'rgba(255, 59, 92, 0.12)'} stroke={col} strokeWidth={3} />
                        <text x={c.x + 170} y={194} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={col}>
                          {c.name}
                        </text>
                        <text x={c.x + 170} y={248} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.textPrimary}>
                          {c.status}
                        </text>
                        <text x={c.x + 170} y={322} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fill={COLORS.textSecondary}>
                          {c.ok ? '✓ Aporta al tick 1 Hz' : '⚡ Aislado sin bloquear'}
                        </text>

                        {c.ok && (
                          <line x1={c.x + 170} y1={376} x2={W / 2} y2={520} stroke={COLORS.layerMatrix} strokeWidth={3} strokeDasharray="8 6" />
                        )}
                      </g>
                    );
                  })}

                  <rect x={280} y={520} width={1232} height={206} rx={26} fill="rgba(4, 20, 36, 0.95)" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                  <text x={W / 2} y={584} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerMatrix}>
                    RELOJ GLOBAL 1.0 Hz SIGUE LATIENDO SIN INTERRUPCIONES
                  </text>
                  <text x={W / 2} y={634} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fill={COLORS.textPrimary}>
                    Timeout HTTP 5 s · Ring Buffer acotado (4,096 eventos) · Reintento semi-abierto a los 60 s
                  </text>
                  <text x={W / 2} y={680} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.layerPhysical}>
                    Ninguna caída externa puede corromper ni frenar la raíz física planetaria
                  </text>
                </>
              );
            })()}
          </svg>
        )}
      </div>

      <WidescreenFooterCard
        label={activeBeat.footerLabel}
        value={activeBeat.footerValue}
        accent={scene.accent}
        beatProgress={activeProgress}
        beatLocalFrame={frame - activeBeat.startFrame}
      />
    </AbsoluteFill>
  );
};
