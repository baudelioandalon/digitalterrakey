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

export const Ep4Act3MercaditosSurveys: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[2];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bMkt = getBeatState(frame, 'ep4_s3_mercaditos_live', TIMELINE.beats);
  const bChk = getBeatState(frame, 'ep4_s3_dtk_checkout', TIMELINE.beats);
  const bSurv = getBeatState(frame, 'ep4_s3_surveys_bridge', TIMELINE.beats);
  const bDist1 = getBeatState(frame, 'ep4_s3_six_distributions_1', TIMELINE.beats);
  const bDist2 = getBeatState(frame, 'ep4_s3_six_distributions_2', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 04/04"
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
        {/* 3.1: Real-time Digital Mercaditos vs WhatsApp statuses */}
        {id === 'ep4_s3_mercaditos_live' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bMkt.fadeIn }}>
            <rect x={80} y={84} width={660} height={580} rx={28} fill="rgba(255, 59, 92, 0.08)" stroke={COLORS.layerAlert} strokeWidth={2.8} />
            <text x={410} y={148} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerAlert}>
              ANTES · ESTADOS DE WHATSAPP
            </text>
            <text x={410} y={292} textAnchor="middle" fontFamily={FONTS.body} fontSize={27} fontWeight={800} fill={COLORS.textSecondary}>
              Desaparecen en 24 horas
            </text>
            <text x={410} y={356} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fill={COLORS.textMuted}>
              Sin catálogo abierto ni ubicación pública
            </text>
            <line x1={180} y1={240} x2={640} y2={410} stroke={COLORS.layerAlert} strokeWidth={5} />

            <line x1={748} y1={374} x2={838} y2={374} stroke={COLORS.layerCommerce} strokeWidth={5} />

            <rect x={844} y={84} width={868} height={580} rx={28} fill="rgba(255, 184, 0, 0.08)" stroke={COLORS.layerCommerce} strokeWidth={3} />
            <text x={1278} y={148} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              AHORA · MERCADITOS DIGITALES EN TIEMPO REAL
            </text>
            {[
              '✓ Visibles permanentemente en tu arrecife geográfico',
              '✓ Abiertos para compradores locales y turistas POV',
              '✓ Inventario conectado por webhook + compra en línea',
              '✓ Liquidación instantánea al productor en $DTK',
            ].map((line, i) => (
              <g key={line} transform={`translate(894, ${204 + i * 106})`}>
                <rect x={0} y={0} width={768} height={82} rx={16} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2} />
                <text x={28} y={50} fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                  {line}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 3.2: Real checkout settled natively in $DTK */}
        {id === 'ep4_s3_dtk_checkout' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bChk.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              COMPRAS Y VENTAS REALES LIQUIDADAS EN MONEDA NATIVA $DTK
            </text>
            {[
              { item: 'Café de Especialidad', shop: 'Barras y Fonditas Locales', price: '12.5 $DTK', x: 90, c: COLORS.layerCommerce },
              { item: 'Calzado y Textil', shop: 'Talleres de Colonia', price: '58 $DTK', x: 520, c: COLORS.layerPhysical },
              { item: 'Electrónica & Kits', shop: 'Distribuidores Verificados', price: '185 $DTK', x: 950, c: COLORS.layerMatrix },
              { item: 'Canasta y Antojitos', shop: 'Mercadito Barrial 24/7', price: '31 $DTK', x: 1380, c: COLORS.layerBioTeal },
            ].map((p) => (
              <g key={p.item} transform={`translate(${p.x}, 146)`}>
                <rect x={0} y={0} width={350} height={476} rx={26} fill="rgba(4, 20, 36, 0.94)" stroke={p.c} strokeWidth={3} />
                <text x={175} y={78} textAnchor="middle" fontFamily={FONTS.display} fontSize={28} fontWeight={900} fill={COLORS.textPrimary}>
                  {p.item}
                </text>
                <text x={175} y={136} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                  {p.shop}
                </text>
                <rect x={44} y={208} width={262} height={116} rx={20} fill={`${p.c}16`} stroke={p.c} strokeWidth={2.5} />
                <text x={175} y={280} textAnchor="middle" fontFamily={FONTS.mono} fontSize={36} fontWeight={900} fill={COLORS.layerCommerce}>
                  {p.price}
                </text>
                <text x={175} y={404} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.layerMatrix}>
                  ✓ Pago directo al comercio
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 3.3: Live Surveys & Real Data Bridge (0 PII) */}
        {id === 'ep4_s3_surveys_bridge' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bSurv.fadeIn }}>
            <rect x={110} y={84} width={1572} height={580} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={150} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
              ENCUESTAS VIVAS E INTELIGENCIA ESTADÍSTICA CON DATOS REALES (0 PII)
            </text>
            {[
              { k: 'ENTRADAS REALES', v: 'Conteos de visitas en arrecifes + tiempos de espera + compras $DTK', c: COLORS.layerCommerce },
              { k: 'PRIVACIDAD ESTRICTA', v: 'Agregación estadística anónima sin rastrear personas ni nombres', c: COLORS.layerBio },
              { k: '6 MODELOS PROBABILÍSTICOS', v: 'Bernoulli · Binomial · Poisson (Discretas) | Exponencial · Normal · Uniforme (Continuas)', c: COLORS.layerMatrix },
            ].map((row, i) => (
              <g key={row.k} transform={`translate(170, ${210 + i * 144})`}>
                <rect x={0} y={0} width={1452} height={116} rx={20} fill={`${row.c}12`} stroke={row.c} strokeWidth={2.4} />
                <text x={34} y={48} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={row.c}>
                  {row.k}
                </text>
                <text x={34} y={90} fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                  {row.v}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 3.4: 3 Discrete Probability Distributions (Bernoulli, Binomial, Poisson) */}
        {id === 'ep4_s3_six_distributions_1' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bDist1.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
              ENCUESTAS DISCRETAS EN VIVO · BERNOULLI · BINOMIAL · POISSON
            </text>
            {[
              {
                name: '1. BERNOULLI(p)',
                role: '¿Compra o vota Sí un visitante?',
                metric: 'p = 0.64 (Sí) / 0.36 (No)',
                bars: [0.64, 0.36],
                x: 90,
                c: COLORS.layerPhysical,
              },
              {
                name: '2. BINOMIAL(n=10, p)',
                role: 'Éxitos en lote de 10 clientes',
                metric: 'Pico esperado k = 6 de 10',
                bars: [0.1, 0.25, 0.55, 0.9, 0.68, 0.32, 0.14],
                x: 644,
                c: COLORS.layerMatrix,
              },
              {
                name: '3. POISSON(λ)',
                role: 'Llegadas por hora al mercadito',
                metric: 'λ = 4.2 arribos/h',
                bars: [0.22, 0.52, 0.85, 0.95, 0.7, 0.42, 0.2],
                x: 1198,
                c: COLORS.layerCommerce,
              },
            ].map((d) => (
              <g key={d.name} transform={`translate(${d.x}, 140)`}>
                <rect x={0} y={0} width={508} height={530} rx={26} fill="rgba(4, 20, 36, 0.94)" stroke={d.c} strokeWidth={3} />
                <text x={254} y={62} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={d.c}>
                  {d.name}
                </text>
                <text x={254} y={108} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textPrimary}>
                  {d.role}
                </text>
                {/* Clean vertical bars */}
                {d.bars.map((val, bi) => {
                  const bw = Math.floor(360 / d.bars.length) - 12;
                  const bx = 74 + bi * (bw + 12);
                  const bh = val * 220 * (0.9 + hb * 0.1);
                  return (
                    <rect key={bi} x={bx} y={396 - bh} width={bw} height={bh} rx={6} fill={d.c} opacity={0.85} />
                  );
                })}
                <text x={254} y={468} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={d.c}>
                  {d.metric}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 3.5: 3 Continuous Probability Distributions (Exponential, Normal, Uniform Ed25519) */}
        {id === 'ep4_s3_six_distributions_2' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bDist2.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              ENCUESTAS CONTINUAS Y MUESTREO IMPARCIAL ED25519
            </text>
            {[
              {
                name: '4. EXPONENCIAL(λ)',
                role: 'Tiempo de espera entre pedidos',
                metric: 'E[T] = 1/λ · Detección de filas',
                path: 'M 70 200 Q 150 370 438 394',
                x: 90,
                c: COLORS.layerPhysical,
              },
              {
                name: '5. NORMAL (μ, σ)',
                role: 'Duración de atención y servicio',
                metric: 'μ = 4.5 min · σ = 1.1 min',
                path: 'M 70 394 C 150 394 190 190 254 190 C 318 190 358 394 438 394',
                x: 644,
                c: COLORS.layerBio,
              },
              {
                name: '6. UNIFORME ED25519',
                role: 'Muestras y sorteos verificables',
                metric: 'Densidad plana sobre [0,1] vía pulsos',
                path: 'M 90 240 L 418 240 L 418 394 L 90 394 Z',
                x: 1198,
                c: COLORS.layerMatrix,
              },
            ].map((d) => (
              <g key={d.name} transform={`translate(${d.x}, 140)`}>
                <rect x={0} y={0} width={508} height={530} rx={26} fill="rgba(4, 20, 36, 0.94)" stroke={d.c} strokeWidth={3} />
                <text x={254} y={62} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={d.c}>
                  {d.name}
                </text>
                <text x={254} y={108} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textPrimary}>
                  {d.role}
                </text>
                <line x1={60} y1={394} x2={448} y2={394} stroke="rgba(255,255,255,0.22)" strokeWidth={2} />
                <path d={d.path} fill={`${d.c}22`} stroke={d.c} strokeWidth={4} />
                <text x={254} y={468} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={d.c}>
                  {d.metric}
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
