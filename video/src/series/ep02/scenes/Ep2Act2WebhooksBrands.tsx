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
const ACT_LABELS = ['ACTO 1 · MAREA', 'ACTO 2 · WEBHOOKS', 'ACTO 3 · SIMBIONTES', 'ACTO 4 · REGLA 2-CHAR', 'ACTO 5 · PING & KRAKEN'];

export const Ep2Act2WebhooksBrands: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[1];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bHook = getBeatState(frame, 'ep2_s2_webhooks_get_post', TIMELINE.beats);
  const bLink = getBeatState(frame, 'ep2_s2_self_links', TIMELINE.beats);
  const bBrands = getBeatState(frame, 'ep2_s2_brands_api', TIMELINE.beats);
  const bMulti = getBeatState(frame, 'ep2_s2_multi_reefs', TIMELINE.beats);
  const bVal = getBeatState(frame, 'ep2_s2_stream_value', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 02/04"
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
        {/* 2.1: Verified Webhooks & GET/POST mutual verification */}
        {id === 'ep2_s2_webhooks_get_post' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bHook.fadeIn }}>
            {(() => {
              const flow = (frame * 5) % 420;
              const nodes = [
                { title: 'APLICACIÓN MÓVIL', sub: 'SDK + Scoped API Key', x: 110, y: 180, c: COLORS.layerPhysical },
                { title: 'SITIO WEB / TIENDA', sub: 'Webhook HMAC-SHA256', x: 1210, y: 180, c: COLORS.layerCommerce },
                { title: 'BASE DE DATOS REAL', sub: 'Consultas GET/POST Verificadas', x: 660, y: 500, c: COLORS.layerMatrix },
              ];
              return (
                <>
                  <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2} fill={COLORS.layerCommerce}>
                    COMUNICACIÓN INTERNA VERIFICADA · WEBHOOKS + GET / POST
                  </text>

                  {/* Bidirectional encrypted highways */}
                  <line x1={340} y1={240} x2={1430} y2={240} stroke={COLORS.layerCommerce} strokeWidth={4} strokeDasharray="12 8" strokeDashoffset={-flow} />
                  <line x1={340} y1={264} x2={1430} y2={264} stroke={COLORS.layerMatrix} strokeWidth={3} strokeDasharray="10 8" strokeDashoffset={flow} />
                  <line x1={340} y1={285} x2={890} y2={530} stroke={COLORS.layerPhysical} strokeWidth={3.5} strokeDasharray="10 8" strokeDashoffset={-flow} />
                  <line x1={1430} y1={285} x2={890} y2={530} stroke={COLORS.layerCommerce} strokeWidth={3.5} strokeDasharray="10 8" strokeDashoffset={flow} />

                  {/* Protocol labels on paths */}
                  <rect x={710} y={196} width={372} height={46} rx={12} fill="rgba(4, 18, 34, 0.96)" stroke={COLORS.layerCommerce} strokeWidth={2} />
                  <text x={896} y={226} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.layerCommerce}>
                    POST Webhook (HMAC ±60 s)
                  </text>

                  <rect x={360} y={396} width={280} height={42} rx={10} fill="rgba(4, 18, 34, 0.96)" stroke={COLORS.layerPhysical} strokeWidth={2} />
                  <text x={500} y={423} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerPhysical}>
                    GET · x-api-key (SHA-256)
                  </text>

                  <rect x={1130} y={396} width={290} height={42} rx={10} fill="rgba(4, 18, 34, 0.96)" stroke={COLORS.layerMatrix} strokeWidth={2} />
                  <text x={1275} y={423} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerMatrix}>
                    POST · Firma + ACK 202
                  </text>

                  {nodes.map((n) => (
                    <g key={n.title} transform={`translate(${n.x}, ${n.y})`}>
                      <rect x={0} y={0} width={472} height={154} rx={24} fill="rgba(4, 20, 36, 0.96)" stroke={n.c} strokeWidth={3} />
                      <circle cx={42} cy={52} r={10} fill={n.c} />
                      <text x={68} y={60} fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={n.c}>
                        {n.title}
                      </text>
                      <text x={32} y={108} fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                        {n.sub}
                      </text>
                    </g>
                  ))}
                </>
              );
            })()}
          </svg>
        )}

        {/* 2.2: Autonomous Self-Generated Links */}
        {id === 'ep2_s2_self_links' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bLink.fadeIn }}>
            {(() => {
              const p = bLink.progress;
              const hubs = [
                { name: 'Mercadito Local', x: 320, y: 240, c: COLORS.layerCommerce },
                { name: 'Inventario SQL', x: 340, y: 540, c: COLORS.layerMatrix },
                { name: 'API Envíos', x: 896, y: 390, c: COLORS.layerPhysical },
                { name: 'Pasarela $DTK', x: 1440, y: 240, c: COLORS.layerBio },
                { name: 'FaceCheck 0 PII', x: 1440, y: 540, c: COLORS.layerBioTeal },
              ];
              const edges = [
                [0, 1, 'GET /stock'],
                [0, 2, 'POST /order'],
                [1, 2, 'Webhook Sync'],
                [2, 3, 'POST /settle'],
                [3, 4, 'Verify kyc_id'],
                [2, 4, 'Beacon Ed25519'],
              ] as const;

              return (
                <>
                  <rect x={68} y={56} width={1656} height={664} rx={28} fill="rgba(3, 18, 34, 0.92)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
                  <text x={W / 2} y={114} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
                    AUTO-ENLACES TOPOLÓGICOS GENERADOS EN VIVO
                  </text>

                  {edges.map(([i, j, lbl], idx) => {
                    const reveal = clamp01((p * 1.8 - idx * 0.14));
                    const a = hubs[i];
                    const b = hubs[j];
                    const mx = (a.x + b.x) / 2;
                    const my = (a.y + b.y) / 2;
                    return (
                      <g key={lbl} opacity={reveal}>
                        <line x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                        <rect x={mx - 94} y={my - 18} width={188} height={34} rx={8} fill="rgba(2, 12, 22, 0.95)" stroke={COLORS.layerCommerce} strokeWidth={1.6} />
                        <text x={mx} y={my + 6} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fontWeight={900} fill={COLORS.layerCommerce}>
                          {lbl}
                        </text>
                      </g>
                    );
                  })}

                  {hubs.map((h) => (
                    <g key={h.name} transform={`translate(${h.x}, ${h.y})`}>
                      <circle cx={0} cy={0} r={54 + hb * 6} fill="rgba(3, 20, 38, 0.96)" stroke={h.c} strokeWidth={3.5} />
                      <text x={0} y={8} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.textPrimary}>
                        {h.name}
                      </text>
                    </g>
                  ))}
                </>
              );
            })()}
          </svg>
        )}

        {/* 2.3: Registered Brands API */}
        {id === 'ep2_s2_brands_api' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bBrands.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              API OFICIAL DE MARCAS REGISTRADAS → MAREA COMERCIAL VIVA
            </text>
            {[
              { brand: 'DiDi / DiDi Comida', desc1: 'Flotas, zonas urbanas y', desc2: 'promociones geolocalizadas', col: COLORS.layerCommerce, x: 90 },
              { brand: 'Uber / Uber Eats', desc1: 'Corredores y webhooks', desc2: 'verificados sin PII', col: COLORS.layerPhysical, x: 644 },
              { brand: 'Coca-Cola & Comercios', desc1: 'Red de distribución y', desc2: 'tienditas locales en vivo', col: COLORS.layerAlert, x: 1198 },
            ].map((card) => (
              <g key={card.brand} transform={`translate(${card.x}, 146)`}>
                <rect x={0} y={0} width={508} height={360} rx={26} fill="rgba(4, 20, 36, 0.94)" stroke={card.col} strokeWidth={3} />
                <text x={254} y={64} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={card.col}>
                  {card.brand}
                </text>
                <rect x={36} y={96} width={436} height={116} rx={16} fill={`${card.col}14`} stroke={`${card.col}66`} strokeWidth={1.6} />
                <text x={254} y={134} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fontWeight={700} fill={COLORS.textPrimary}>
                  {card.desc1}
                </text>
                <text x={254} y={164} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fontWeight={700} fill={COLORS.textPrimary}>
                  {card.desc2}
                </text>
                <text x={254} y={196} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fill={COLORS.textSecondary}>
                  Scope: brand_stream_write · 0 PII clientes
                </text>
                <text x={254} y={262} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={COLORS.layerMatrix}>
                  ✓ Stream Verificado Ed25519
                </text>
                <text x={254} y={306} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.layerCommerce}>
                  Liquidación B2B en $DTK
                </text>
              </g>
            ))}

            <rect x={90} y={544} width={1616} height={134} rx={22} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerMatrix} strokeWidth={2.2} />
            <text x={W / 2} y={602} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              POST /v1/accounts/events + GET /v1/insights/top-places
            </text>
            <text x={W / 2} y={646} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textPrimary}>
              Cada marca entrega eventos georreferenciados verificados sin jamás exponer datos privados de sus compradores
            </text>
          </svg>
        )}

        {/* 2.4: Same Species / Brand inhabiting Multiple Reefs */}
        {id === 'ep2_s2_multi_reefs' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bMulti.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerBioTeal}>
              MISMA ENTIDAD · MISMA ESPECIE EN MÚLTIPLES ARRECIFES
            </text>
            {[
              { water: 'AGUA SALADA (Internet Abierto)', items: ['DiDi App Pública', 'Coca-Cola Web', 'Promociones Abiertas'], c: COLORS.layerPhysical, x: 90 },
              { water: 'AGUA DULCE (Redes Curadas)', items: ['DiDi Flota Certificada', 'Coca-Cola Logística', 'Analítica Académica'], c: COLORS.layerMatrix, x: 644 },
              { water: 'ESTUARIOS (Puentes API)', items: ['DiDi Comida Webhooks', 'Tienditas POS + $DTK', 'Gateway Aduanas 0 PII'], c: COLORS.layerCommerce, x: 1198 },
            ].map((reef) => (
              <g key={reef.water} transform={`translate(${reef.x}, 142)`}>
                <rect x={0} y={0} width={508} height={520} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={reef.c} strokeWidth={2.8} />
                <text x={254} y={58} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={reef.c}>
                  {reef.water}
                </text>
                {reef.items.map((it, idx) => (
                  <g key={it} transform={`translate(34, ${102 + idx * 126})`}>
                    <rect x={0} y={0} width={440} height={96} rx={16} fill={`${reef.c}12`} stroke={`${reef.c}66`} strokeWidth={2} />
                    <circle cx={40} cy={48} r={14 + hb * 3} fill={reef.c} />
                    <text x={74} y={56} fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                      {it}
                    </text>
                  </g>
                ))}
              </g>
            ))}

            {/* Cross-reef bridge lines */}
            <line x1={598} y1={340} x2={644} y2={340} stroke={COLORS.layerCommerce} strokeWidth={4} />
            <line x1={1152} y1={340} x2={1198} y2={340} stroke={COLORS.layerCommerce} strokeWidth={4} />
          </svg>
        )}

        {/* 2.5: Economic value settled in $DTK */}
        {id === 'ep2_s2_stream_value' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bVal.fadeIn }}>
            <rect x={120} y={96} width={1552} height={560} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={3} />
            <text x={W / 2} y={162} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerCommerce}>
              CONECTIVIDAD VERIFICADA + STREAMS COMERCIALES EN $DTK
            </text>
            {[
              { k: 'Webhook + Auto-Enlace', v1: 'Descubrimiento real entre', v2: 'tiendas, apps y DB', cost: 'Gratis / Verificado', x: 176, c: COLORS.layerPhysical },
              { k: 'Stream de Marca Registrada', v1: 'Difusión geolocalizada en', v2: 'arrecifes y radar en vivo', cost: '250 $DTK / ciclo', x: 656, c: COLORS.layerMatrix },
              { k: 'Consumo Analítico DaaS', v1: 'Heatmap Quadkey + Top 5', v2: 'plazas sin PII', cost: '95 $DTK / API Key', x: 1136, c: COLORS.layerCommerce },
            ].map((b) => (
              <g key={b.k} transform={`translate(${b.x}, 216)`}>
                <rect x={0} y={0} width={460} height={370} rx={22} fill={`${b.c}12`} stroke={b.c} strokeWidth={2.5} />
                <text x={230} y={64} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={b.c}>
                  {b.k}
                </text>
                <text x={230} y={142} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                  {b.v1}
                </text>
                <text x={230} y={178} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                  {b.v2}
                </text>
                <rect x={44} y={248} width={372} height={74} rx={16} fill="rgba(2, 12, 22, 0.96)" stroke={b.c} strokeWidth={2} />
                <text x={230} y={295} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerCommerce}>
                  {b.cost}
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
