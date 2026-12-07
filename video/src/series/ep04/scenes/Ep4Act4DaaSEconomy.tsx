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
const ACT_LABELS = ['ACTO 1 · MATRIX 3D', 'ACTO 2 · 1RA PERSONA', 'ACTO 3 · MERCADITOS', 'ACTO 4 · DAAS & $DTK', 'ACTO 5 · APACHE & CIERRE'];

export const Ep4Act4DaaSEconomy: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[3];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bRadar = getBeatState(frame, 'ep4_s4_radar_niches', TIMELINE.beats);
  const bDaas = getBeatState(frame, 'ep4_s4_daas_endpoints', TIMELINE.beats);
  const bCons = getBeatState(frame, 'ep4_s4_dtk_consensus', TIMELINE.beats);
  const bCirc = getBeatState(frame, 'ep4_s4_circular_economy', TIMELINE.beats);
  const bInherit = getBeatState(frame, 'ep4_s4_pulse_inheritance', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 04/04"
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
        {/* 4.1: PresenceState::PhysicalOnly B2B Niche Radar */}
        {id === 'ep4_s4_radar_niches' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bRadar.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              RADAR DE NICHOS B2B · DETECCIÓN AUTOMÁTICA PHYSICAL_ONLY
            </text>
            {[
              { state: 'PhysicalAndDigital', desc: 'Existe en calle y tiene web/app activa', tag: 'Integrado + Webhook', c: COLORS.layerMatrix, x: 90 },
              { state: 'DigitalOnly', desc: 'Entidad nativa digital en marea abierta', tag: 'PelagicCloud / API', c: COLORS.layerPhysical, x: 644 },
              { state: 'PhysicalOnly', desc: 'Existe físicamente SIN web ni app aún', tag: 'ALERTA: missing_website', c: COLORS.layerCommerce, x: 1198 },
            ].map((s) => (
              <g key={s.state} transform={`translate(${s.x}, 140)`}>
                <rect x={0} y={0} width={508} height={520} rx={28} fill="rgba(4, 20, 36, 0.94)" stroke={s.c} strokeWidth={3} />
                <text x={254} y={66} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={s.c}>
                  {s.state}
                </text>
                <text x={254} y={248} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fontWeight={700} fill={COLORS.textPrimary}>
                  {s.desc}
                </text>
                <rect x={44} y={356} width={420} height={96} rx={18} fill={`${s.c}18`} stroke={s.c} strokeWidth={2.5} />
                <text x={254} y={414} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={s.c}>
                  {s.tag}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 4.2: DaaS Endpoints with Scoped API Keys */}
        {id === 'ep4_s4_daas_endpoints' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bDaas.fadeIn }}>
            <rect x={110} y={80} width={1572} height={600} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={142} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
              DATA-AS-A-SERVICE · API KEYS HASHED SHA-256 CON SCOPES
            </text>
            {[
              { ep: 'GET /v1/insights/heatmap?zoom=12', desc: 'Mapa de calor por Quadkey e intensidad de actividad', scope: 'heatmap_insights', c: COLORS.layerPhysical },
              { ep: 'GET /v1/insights/top-places?limit=5', desc: 'Top 5 plazas activas + alertas niche physical_only', scope: 'heatmap_insights', c: COLORS.layerCommerce },
              { ep: 'GET /v1/ping/currents', desc: 'Latencia global rtt_ms y fuerza marina current_knots', scope: 'public_read', c: COLORS.layerMatrix },
              { ep: 'POST /v1/data/api-keys', desc: 'Emisión comercial admin · hash SHA-256 sin guardar llave cruda', scope: 'admin x-api-key', c: COLORS.layerBio },
            ].map((item, i) => (
              <g key={item.ep} transform={`translate(160, ${192 + i * 116})`}>
                <rect x={0} y={0} width={1472} height={94} rx={18} fill={`${item.c}10`} stroke={item.c} strokeWidth={2.2} />
                <text x={28} y={38} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={item.c}>
                  {item.ep}
                </text>
                <text x={28} y={76} fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
                  {item.desc}
                </text>
                <rect x={1156} y={22} width={286} height={50} rx={12} fill="rgba(2, 12, 22, 0.96)" stroke={item.c} strokeWidth={1.8} />
                <text x={1299} y={54} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={900} fill={item.c}>
                  {item.scope}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 4.3: $DTK Cryptocurrency Consensus v4.0.0 */}
        {id === 'ep4_s4_dtk_consensus' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bCons.fadeIn }}>
            <rect x={90} y={80} width={1612} height={600} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={3} />
            <text x={W / 2} y={142} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              CRIPTOMONEDA NATIVA DIGITALTERRAKEY ($DTK) · ARCHITECT:v4.0.0
            </text>
            {[
              { n: 'PULSO ENCADENADO', v1: 'Bloques verifican PublicPulse', v2: 'Ed25519 + prev_pulse_hash', c: COLORS.layerPhysical, x: 140 },
              { n: 'PRUEBAS MERKLE BLAKE3', v1: 'Inclusión ligera de Boyas', v2: 'verificable on-chain', c: COLORS.layerMatrix, x: 676 },
              { n: 'ANTI-SYBIL 0 PII', v1: 'FaceCheck kyc_id_verified', v2: 'frena bots sin rostros ni INE', c: COLORS.layerBio, x: 1212 },
            ].map((p) => (
              <g key={p.n} transform={`translate(${p.x}, 206)`}>
                <rect x={0} y={0} width={440} height={260} rx={22} fill={`${p.c}12`} stroke={p.c} strokeWidth={2.5} />
                <text x={220} y={64} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={p.c}>
                  {p.n}
                </text>
                <text x={220} y={142} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                  {p.v1}
                </text>
                <text x={220} y={182} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textSecondary}>
                  {p.v2}
                </text>
              </g>
            ))}
            <rect x={280} y={520} width={1232} height={106} rx={22} fill="rgba(255, 184, 0, 0.14)" stroke={COLORS.layerCommerce} strokeWidth={3} />
            <text x={W / 2} y={584} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerCommerce}>
              Moneda de cambio nativa + cuentas derivadas BIP-39 / BIP-32 / SLIP-0010
            </text>
          </svg>
        )}

        {/* 4.4: Full $DTK Circular Real Economy Flow */}
        {id === 'ep4_s4_circular_economy' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bCirc.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              ECONOMÍA CIRCULAR REAL INCRUSTADA EN $DTK
            </text>
            {[
              { k: 'RECOMPENSA SONDEADOR', v: '+2.5 $DTK', x: 300, y: 210, c: COLORS.layerMatrix },
              { k: 'COMPRAS EN MERCADITOS', v: '12.5 $DTK', x: 300, y: 570, c: COLORS.layerCommerce },
              { k: 'ANUNCIOS EN (LAT, LON)', v: '4.0 $DTK', x: 1492, y: 210, c: COLORS.layerPhysical },
              { k: 'DAAS & STREAMS MARCAS', v: '95 – 250 $DTK', x: 1492, y: 570, c: COLORS.layerBio },
            ].map((node) => (
              <g key={node.k}>
                <line x1={node.x} y1={node.y} x2={W / 2} y2={390} stroke={node.c} strokeWidth={3} strokeDasharray="8 6" />
                <rect x={node.x - 210} y={node.y - 68} width={420} height={136} rx={22} fill="rgba(4, 20, 36, 0.96)" stroke={node.c} strokeWidth={2.5} />
                <text x={node.x} y={node.y - 12} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={node.c}>
                  {node.k}
                </text>
                <text x={node.x} y={node.y + 34} textAnchor="middle" fontFamily={FONTS.mono} fontSize={32} fontWeight={900} fill={COLORS.textPrimary}>
                  {node.v}
                </text>
              </g>
            ))}

            <circle cx={W / 2} cy={390} r={126 + hb * 10} fill="#041526" stroke={COLORS.layerCommerce} strokeWidth={4} />
            <circle cx={W / 2} cy={390} r={126 + hb * 10} fill="rgba(255, 184, 0, 0.14)" stroke={COLORS.layerCommerce} strokeWidth={4} />
            <text x={W / 2} y={386} textAnchor="middle" fontFamily={FONTS.mono} fontSize={48} fontWeight={900} fill={COLORS.layerCommerce}>
              $DTK
            </text>
            <text x={W / 2} y={428} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerMatrix}>
              MERKLE · ED25519
            </text>
          </svg>
        )}

        {/* 4.5: DigitalPulseStream Continuity & Crypto Inheritance */}
        {id === 'ep4_s4_pulse_inheritance' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bInherit.fadeIn }}>
            <rect x={90} y={80} width={1612} height={600} rx={30} fill="rgba(16, 6, 18, 0.94)" stroke={COLORS.layerAlert} strokeWidth={3} />
            <text x={W / 2} y={142} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerAlert}>
              DIGITALPULSESTREAM · CIERRE DIGITAL Y HERENCIA VERIFICABLE EN $DTK
            </text>
            <path d="M 160 320 L 420 320 L 450 220 L 480 410 L 510 320 L 720 320 L 745 268 L 770 364 L 795 320 L 980 320 L 998 302 L 1016 334 L 1034 320 L 1632 320" fill="none" stroke={COLORS.layerAlert} strokeWidth={5} />
            <text x={290} y={280} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.layerMatrix}>
              ACTIVO (1.0 Hz)
            </text>
            <text x={760} y={240} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.layerCommerce}>
              ATENUACIÓN
            </text>
            <text x={1340} y={286} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerAlert}>
              PULSO APAGADO · PULSE ENDED (0 PII)
            </text>

            {[
              { k: '1. CERO INVASIÓN', v1: 'Solo cambia el estado', v2: 'del fish_id pseudonimizado', c: COLORS.layerPhysical, x: 160 },
              { k: '2. CIERRE DE CUENTAS', v1: 'Notifica servicios y', v2: 'suscripciones autorizadas', c: COLORS.layerMatrix, x: 676 },
              { k: '3. HERENCIA EN $DTK', v1: 'Libera multisig y wallets', v2: 'BIP-32 a herederos', c: COLORS.layerCommerce, x: 1192 },
            ].map((b) => (
              <g key={b.k} transform={`translate(${b.x}, 430)`}>
                <rect x={0} y={0} width={440} height={190} rx={20} fill={`${b.c}12`} stroke={b.c} strokeWidth={2.2} />
                <text x={220} y={56} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={b.c}>
                  {b.k}
                </text>
                <text x={220} y={108} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                  {b.v1}
                </text>
                <text x={220} y={144} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
                  {b.v2}
                </text>
              </g>
            ))}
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
