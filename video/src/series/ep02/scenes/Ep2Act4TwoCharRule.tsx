import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  clamp01,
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
const ACT_LABELS = ['ACTO 1 · MAREA', 'ACTO 2 · WEBHOOKS', 'ACTO 3 · SIMBIONTES', 'ACTO 4 · REGLA 2-CHAR', 'ACTO 5 · PING & KRAKEN'];

const SAMPLE_HEX = 'b4c9e2a1f083d712c940a3be771122fe98345109ab7c6d12ef34aa0199cc4810';

export const Ep2Act4TwoCharRule: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[3];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bSha = getBeatState(frame, 'ep2_s4_sha3_pipeline', TIMELINE.beats);
  const bCut = getBeatState(frame, 'ep2_s4_twochar_cut', TIMELINE.beats);
  const bIrr = getBeatState(frame, 'ep2_s4_irreversible', TIMELINE.beats);
  const bUnb = getBeatState(frame, 'ep2_s4_unbiasing', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 02/04"
        architectVersion={TIMELINE.architectVersion}
        totalLabel="09:00"
        actLabels={ACT_LABELS}
        sceneIndex={3}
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
        {/* 4.1: SHA3-256 Domain Separated Pipeline */}
        {id === 'ep2_s4_sha3_pipeline' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bSha.fadeIn }}>
            <rect x={80} y={84} width={1632} height={580} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={W / 2} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
              PASO 1 · DIGESTIÓN SHA3-256 CON SEPARACIÓN DE DOMINIO
            </text>

            {[
              { k: 'PREFIX', v: '"DIGITALTERRAKEY:ARCH:v1:TIDE_EVENT"', c: COLORS.layerPhysical, x: 140 },
              { k: 'ORIGEN + BYTES', v: 'source_id || event_bytes', c: COLORS.layerCommerce, x: 670 },
              { k: 'INSTANTE NS', v: 'fetched_at_ns (u64)', c: COLORS.layerBioTeal, x: 1200 },
            ].map((box) => (
              <g key={box.k} transform={`translate(${box.x}, 200)`}>
                <rect x={0} y={0} width={450} height={138} rx={18} fill={`${box.c}12`} stroke={box.c} strokeWidth={2.2} />
                <text x={225} y={48} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={box.c}>
                  {box.k}
                </text>
                <text x={225} y={96} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
                  {box.v}
                </text>
              </g>
            ))}

            <text x={W / 2} y={410} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerMatrix}>
              ↓ SHA3-256 (32 bytes = 64 caracteres hex) ↓
            </text>

            <rect x={140} y={452} width={1512} height={134} rx={20} fill="rgba(2, 12, 22, 0.96)" stroke={COLORS.layerMatrix} strokeWidth={2.8} />
            <text x={W / 2} y={512} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={800} fill={COLORS.layerMatrix}>
              {SAMPLE_HEX}
            </text>
            <text x={W / 2} y={556} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
              Cada evento produce exactamente 256 bits en minúsculas [0-9a-f]
            </text>
          </svg>
        )}

        {/* 4.2: Deterministic 2-char extraction rule */}
        {id === 'ep2_s4_twochar_cut' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bCut.fadeIn }}>
            {(() => {
              const chars = SAMPLE_HEX.slice(0, 32).split('');
              return (
                <>
                  <rect x={68} y={64} width={1656} height={636} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.8} />
                  <text x={W / 2} y={122} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
                    EXTRACCIÓN DETERMINISTA DE 2 CARACTERES (IZQUIERDA → DERECHA)
                  </text>

                  {/* First 16 hex cells visible */}
                  {chars.slice(0, 16).map((ch, idx) => {
                    const isAlphaPick = idx === 0; // 'b'
                    const isDigitPick = idx === 1; // '4'
                    const c = isDigitPick ? COLORS.layerPhysical : isAlphaPick ? COLORS.layerCommerce : COLORS.textMuted;
                    const active = isAlphaPick || isDigitPick;
                    const x = 148 + idx * 94;
                    return (
                      <g key={idx}>
                        <rect x={x} y={178} width={80} height={96} rx={14} fill={active ? `${c}26` : 'rgba(255,255,255,0.04)'} stroke={active ? c : 'rgba(255,255,255,0.14)'} strokeWidth={active ? 3.5 : 1.5} />
                        <text x={x + 40} y={240} textAnchor="middle" fontFamily={FONTS.mono} fontSize={38} fontWeight={900} fill={active ? c : COLORS.textSecondary}>
                          {ch}
                        </text>
                        {isAlphaPick && (
                          <text x={x + 40} y={306} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fontWeight={900} fill={COLORS.layerCommerce}>
                            1ra [a-f]
                          </text>
                        )}
                        {isDigitPick && (
                          <text x={x + 40} y={306} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fontWeight={900} fill={COLORS.layerPhysical}>
                            1er [0-9]
                          </text>
                        )}
                      </g>
                    );
                  })}

                  <rect x={220} y={368} width={1352} height={272} rx={24} fill="rgba(2, 12, 22, 0.96)" stroke={COLORS.layerCommerce} strokeWidth={3} />
                  <text x={520} y={448} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
                    char_1 = '4' (10 dígitos)
                  </text>
                  <text x={520} y={502} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
                    char_2 = 'b' (6 letras a..f)
                  </text>
                  <text x={520} y={562} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
                    Respaldo fijo: digest[0]%10 &amp; digest[1]%6
                  </text>

                  <rect x={1020} y={404} width={450} height={196} rx={22} fill="rgba(0, 255, 157, 0.14)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                  <text x={1245} y={462} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerMatrix}>
                    TWOCHARFRAGMENT
                  </text>
                  <text x={1245} y={548} textAnchor="middle" fontFamily={FONTS.mono} fontSize={78} fontWeight={900} fill={COLORS.textPrimary}>
                    &quot;4b&quot;
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 4.3: 96.87% Discarded & Irreversible */}
        {id === 'ep2_s4_irreversible' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bIrr.fadeIn }}>
            <rect x={80} y={76} width={1632} height={600} rx={30} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerAlert} strokeWidth={2.8} />
            <text x={W / 2} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerAlert}>
              IRREVERSIBILIDAD MATEMÁTICA · &gt; 96.8% DESCARTADO
            </text>

            {/* Progress bar comparing 256 bits vs 5.907 bits */}
            <text x={156} y={220} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.textSecondary}>
              HASH SHA3-256 ORIGINAL (256 bits · 64 hex)
            </text>
            <rect x={156} y={244} width={1480} height={74} rx={14} fill="rgba(255, 59, 92, 0.18)" stroke={COLORS.layerAlert} strokeWidth={2.5} />
            <rect x={156} y={244} width={64} height={74} rx={14} fill={COLORS.layerMatrix} />
            <text x={920} y={291} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerAlert}>
              96.87% ELIMINADO DEL SERVIDOR
            </text>

            <rect x={156} y={388} width={700} height={224} rx={22} fill="rgba(0, 255, 157, 0.1)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
            <text x={506} y={452} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              ENTROPÍA RETENIDA
            </text>
            <text x={506} y={522} textAnchor="middle" fontFamily={FONTS.mono} fontSize={44} fontWeight={900} fill={COLORS.textPrimary}>
              60 estados (~5.907 bits)
            </text>
            <text x={506} y={576} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
              Solo 10 × 6 combinaciones ASCII posibles
            </text>

            <rect x={916} y={388} width={720} height={224} rx={22} fill="rgba(0, 229, 255, 0.1)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
            <text x={1276} y={452} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
              PROTECCIÓN ANTI-INVERSIÓN
            </text>
            <text x={1276} y={512} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fontWeight={700} fill={COLORS.textPrimary}>
              Imposible reconstruir noticia, webhook
            </text>
            <text x={1276} y={556} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fontWeight={700} fill={COLORS.textPrimary}>
              o transacción comercial desde &quot;4b&quot;
            </text>
          </svg>
        )}

        {/* 4.4: Unbiasing via BLAKE3 + HKDF-SHA3 */}
        {id === 'ep2_s4_unbiasing' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bUnb.fadeIn }}>
            <rect x={80} y={84} width={1632} height={580} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={W / 2} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
              ELIMINACIÓN TOTAL DE SESGO MODULAR (60 ESTADOS → 256 BITS UNIFORMES)
            </text>

            <rect x={140} y={208} width={450} height={360} rx={22} fill="rgba(255, 184, 0, 0.1)" stroke={COLORS.layerCommerce} strokeWidth={2.5} />
            <text x={365} y={266} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerCommerce}>
              LOTES TIDE_BATCH
            </text>
            <text x={365} y={356} textAnchor="middle" fontFamily={FONTS.mono} fontSize={30} fontWeight={900} fill={COLORS.textPrimary}>
              4b · 7f · 0a · 9c · 2d
            </text>
            <text x={365} y={422} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
              Mín. 32 a 64 fragmentos
            </text>
            <text x={365} y={462} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
              Jamás usados crudos
            </text>

            <line x1={596} y1={388} x2={684} y2={388} stroke={COLORS.layerMatrix} strokeWidth={4} />
            <rect x={688} y={208} width={430} height={360} rx={22} fill="rgba(0, 229, 255, 0.12)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
            <text x={903} y={266} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerPhysical}>
              EXTRACTOR CRIPTOGRÁFICO
            </text>
            <text x={903} y={356} textAnchor="middle" fontFamily={FONTS.mono} fontSize={28} fontWeight={900} fill={COLORS.textPrimary}>
              BLAKE3 + HKDF-SHA3
            </text>
            <text x={903} y={422} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
              Mezcla uniforme en potencia de 2
            </text>

            <line x1={1124} y1={388} x2={1208} y2={388} stroke={COLORS.layerMatrix} strokeWidth={4} />
            <rect x={1212} y={208} width={440} height={360} rx={22} fill="rgba(0, 255, 157, 0.14)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={1432} y={266} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerMatrix}>
              DISTRIBUCIÓN UNIFORME
            </text>
            <circle cx={1432} cy={386} r={54 + hb * 8} fill="rgba(0, 255, 157, 0.2)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={1432} y={396} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.textPrimary}>
              50.0% / 50.0%
            </text>
            <text x={1432} y={492} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
              Entropía apta para Ed25519 &amp; $DTK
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
