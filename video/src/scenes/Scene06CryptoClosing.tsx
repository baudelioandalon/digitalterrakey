import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import { AbyssBackground } from '../components/AbyssBackground';
import {
  clamp01,
  easeInOutCubic,
  easeOutBack,
  easeOutCubic,
  getActiveBeatForScene,
  getBeatState,
  pulse1Hz,
} from '../components/BeatHelpers';
import { LayerChrome } from '../components/LayerChrome';
import { P4EspejoSvgGroup } from '../components/P4EspejoMark';
import { SafeFooterCard } from '../components/SafeFooterCard';
import { TIMELINE } from '../timeline.generated';
import { COLORS, FONTS, SAFE_ZONE } from '../tokens';

const STAGE_W = SAFE_ZONE.contentWidth;
const STAGE_H = SAFE_ZONE.stageHeight;

export const Scene06CryptoClosing: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[5];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
  );
  const hb = pulse1Hz(frame);

  const bCoin = getBeatState(frame, 's6_coin');
  const bOpen = getBeatState(frame, 's6_opensource');
  const bOutro = getBeatState(frame, 's6_outro');

  const currentId = activeBeat.id;
  const activeAccent =
    currentId === 's6_opensource' ? COLORS.layerMatrix : COLORS.layerCommerce;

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
        {/* 6A: DigitalTerraKey Cryptocurrency ($DTK) v4.0.0 */}
        {currentId === 's6_coin' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bCoin.fadeIn }}
          >
            {(() => {
              const p = bCoin.progress;
              const cx = STAGE_W / 2;

              return (
                <>
                  {/* Radiant $DTK Emblem */}
                  <g transform={`translate(${cx}, 210) scale(${0.94 + hb * 0.08})`}>
                    <circle cx={0} cy={0} r={116} fill="rgba(255, 184, 0, 0.14)" stroke={COLORS.layerCommerce} strokeWidth={4} />
                    <circle cx={0} cy={0} r={92} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.5} strokeDasharray="8 6" />
                    <text x={0} y={8} textAnchor="middle" fontFamily={FONTS.display} fontSize={46} fontWeight={900} fill={COLORS.layerCommerce}>
                      $DTK
                    </text>
                    <text x={0} y={42} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fontWeight={800} fill={COLORS.layerMatrix}>
                      ARCHITECT:v4.0.0
                    </text>
                  </g>

                  {/* 3 Chained Verifiable Blocks */}
                  {[0, 1, 2].map((idx) => {
                    const bx = 114 + idx * 248;
                    const enter = easeOutCubic(clamp01((p - idx * 0.12) / 0.25));
                    return (
                      <g key={idx} opacity={enter}>
                        {idx < 2 && (
                          <line x1={bx + 188} y1={460} x2={bx + 248} y2={460} stroke={COLORS.layerCommerce} strokeWidth={4} />
                        )}
                        <rect x={bx} y={386} width={188} height={148} rx={20} fill="rgba(5, 22, 38, 0.94)" stroke={idx === 2 ? COLORS.layerCommerce : COLORS.layerPhysical} strokeWidth={3} />
                        <text x={bx + 94} y={428} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={idx === 2 ? COLORS.layerCommerce : COLORS.layerPhysical}>
                          BLOQUE #{idx + 101}
                        </text>
                        <text x={bx + 94} y={464} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fill={COLORS.layerMatrix}>
                          ✓ Merkle BLAKE3
                        </text>
                        <text x={bx + 94} y={496} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fill={COLORS.textSecondary}>
                          ✓ Firma Ed25519
                        </text>
                      </g>
                    );
                  })}

                  {/* Two Core Pillars: Anti-Sybil Zero-PII + DigitalPulseStream Continuity */}
                  <g opacity={easeOutCubic(clamp01((p - 0.35) / 0.25))}>
                    <rect x={82} y={594} width={748} height={172} rx={24} fill="rgba(0, 255, 157, 0.10)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
                    <text x={118} y={646} fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
                      🛡 DEFENSA ANTI-SYBIL · kyc_id_verified (0 PII)
                    </text>
                    <text x={118} y={690} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                      Un humano real, identidad validada vía FaceCheck HMAC
                    </text>
                    <text x={118} y={728} fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textSecondary}>
                      Wallets nativas BIP-39 / SLIP-0010 / BIP-32 desde el Core
                    </text>

                    <rect x={82} y={800} width={748} height={184} rx={24} fill="rgba(168, 85, 247, 0.12)" stroke={COLORS.layerBio} strokeWidth={2.5} />
                    <text x={118} y={852} fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerBioTeal}>
                      ♥ CONTINUIDAD CON DIGITALPULSESTREAM
                    </text>
                    <text x={118} y={898} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                      Cuando el pulso digital se apaga, contratos y wallets pueden
                    </text>
                    <text x={118} y={936} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                      activar protocolos de herencia verificables sin revelar PII
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 6B: Open Source Apache-2.0 & 3 Immutable Principles */}
        {currentId === 's6_opensource' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bOpen.fadeIn }}
          >
            {(() => {
              const p = bOpen.progress;
              const cx = STAGE_W / 2;
              const pillars = [
                {
                  title: '0 PII · CERO DATOS PERSONALES',
                  desc: 'Sin rostros, sin INE, sin secretos aduanales ni GPS privado',
                  color: COLORS.layerPhysical,
                  at: 0.16,
                },
                {
                  title: '0 RETENCIÓN DE SECRETOS',
                  desc: 'Modo Sigilo WASM + ZeroizeOnDrop + fail-closed 503',
                  color: COLORS.layerMatrix,
                  at: 0.38,
                },
                {
                  title: 'VERIFICABILIDAD MATEMÁTICA ABIERTA',
                  desc: 'Código público Apache-2.0 · spec_sha256 · Pruebas Merkle',
                  color: COLORS.layerCommerce,
                  at: 0.60,
                },
              ];

              return (
                <>
                  {/* Apache-2.0 Crest */}
                  <rect x={136} y={92} width={640} height={192} rx={28} fill="rgba(0, 255, 157, 0.12)" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                  <text x={cx} y={164} textAnchor="middle" fontFamily={FONTS.display} fontSize={46} fontWeight={900} fill={COLORS.textPrimary}>
                    OPEN SOURCE
                  </text>
                  <text x={cx} y={214} textAnchor="middle" fontFamily={FONTS.mono} fontSize={28} fontWeight={900} fill={COLORS.layerMatrix}>
                    LICENCIA APACHE-2.0
                  </text>
                  <text x={cx} y={254} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textSecondary}>
                    REGLAS INMUTABLES PARA CIENTÍFICOS, AUDITORES Y COMUNIDAD
                  </text>

                  {/* 3 Sequential Verified Pillars */}
                  {pillars.map((pil, idx) => {
                    const pop = easeOutBack(clamp01((p - pil.at) / 0.22));
                    const y = 344 + idx * 212;
                    return (
                      <g
                        key={pil.title}
                        opacity={clamp01(pop)}
                        transform={`translate(${(1 - clamp01(pop)) * 40}, 0)`}
                      >
                        <rect x={82} y={y} width={748} height={176} rx={24} fill="rgba(4, 20, 36, 0.95)" stroke={pil.color} strokeWidth={3} />
                        <circle cx={148} cy={y + 88} r={34} fill={`${pil.color}24`} stroke={pil.color} strokeWidth={3} />
                        <text x={148} y={y + 100} textAnchor="middle" fontFamily={FONTS.mono} fontSize={34} fontWeight={900} fill={pil.color}>
                          ✓
                        </text>
                        <text x={208} y={y + 72} fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={pil.color}>
                          {pil.title}
                        </text>
                        <text x={208} y={y + 116} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                          {pil.desc}
                        </text>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 6C: GRAND FINALE — Full 4-Layer Tower Pulsing at 1 Hz + EARTH<->HEART + DigitalTerraKey */}
        {currentId === 's6_outro' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bOutro.fadeIn }}
          >
            {(() => {
              const p = bOutro.progress;
              const cx = STAGE_W / 2;
              const pulseUpY = 630 - ((frame % 30) / 30) * 520;
              const heroIn = easeOutCubic(clamp01((p - 0.28) / 0.3));

              const stack = [
                { lbl: 'CAPA 4 · PROFUNDIDADES MATRIX · MERCADITOS · DAAS · $DTK', y: 120, c: COLORS.layerCommerce },
                { lbl: 'CAPA 3 · CORE RUST + WASM · ONDA 1 Hz · ZOOM T1–T4', y: 244, c: COLORS.layerMatrix },
                { lbl: 'CAPA 2 · MAREA DIGITAL · API MARCAS · 2-CHAR · KRAKENS', y: 368, c: COLORS.layerBioTeal },
                { lbl: 'CAPA 1 · BOYAS · FAROS AIS · PECES & DIGITALPULSESTREAM', y: 492, c: COLORS.layerPhysical },
              ];

              return (
                <>
                  {/* Vertical 1.0 Hz Light Beam Ascending Through All 4 Layers */}
                  <line x1={cx} y1={100} x2={cx} y2={620} stroke={`${COLORS.layerMatrix}44`} strokeWidth={8} />
                  <circle cx={cx} cy={pulseUpY} r={22 + hb * 12} fill={COLORS.layerMatrix} opacity={0.85} />

                  {/* Unified 4-Layer Tower */}
                  {stack.map((st, idx) => (
                    <g key={st.lbl}>
                      <rect
                        x={76 + idx * 14}
                        y={st.y}
                        width={760 - idx * 28}
                        height={94}
                        rx={20}
                        fill="rgba(4, 20, 36, 0.94)"
                        stroke={st.c}
                        strokeWidth={2.8}
                      />
                      <text x={cx} y={st.y + 56} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={st.c}>
                        {st.lbl}
                      </text>
                    </g>
                  ))}

                  {/* Final Hero Lockup: EARTH <-> HEART -> DigitalTerraKey */}
                  <g opacity={heroIn} transform={`translate(0, ${(1 - heroIn) * 30})`}>
                    <rect
                      x={64}
                      y={668}
                      width={784}
                      height={362}
                      rx={32}
                      fill="rgba(3, 16, 30, 0.96)"
                      stroke={COLORS.layerCommerce}
                      strokeWidth={3.5}
                    />
                    <text x={cx} y={718} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} letterSpacing={6} fill={COLORS.layerMatrix}>
                      EARTH  ↔  HEART  ·  1.0 Hz
                    </text>

                    <P4EspejoSvgGroup x={cx} y={778} size={88} eyeColor={COLORS.layerMatrix} />

                    <text
                      x={cx}
                      y={868}
                      textAnchor="middle"
                      fontFamily={FONTS.display}
                      fontSize={74}
                      fontWeight={900}
                      letterSpacing={-2}
                      fill={COLORS.textPrimary}
                    >
                      Digital
                      <tspan fill={COLORS.layerPhysical}>Terra</tspan>
                      <tspan fill={COLORS.layerMatrix}>Key</tspan>
                    </text>

                    <text x={cx} y={922} textAnchor="middle" fontFamily={FONTS.mono} fontSize={28} fontWeight={800} letterSpacing={2.5} fill={COLORS.layerCommerce}>
                      digitalterrakey.com
                    </text>

                    <text x={cx} y={978} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fill={COLORS.textSecondary}>
                      $DTK · DigitalPulseStream · ARCHITECT:v1.0.0 · Apache-2.0
                    </text>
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
