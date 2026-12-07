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

export const Ep3Act3QuadkeyTiers: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[2];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bQuad = getBeatState(frame, 'ep3_s3_quadkey_u64', TIMELINE.beats);
  const bT12 = getBeatState(frame, 'ep3_s3_t1_t2', TIMELINE.beats);
  const bT3 = getBeatState(frame, 'ep3_s3_t3_reef', TIMELINE.beats);
  const bT4 = getBeatState(frame, 'ep3_s3_t4_face_to_face', TIMELINE.beats);
  const bMix = getBeatState(frame, 'ep3_s3_master_mix', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 03/04"
        architectVersion={TIMELINE.architectVersion}
        totalLabel="09:00"
        actLabels={ACT_LABELS}
        sceneIndex={2}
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
        {/* 3.1: Morton Quadkey u64 */}
        {id === 'ep3_s3_quadkey_u64' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bQuad.fadeIn }}>
            <rect x={80} y={76} width={1632} height={600} rx={30} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={2.8} />
            <text x={W / 2} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              CODIFICACIÓN MORTON QUADKEY EN U64 (ZOOM 0..=30 · 60 BITS EXACTOS)
            </text>

            {/* Fractal grid subdivision */}
            {[
              { lvl: 'z = 1', px: 160, s: 260, c: COLORS.layerPhysical },
              { lvl: 'z = 7', px: 560, s: 260, c: COLORS.layerBioTeal },
              { lvl: 'z = 14', px: 960, s: 260, c: COLORS.layerMatrix },
              { lvl: 'z = 30', px: 1360, s: 260, c: COLORS.layerCommerce },
            ].map((g, gi) => (
              <g key={g.lvl} transform={`translate(${g.px}, 196)`}>
                <rect x={0} y={0} width={g.s} height={g.s} rx={18} fill={`${g.c}12`} stroke={g.c} strokeWidth={2.5} />
                {Array.from({ length: gi + 2 }, (_, k) => (
                  <g key={k}>
                    <line x1={(g.s / (gi + 2)) * k} y1={0} x2={(g.s / (gi + 2)) * k} y2={g.s} stroke={`${g.c}66`} strokeWidth={1.5} />
                    <line x1={0} y1={(g.s / (gi + 2)) * k} x2={g.s} y2={(g.s / (gi + 2)) * k} stroke={`${g.c}66`} strokeWidth={1.5} />
                  </g>
                ))}
                <text x={g.s / 2} y={g.s + 42} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={g.c}>
                  {g.lvl}
                </text>
              </g>
            ))}

            <rect x={160} y={534} width={1472} height={98} rx={18} fill="rgba(2, 12, 22, 0.96)" stroke={COLORS.layerPhysical} strokeWidth={2.2} />
            <text x={W / 2} y={592} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.textPrimary}>
              quadkey = (quadkey &lt;&lt; 2) | (by &lt;&lt; 1) | bx → 30 niveles × 2 bits = 60 bits en u64
            </text>
          </svg>
        )}

        {/* 3.2: T1_ORBIT & T2_COASTAL */}
        {id === 'ep3_s3_t1_t2' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bT12.fadeIn }}>
            <rect x={90} y={96} width={760} height={548} rx={28} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={470} y={160} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerPhysical}>
              TIER 1 · T1_ORBIT
            </text>
            <text x={470} y={248} textAnchor="middle" fontFamily={FONTS.mono} fontSize={62} fontWeight={900} fill={COLORS.textPrimary}>
              128 BITS
            </text>
            <text x={470} y={310} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={800} fill={COLORS.layerPhysical}>
              Zoom 0.0 .. 6.999 (&gt; 313 km)
            </text>
            <rect x={144} y={356} width={652} height={224} rx={20} fill="rgba(0, 229, 255, 0.08)" stroke={COLORS.layerPhysical} strokeWidth={2} />
            <text x={470} y={422} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.textPrimary}>
              BLAKE3-128 + HKDF-SHA3-256
            </text>
            <text x={470} y={474} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
              Mínimo 32 fragmentos de marea · Nonces e IDs rápidos
            </text>
            <text x={470} y={528} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.layerMatrix}>
              BIP-39: 12 palabras (16 bytes)
            </text>

            <rect x={942} y={96} width={760} height={548} rx={28} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={1322} y={160} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerMatrix}>
              TIER 2 · T2_COASTAL
            </text>
            <text x={1322} y={248} textAnchor="middle" fontFamily={FONTS.mono} fontSize={62} fontWeight={900} fill={COLORS.textPrimary}>
              256 BITS
            </text>
            <text x={1322} y={310} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={800} fill={COLORS.layerMatrix}>
              Zoom 7.0 .. 13.999 (4.9 km .. 313 km)
            </text>
            <rect x={996} y={356} width={652} height={224} rx={20} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerMatrix} strokeWidth={2} />
            <text x={1322} y={422} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.textPrimary}>
              BLAKE3-256 + SHA3-256 + HKDF
            </text>
            <text x={1322} y={474} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
              Mínimo 64 fragmentos · AES-256, Ed25519, X25519
            </text>
            <text x={1322} y={528} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.layerCommerce}>
              BIP-39: 24 palabras (32 bytes estándar)
            </text>
          </svg>
        )}

        {/* 3.3: T3_REEF (384-bit + Argon2id 16MiB) */}
        {id === 'ep3_s3_t3_reef' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bT3.fadeIn }}>
            <rect x={140} y={84} width={1512} height={580} rx={34} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={3} />
            <text x={W / 2} y={156} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerCommerce}>
              TIER 3 · T3_REEF · ZOOM 14.0 .. 19.999 (76 m .. 4.9 km)
            </text>
            <text x={W / 2} y={266} textAnchor="middle" fontFamily={FONTS.mono} fontSize={84} fontWeight={900} fill={COLORS.textPrimary}>
              384 BITS (48 BYTES)
            </text>
            <rect x={240} y={328} width={1312} height={248} rx={24} fill="rgba(255, 184, 0, 0.10)" stroke={COLORS.layerCommerce} strokeWidth={2.5} />
            <text x={W / 2} y={400} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerMatrix}>
              SHA3-384 + BLAKE3-384 XOF + Argon2id(16 MiB, t=2, p=1)
            </text>
            <text x={W / 2} y={462} textAnchor="middle" fontFamily={FONTS.body} fontSize={26} fill={COLORS.textPrimary}>
              Escala de calles, locales, arrecifes y cardúmenes con salt (pulse_hash || quadkey_u64)
            </text>
            <text x={W / 2} y={518} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fill={COLORS.layerPhysical}>
              Endurecimiento de memoria contra GPUs y ASICs
            </text>
          </svg>
        )}

        {/* 3.4: T4_FACE_TO_FACE (512-bit + Argon2id 64MiB + 0.58mm/px) */}
        {id === 'ep3_s3_t4_face_to_face' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bT4.fadeIn }}>
            <rect x={140} y={76} width={1512} height={600} rx={34} fill="rgba(16, 8, 28, 0.94)" stroke={COLORS.layerBio} strokeWidth={3.5} />
            <text x={W / 2} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerBio}>
              TIER 4 · T4_FACE_TO_FACE · ZOOM 20.0 .. 30.0
            </text>
            <text x={W / 2} y={258} textAnchor="middle" fontFamily={FONTS.mono} fontSize={86} fontWeight={900} fill={COLORS.layerCommerce}>
              512 BITS (64 BYTES)
            </text>
            <text x={W / 2} y={322} textAnchor="middle" fontFamily={FONTS.mono} fontSize={25} fontWeight={900} fill={COLORS.layerMatrix}>
              PRECISIÓN CARA A CARA: 1 PX EN z=28 ≈ 0.58 MILÍMETROS
            </text>
            <rect x={240} y={366} width={1312} height={242} rx={24} fill="rgba(168, 85, 247, 0.14)" stroke={COLORS.layerBio} strokeWidth={2.5} />
            <text x={W / 2} y={438} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.textPrimary}>
              SHA3-512 + BLAKE3-512 XOF + Argon2id(64 MiB, t=3, p=1)
            </text>
            <text x={W / 2} y={502} textAnchor="middle" fontFamily={FONTS.body} fontSize={26} fill={COLORS.textPrimary}>
              Margen simétrico post-cuántico + micro-cursor completo + latidos humanos
            </text>
            <text x={W / 2} y={556} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fill={COLORS.layerCommerce}>
              MASTER KEY / ARCHITECT KEY · MÁXIMA FORTALEZA DEL PROTOCOLO
            </text>
          </svg>
        )}

        {/* 3.5: 4 Independent Inputs in MASTER_MIX */}
        {id === 'ep3_s3_master_mix' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bMix.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
              CUATRO DEFENSAS INDEPENDIENTES EN BLAKE3_XOF (MASTER_MIX)
            </text>
            {[
              { n: '1. WaveFieldVector', v: '64 B del planeta en (lat, lon, zoom, tick)', c: COLORS.layerPhysical, y: 140 },
              { n: '2. Interactive Picks', v: 'Capturas 1 dígito/segundo del jugador', c: COLORS.layerCommerce, y: 274 },
              { n: '3. ClientEntropy', v: 'Cursor (dx, dy), zoom LSB y WebCrypto 32B', c: COLORS.layerBio, y: 408 },
              { n: '4. Kernel OsRng Bytes', v: 'CSPRNG fresco anti-reproducción histórica', c: COLORS.layerMatrix, y: 542 },
            ].map((inp) => (
              <g key={inp.n} transform={`translate(90, ${inp.y})`}>
                <rect x={0} y={0} width={880} height={108} rx={18} fill={`${inp.c}12`} stroke={inp.c} strokeWidth={2.5} />
                <text x={32} y={44} fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={inp.c}>
                  {inp.n}
                </text>
                <text x={32} y={82} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                  {inp.v}
                </text>
                <line x1={886} y1={54} x2={1140} y2={384 - inp.y} stroke={inp.c} strokeWidth={3} />
              </g>
            ))}

            <rect x={1140} y={200} width={572} height={370} rx={28} fill="rgba(4, 20, 36, 0.96)" stroke={COLORS.layerCommerce} strokeWidth={3.5} />
            <circle cx={1426} cy={334} r={66 + hb * 8} fill="rgba(255, 184, 0, 0.14)" stroke={COLORS.layerCommerce} strokeWidth={3} />
            <text x={1426} y={344} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerCommerce}>
              MASTER_MIX
            </text>
            <text x={1426} y={448} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
              Salt: pulse_hash || quadkey_u64
            </text>
            <text x={1426} y={498} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerMatrix}>
              ✓ Invulnerable a scraping pasado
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
