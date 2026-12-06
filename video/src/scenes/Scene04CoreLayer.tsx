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
} from '../components/BeatHelpers';
import { LayerChrome } from '../components/LayerChrome';
import { SafeFooterCard } from '../components/SafeFooterCard';
import { TIMELINE } from '../timeline.generated';
import { COLORS, FONTS, SAFE_ZONE, VIDEO_FPS } from '../tokens';

const STAGE_W = SAFE_ZONE.contentWidth;
const STAGE_H = SAFE_ZONE.stageHeight;

const FRAG_POOL = ['7f', '3c', '9a', '0e', '5b', '2d', '8f', '4a'];

export const Scene04CoreLayer: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[3];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
  );
  const hb = pulse1Hz(frame);

  const bArch = getBeatState(frame, 's4_architect');
  const bWave = getBeatState(frame, 's4_wave');
  const bZoom = getBeatState(frame, 's4_zoom');
  const bStealth = getBeatState(frame, 's4_stealth');
  const bDual = getBeatState(frame, 's4_dual');

  const currentId = activeBeat.id;
  const activeAccent =
    currentId === 's4_zoom'
      ? COLORS.layerPhysical
      : currentId === 's4_dual'
        ? COLORS.layerCommerce
        : COLORS.layerMatrix;

  return (
    <AbsoluteFill>
      <AbyssBackground depth={scene.depth} accent={activeAccent} />

      <LayerChrome
        sceneIndex={scene.index}
        layerTag={scene.layerTag}
        title={scene.title}
        accent={activeAccent}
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
        {/* 4A: Rust + WASM Dual Engine & Immutable Architect Versions */}
        {currentId === 's4_architect' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bArch.fadeIn }}
          >
            {(() => {
              const p = bArch.progress;
              const cx = STAGE_W / 2;
              const spin = frame * 0.6;
              return (
                <>
                  {/* Immutable Architect Crest */}
                  <rect x={116} y={86} width={680} height={154} rx={24} fill="rgba(0, 255, 157, 0.10)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                  <text x={cx} y={138} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerMatrix}>
                    VERSIONES DEL ARQUITECTO
                  </text>
                  <text x={cx} y={178} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={700} fill={COLORS.textPrimary}>
                    ARCHITECT:v1.0.0  ·  INMUTABLE
                  </text>
                  <text x={cx} y={214} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerPhysical}>
                    spec_sha256: 8f3d9a1c4b...7e02a6f1 (include_bytes!)
                  </text>

                  {/* Dual Hex Engines: Rust Native + WASM32 */}
                  {[
                    {
                      title: 'RUST NATIVE',
                      sub: 'Tokio · Axum · SQLite WAL',
                      x: 246,
                      color: COLORS.layerCommerce,
                    },
                    {
                      title: 'WASM32',
                      sub: 'Ejecución Local en Navegador',
                      x: 666,
                      color: COLORS.layerPhysical,
                    },
                  ].map((eng, idx) => (
                    <g key={eng.title}>
                      <line x1={cx} y1={240} x2={eng.x} y2={380} stroke={eng.color} strokeWidth={3.5} strokeDasharray="8 6" />
                      <g transform={`translate(${eng.x}, 530)`}>
                        <g transform={`rotate(${idx === 0 ? spin : -spin})`}>
                          <polygon
                            points="0,-150 130,-75 130,75 0,150 -130,75 -130,-75"
                            fill="none"
                            stroke={`${eng.color}55`}
                            strokeWidth={2.5}
                            strokeDasharray="12 8"
                          />
                        </g>
                        <polygon
                          points="0,-126 109,-63 109,63 0,126 -109,63 -109,-63"
                          fill="rgba(4, 20, 36, 0.95)"
                          stroke={eng.color}
                          strokeWidth={3.5}
                        />
                        <text x={0} y={-8} textAnchor="middle" fontFamily={FONTS.mono} fontSize={25} fontWeight={900} fill={eng.color}>
                          {eng.title}
                        </text>
                        <text x={0} y={28} textAnchor="middle" fontFamily={FONTS.body} fontSize={17} fill={COLORS.textPrimary}>
                          {eng.sub}
                        </text>
                        <text x={0} y={62} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fill={COLORS.layerMatrix}>
                          MISMO CÓDIGO PURO
                        </text>
                      </g>
                    </g>
                  ))}

                  {/* 5 Rust Crates Stack */}
                  <g opacity={easeOutCubic(clamp01((p - 0.25) / 0.3))}>
                    <rect x={86} y={744} width={740} height={270} rx={24} fill="rgba(4, 18, 34, 0.92)" stroke={`${COLORS.layerMatrix}66`} strokeWidth={2.2} />
                    <text x={cx} y={792} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.layerMatrix}>
                      WORKSPACE MODULAR (5 CRATES · ZERO I/O EN NÚCLEO)
                    </text>
                    {[
                      'criptokey-domain (Tipos + Architect)',
                      'criptokey-crypto (BLAKE3 · SHA3 · Ed25519 · Argon2id)',
                      'criptokey-wave (Onda 1 Hz + Quadkey u64)',
                      'criptokey-ingestors + criptokey-server (OpenAPI 3.1 + WS)',
                    ].map((row, rIdx) => (
                      <text
                        key={row}
                        x={124}
                        y={842 + rIdx * 42}
                        fontFamily={FONTS.mono}
                        fontSize={19}
                        fill={rIdx < 3 ? COLORS.textPrimary : COLORS.textSecondary}
                      >
                        ▸ {row}
                      </text>
                    ))}
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 4B: 1.0 Hz Expanding Haversine Wavefront Engine Mutating Buoy Digits */}
        {currentId === 's4_wave' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bWave.fadeIn }}
          >
            {(() => {
              const cx = STAGE_W / 2;
              const cy = 510;
              const tickNum = Math.floor(frame / VIDEO_FPS);
              const subSec = (frame % VIDEO_FPS) / VIDEO_FPS;
              const waveR = subSec * 390;
              const prevWaveR = Math.min(430, (subSec + 1) * 210);

              const buoys = [
                { id: 'MXZLO', x: 240, y: 420, dist: 230 },
                { id: 'NOAA-46', x: 340, y: 270, dist: 265 },
                { id: 'NLRTM', x: 670, y: 310, dist: 295 },
                { id: 'USLAX', x: 220, y: 650, dist: 275 },
                { id: 'SGSIN', x: 690, y: 640, dist: 268 },
                { id: 'USGS-09', x: 465, y: 760, dist: 250 },
              ];

              return (
                <>
                  {/* 1.0 Hz Clock Banner */}
                  <rect x={136} y={66} width={640} height={82} rx={41} fill="rgba(0, 255, 157, 0.12)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
                  <circle cx={182} cy={107} r={11 + hb * 6} fill={COLORS.layerMatrix} />
                  <text x={cx + 22} y={116} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.textPrimary}>
                    TICK UTC #{tickNum} · 1.0 Hz · 1,500 km/s
                  </text>

                  {/* Geodesic Globe Canvas */}
                  <circle cx={cx} cy={cy} r={370} fill="rgba(3, 22, 38, 0.72)" stroke={`${COLORS.layerPhysical}55`} strokeWidth={2.5} />
                  {[120, 240, 350].map((rx) => (
                    <ellipse key={rx} cx={cx} cy={cy} rx={rx} ry={370} fill="none" stroke="rgba(0, 229, 255, 0.14)" strokeWidth={1.5} />
                  ))}
                  {[-200, -100, 0, 100, 200].map((dy) => (
                    <line key={dy} x1={cx - 350} y1={cy + dy} x2={cx + 350} y2={cy + dy} stroke="rgba(0, 229, 255, 0.12)" strokeWidth={1.5} />
                  ))}

                  {/* Two Concentric Haversine Wavefronts */}
                  <circle cx={cx} cy={cy} r={waveR} fill="none" stroke={COLORS.layerMatrix} strokeWidth={5} opacity={1 - subSec * 0.7} />
                  <circle cx={cx} cy={cy} r={prevWaveR} fill="none" stroke={COLORS.layerPhysical} strokeWidth={3} opacity={Math.max(0, 0.65 - subSec * 0.65)} />

                  {/* Epicenter Buoy */}
                  <circle cx={cx} cy={cy} r={24 + hb * 10} fill={COLORS.layerCommerce} opacity={0.28} />
                  <circle cx={cx} cy={cy} r={14} fill={COLORS.layerCommerce} stroke="#FFF" strokeWidth={3} />
                  <text x={cx} y={cy + 42} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerCommerce}>
                    EPICENTRO 1 Hz
                  </text>

                  {/* Neighboring Buoys Mutating 2-Char Badge when Wave Crosses */}
                  {buoys.map((b, idx) => {
                    const hitNow = Math.abs(waveR - b.dist) < 34;
                    const frag = FRAG_POOL[(tickNum + idx + (waveR > b.dist ? 1 : 0)) % FRAG_POOL.length];
                    return (
                      <g key={b.id}>
                        <circle
                          cx={b.x}
                          cy={b.y}
                          r={hitNow ? 36 : 24}
                          fill={hitNow ? 'rgba(0, 255, 157, 0.36)' : 'rgba(5, 22, 38, 0.94)'}
                          stroke={hitNow ? COLORS.layerMatrix : COLORS.layerPhysical}
                          strokeWidth={hitNow ? 4 : 2.5}
                        />
                        <text
                          x={b.x}
                          y={b.y + 8}
                          textAnchor="middle"
                          fontFamily={FONTS.mono}
                          fontSize={22}
                          fontWeight={900}
                          fill={hitNow ? '#FFF' : COLORS.layerMatrix}
                        >
                          {frag}
                        </text>
                        <text
                          x={b.x}
                          y={b.y + 46}
                          textAnchor="middle"
                          fontFamily={FONTS.mono}
                          fontSize={15}
                          fill={COLORS.textSecondary}
                        >
                          {b.id}
                        </text>
                      </g>
                    );
                  })}

                  <rect x={66} y={916} width={780} height={106} rx={20} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.2} />
                  <text x={cx} y={958} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.layerMatrix}>
                    sample_field(lat, lon, zoom, tick) → WaveFieldVector (64 B)
                  </text>
                  <text x={cx} y={996} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                    Cada cruce de onda recalcula el dígito de 2 caracteres en cadena
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 4C: Fractal Zoom Ladder T1 -> T4 (Quadkey u64 up to z=30) */}
        {currentId === 's4_zoom' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bZoom.fadeIn }}
          >
            {(() => {
              const p = bZoom.progress;
              const tierIdx = Math.min(3, Math.floor(p * 4));
              const tiers = [
                {
                  code: 'T1_ORBIT',
                  zoom: 'z = 0..6',
                  bits: '128-BIT',
                  scale: 'Continentes (>313 km)',
                  algo: 'BLAKE3-128 + HKDF',
                  color: COLORS.layerPhysical,
                },
                {
                  code: 'T2_COASTAL',
                  zoom: 'z = 7..13',
                  bits: '256-BIT',
                  scale: 'Costas y Ciudades',
                  algo: 'BLAKE3 + SHA3-256',
                  color: COLORS.layerBioTeal,
                },
                {
                  code: 'T3_REEF',
                  zoom: 'z = 14..19',
                  bits: '384-BIT',
                  scale: 'Calles y Arrecifes',
                  algo: 'SHA3-384 + Argon2id',
                  color: COLORS.layerMatrix,
                },
                {
                  code: 'T4_FACE_TO_FACE',
                  zoom: 'z = 20..30',
                  bits: '512-BIT',
                  scale: 'Cara a Cara (<1 mm)',
                  algo: 'SHA3-512 + Argon2id (Post-Q)',
                  color: COLORS.layerCommerce,
                },
              ];
              const active = tiers[tierIdx];
              const zoomLevel = (2 + p * 28).toFixed(1);

              return (
                <>
                  {/* Fractal Quadkey Box */}
                  <rect x={86} y={76} width={520} height={520} rx={24} fill="rgba(3, 18, 32, 0.94)" stroke={active.color} strokeWidth={3.5} />

                  {/* Nested Morton Quadkey Subdivisions (Depth increases with tierIdx) */}
                  {[0, 1, 2, 3].map((lvl) => {
                    const size = 480 / Math.pow(2, lvl);
                    const ox = 106 + (lvl > 0 ? 480 - size : 0) * 0.5;
                    const oy = 96 + (lvl > 0 ? 480 - size : 0) * 0.5;
                    const show = lvl <= tierIdx;
                    return (
                      <g key={lvl} opacity={show ? 1 : 0.14}>
                        <rect
                          x={ox}
                          y={oy}
                          width={size}
                          height={size}
                          fill={lvl === tierIdx ? `${active.color}20` : 'none'}
                          stroke={tiers[lvl].color}
                          strokeWidth={lvl === tierIdx ? 3.5 : 1.5}
                        />
                        <line x1={ox + size / 2} y1={oy} x2={ox + size / 2} y2={oy + size} stroke={tiers[lvl].color} strokeWidth={1.5} strokeDasharray="5 5" />
                        <line x1={ox} y1={oy + size / 2} x2={ox + size} y2={oy + size / 2} stroke={tiers[lvl].color} strokeWidth={1.5} strokeDasharray="5 5" />
                      </g>
                    );
                  })}

                  {/* Target Crosshair */}
                  <circle cx={346} cy={336} r={10 + hb * 6} fill="none" stroke={active.color} strokeWidth={3} />
                  <circle cx={346} cy={336} r={4} fill="#FFF" />

                  <text x={346} y={118} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={active.color}>
                    QUADKEY u64 · ZOOM z = {zoomLevel}
                  </text>

                  {/* Right Vertical Cryptographic Power Meter */}
                  <rect x={636} y={76} width={196} height={520} rx={24} fill="rgba(4, 18, 34, 0.92)" stroke="rgba(158, 197, 220, 0.25)" strokeWidth={2} />
                  <text x={734} y={116} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.textSecondary}>
                    SEGURIDAD
                  </text>
                  <rect x={686} y={142} width={96} height={380} rx={16} fill="rgba(255,255,255,0.06)" />
                  <rect
                    x={686}
                    y={142 + 380 * (1 - (tierIdx + 1) / 4)}
                    width={96}
                    height={380 * ((tierIdx + 1) / 4)}
                    rx={16}
                    fill={active.color}
                  />
                  <text x={734} y={564} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={active.color}>
                    {active.bits}
                  </text>

                  {/* 4 Tier Cards Stack */}
                  {tiers.map((t, i) => {
                    const isNow = i === tierIdx;
                    const y = 634 + i * 96;
                    return (
                      <g key={t.code} opacity={i <= tierIdx ? 1 : 0.35}>
                        <rect
                          x={86}
                          y={y}
                          width={746}
                          height={80}
                          rx={16}
                          fill={isNow ? `${t.color}22` : 'rgba(5, 20, 36, 0.9)'}
                          stroke={isNow ? t.color : `${t.color}44`}
                          strokeWidth={isNow ? 3 : 1.5}
                        />
                        <text x={114} y={y + 34} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={t.color}>
                          {t.code} ({t.zoom})
                        </text>
                        <text x={114} y={y + 64} fontFamily={FONTS.body} fontSize={19} fill={COLORS.textPrimary}>
                          {t.scale} · {t.algo}
                        </text>
                        <text x={804} y={y + 50} textAnchor="end" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={t.color}>
                          {t.bits}
                        </text>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 4D: WASM Local Stealth Vault + ZeroizeOnDrop + Fail-Closed 503 */}
        {currentId === 's4_stealth' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bStealth.fadeIn }}
          >
            {(() => {
              const p = bStealth.progress;
              const cx = STAGE_W / 2;
              const wiped = p > 0.55;
              const show503 = easeOutCubic(clamp01((p - 0.65) / 0.22));

              // Unpredictable cursor micro-path curve inside WASM browser vault
              const pathPts: string[] = [];
              for (let k = 0; k < 28; k++) {
                const t = k / 27;
                if (t > clamp01(p * 1.8)) break;
                const x = 160 + t * 590 + Math.sin(k * 1.4) * 34;
                const y = 300 + Math.cos(k * 1.1) * 58 + Math.sin(k * 0.5) * 28;
                pathPts.push(`${x.toFixed(1)},${y.toFixed(1)}`);
              }

              return (
                <>
                  {/* Local Browser WASM Vault */}
                  <rect x={76} y={84} width={760} height={370} rx={26} fill="rgba(0, 255, 157, 0.09)" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                  <text x={cx} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
                    BÓVEDA LOCAL WASM (TU DISPOSITIVO)
                  </text>
                  <text x={cx} y={172} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                    Micro-cursor + (lat, lon, zoom) + crypto.getRandomValues()
                  </text>

                  {/* Luminous Cursor Trace */}
                  {pathPts.length > 1 && (
                    <polyline
                      points={pathPts.join(' ')}
                      fill="none"
                      stroke={COLORS.layerPhysical}
                      strokeWidth={4}
                      strokeLinecap="round"
                    />
                  )}

                  {/* Memory Buffer Zeroing Out (ZeroizeOnDrop) */}
                  <rect x={126} y={360} width={660} height={68} rx={14} fill="rgba(2, 14, 24, 0.94)" stroke={wiped ? COLORS.layerMatrix : COLORS.layerCommerce} strokeWidth={2} />
                  <text x={cx} y={402} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={wiped ? COLORS.layerMatrix : COLORS.layerCommerce}>
                    {wiped
                      ? 'ZeroizeOnDrop: 00 00 00 00 00 00 00 00  (MEMORIA BORRADA)'
                      : 'RAM BUFFER: 9f 4a 7c e1 02 b8 d4 63 ... FORJANDO LLAVE'}
                  </text>

                  {/* Firewall Barrier: 0 Bytes Sent to Server */}
                  <rect x={64} y={504} width={784} height={92} rx={46} fill="rgba(0, 229, 255, 0.16)" stroke={COLORS.layerPhysical} strokeWidth={3.5} />
                  <text x={cx} y={544} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.textPrimary}>
                    🛡 MURO DE SIGILO · 0 BYTES PRIVADOS AL SERVIDOR
                  </text>
                  <text x={cx} y={576} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerPhysical}>
                    NI COORDENADA, NI CURSOR, NI LLAVE SALEN DEL NAVEGADOR
                  </text>

                  {/* Cloud Server + Fail-Closed 503 Safety Breaker */}
                  <g opacity={0.45 + show503 * 0.55}>
                    <rect x={106} y={646} width={700} height={340} rx={26} fill="rgba(255, 59, 92, 0.08)" stroke={COLORS.layerAlert} strokeWidth={2.8} />
                    <text x={cx} y={704} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerAlert}>
                      POLÍTICA FAIL-CLOSED · SALUD DE ENTROPÍA
                    </text>

                    {/* 3 Health Pills */}
                    {[
                      { s: 'HEALTHY', c: COLORS.layerMatrix, x: 226 },
                      { s: 'DEGRADED', c: COLORS.layerCommerce, x: 456 },
                      { s: 'HALTED → 503', c: COLORS.layerAlert, x: 686 },
                    ].map((st, idx) => (
                      <g key={st.s}>
                        <rect
                          x={st.x - 102}
                          y={744}
                          width={204}
                          height={64}
                          rx={14}
                          fill={idx === 2 ? 'rgba(255, 59, 92, 0.25)' : 'rgba(6, 22, 38, 0.9)'}
                          stroke={st.c}
                          strokeWidth={idx === 2 ? 3 : 1.8}
                        />
                        <text x={st.x} y={784} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={st.c}>
                          {st.s}
                        </text>
                      </g>
                    ))}

                    <text x={cx} y={874} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                      Si falta entropía real, responde HTTP 503 ENTROPY_HALTED
                    </text>
                    <text x={cx} y={914} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                      Jamás emite llaves débiles ni degradadas en silencio
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 4E: Dual Cryptographic Output (Public Beacon + Private Wallets) */}
        {currentId === 's4_dual' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bDual.fadeIn }}
          >
            {(() => {
              const p = bDual.progress;
              const cx = STAGE_W / 2;
              const splitIn = easeOutCubic(clamp01(p * 2.1));

              return (
                <>
                  {/* Top Core Emitter */}
                  <rect x={236} y={74} width={440} height={106} rx={24} fill="rgba(0, 255, 157, 0.16)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                  <text x={cx} y={120} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
                    DIGITALTERRAKEY CORE
                  </text>
                  <text x={cx} y={154} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
                    DOBLE SALIDA CRIPTOGRÁFICA
                  </text>

                  {/* Symmetrical Split Paths */}
                  <path d="M 456 180 C 456 260, 232 250, 232 330" fill="none" stroke={COLORS.layerPhysical} strokeWidth={4} />
                  <path d="M 456 180 C 456 260, 680 250, 680 330" fill="none" stroke={COLORS.layerCommerce} strokeWidth={4} />

                  {/* LEFT COLUMN: Public Verifiable Beacon */}
                  <g opacity={splitIn}>
                    <rect x={58} y={332} width={370} height={664} rx={26} fill="rgba(4, 22, 38, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
                    <text x={243} y={388} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
                      MODO A · FARO PÚBLICO
                    </text>
                    <text x={243} y={422} textAnchor="middle" fontFamily={FONTS.body} fontSize={19} fill={COLORS.textSecondary}>
                      Verificable On-Chain a 1 Hz
                    </text>

                    {/* Mini BLAKE3 Merkle Tree Graphic */}
                    <circle cx={243} cy={494} r={24} fill="rgba(0, 229, 255, 0.28)" stroke={COLORS.layerPhysical} strokeWidth={3} />
                    <text x={243} y={500} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fontWeight={900} fill="#FFF">ROOT</text>
                    <line x1={243} y1={518} x2={166} y2={582} stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                    <line x1={243} y1={518} x2={320} y2={582} stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                    {[166, 320].map((nx, i) => (
                      <g key={i}>
                        <circle cx={nx} cy={598} r={20} fill="rgba(0, 255, 157, 0.22)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
                        <line x1={nx} y1={618} x2={nx - 42} y2={674} stroke={COLORS.layerMatrix} strokeWidth={2} />
                        <line x1={nx} y1={618} x2={nx + 42} y2={674} stroke={COLORS.layerMatrix} strokeWidth={2} />
                        <rect x={nx - 66} y={674} width={48} height={32} rx={8} fill="rgba(6, 26, 44, 0.9)" stroke={COLORS.layerPhysical} strokeWidth={1.8} />
                        <rect x={nx + 18} y={674} width={48} height={32} rx={8} fill="rgba(6, 26, 44, 0.9)" stroke={COLORS.layerPhysical} strokeWidth={1.8} />
                      </g>
                    ))}

                    {['Árbol Merkle BLAKE3', 'Encadenado prev_pulse_hash', 'Firma Ed25519 Canónica', 'MerkleInclusionProof'].map((item, idx) => (
                      <text key={item} x={88} y={768 + idx * 52} fontFamily={FONTS.mono} fontSize={18} fontWeight={700} fill={idx === 0 ? COLORS.layerPhysical : COLORS.textPrimary}>
                        ✓ {item}
                      </text>
                    ))}
                  </g>

                  {/* RIGHT COLUMN: Private Keys & Standard Wallets */}
                  <g opacity={splitIn}>
                    <rect x={484} y={332} width={370} height={664} rx={26} fill="rgba(4, 22, 38, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={3} />
                    <text x={669} y={388} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
                      MODO B · LLAVES & WALLETS
                    </text>
                    <text x={669} y={422} textAnchor="middle" fontFamily={FONTS.body} fontSize={19} fill={COLORS.textSecondary}>
                      Aisladas por HKDF-SHA3
                    </text>

                    {[
                      { k: 'BIP-39', d: '12 / 24 palabras mnemónicas', c: COLORS.layerCommerce },
                      { k: 'BIP-32', d: 'Wallets HD secp256k1', c: COLORS.layerMatrix },
                      { k: 'SLIP-0010', d: 'Derivación Ed25519', c: COLORS.layerPhysical },
                      { k: 'X25519', d: 'Intercambio Diffie-Hellman', c: COLORS.layerBioTeal },
                      { k: 'AES-256-GCM', d: 'Cifrado simétrico AEAD', c: COLORS.layerBio },
                    ].map((fmt, idx) => (
                      <g key={fmt.k}>
                        <rect x={512} y={460 + idx * 102} width={314} height={82} rx={16} fill="rgba(255,255,255,0.04)" stroke={fmt.c} strokeWidth={2} />
                        <text x={534} y={494 + idx * 102} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={fmt.c}>
                          {fmt.k}
                        </text>
                        <text x={534} y={526 + idx * 102} fontFamily={FONTS.body} fontSize={18} fill={COLORS.textPrimary}>
                          {fmt.d}
                        </text>
                      </g>
                    ))}
                  </g>
                </>
              );
            })()}
          </svg>
        )}
      </div>

      <SafeFooterCard
        label={activeBeat.footerLabel}
        value={activeBeat.footerValue}
        accent={activeAccent}
        beatProgress={activeProgress}
        beatLocalFrame={frame - activeBeat.startFrame}
      />
    </AbsoluteFill>
  );
};
