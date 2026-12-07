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

export const Ep2Act5PingKrakensBridge: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[4];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bPing = getBeatState(frame, 'ep2_s5_ping_currents', TIMELINE.beats);
  const bHoney = getBeatState(frame, 'ep2_s5_honeypots', TIMELINE.beats);
  const bKraken = getBeatState(frame, 'ep2_s5_krakens', TIMELINE.beats);
  const bSum = getBeatState(frame, 'ep2_s5_layer2_dtk', TIMELINE.beats);
  const bBridge = getBeatState(frame, 'ep2_s5_ep3_bridge', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 02/04"
        architectVersion={TIMELINE.architectVersion}
        totalLabel="09:00"
        actLabels={ACT_LABELS}
        sceneIndex={4}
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
        {/* 5.1: Ping Probes -> Tide height & currents */}
        {id === 'ep2_s5_ping_currents' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bPing.fadeIn }}>
            {(() => {
              const p = bPing.progress;
              const rtt = Math.round(24 + clamp01(p * 1.2) * 168);
              const knots = (1.4 + clamp01(p * 1.2) * 6.8).toFixed(1);
              const waveAmp = 22 + clamp01(p * 1.2) * 58;
              let wavePath = 'M 140 520';
              for (let x = 140; x <= 1652; x += 24) {
                const y = 520 - Math.sin((x - frame * 8) * 0.018) * waveAmp;
                wavePath += ` L ${x} ${y.toFixed(1)}`;
              }
              return (
                <>
                  <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
                    SONDAS PING DE BAJA FRECUENCIA (30–60 S) → MAREA Y CORRIENTES
                  </text>
                  {[
                    { name: 'Microsoft Cloud', x: 180, ms: `${rtt} ms` },
                    { name: 'Disney Streaming', x: 560, ms: `${Math.round(rtt * 0.88)} ms` },
                    { name: 'Cloudflare Edge', x: 940, ms: `${Math.round(rtt * 0.45)} ms` },
                    { name: 'Wikimedia', x: 1320, ms: `${Math.round(rtt * 0.72)} ms` },
                  ].map((t) => (
                    <g key={t.name} transform={`translate(${t.x}, 136)`}>
                      <rect x={0} y={0} width={310} height={156} rx={20} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                      <text x={155} y={48} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={COLORS.layerPhysical}>
                        {t.name}
                      </text>
                      <text x={155} y={108} textAnchor="middle" fontFamily={FONTS.mono} fontSize={36} fontWeight={900} fill={rtt > 130 ? COLORS.layerCommerce : COLORS.layerMatrix}>
                        {t.ms}
                      </text>
                    </g>
                  ))}

                  <rect x={110} y={356} width={1572} height={310} rx={28} fill="rgba(2, 16, 30, 0.94)" stroke={COLORS.layerBioTeal} strokeWidth={2.5} />
                  <path d={wavePath} fill="none" stroke={COLORS.layerPhysical} strokeWidth={5} />
                  <text x={160} y={416} fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
                    ALTURA MAREA: {rtt} ms ⇒ CORRIENTE: {knots} nudos
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 5.2: Defensive Honeypots */}
        {id === 'ep2_s5_honeypots' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bHoney.fadeIn }}>
            <rect x={80} y={76} width={760} height={600} rx={28} fill="rgba(255, 59, 92, 0.08)" stroke={COLORS.layerAlert} strokeWidth={3} />
            <text x={460} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerAlert}>
              ATACANTE / BOT MALICIOSO
            </text>
            <rect x={140} y={200} width={640} height={160} rx={18} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerAlert} strokeWidth={2} />
            <text x={460} y={266} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.textPrimary}>
              Escaneo / Fuerza Bruta / DDoS
            </text>
            <text x={460} y={316} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
              Cae en sensor señuelo junto a FaceCheck
            </text>
            <rect x={140} y={404} width={640} height={210} rx={18} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerBio} strokeWidth={2} />
            <text x={460} y={462} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerBio}>
              POST /v1/threat/honeypot
            </text>
            <text x={460} y={512} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
              sensor_id · vector · source_asn · payload_digest_hex
            </text>
            <text x={460} y={562} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.layerMatrix}>
              ✓ Cero PII de víctimas ni credenciales
            </text>

            <line x1={846} y1={376} x2={948} y2={376} stroke={COLORS.layerMatrix} strokeWidth={5} />
            <rect x={954} y={76} width={758} height={600} rx={28} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={1333} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              DEFENSA ACTIVA + ENTROPÍA
            </text>
            <text x={1333} y={300} textAnchor="middle" fontFamily={FONTS.display} fontSize={34} fontWeight={900} fill={COLORS.textPrimary}>
              Ataque → Alerta + Azar
            </text>
            <text x={1333} y={366} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fill={COLORS.textSecondary}>
              Fortalece llaves criptográficas usando el propio tráfico hostil
            </text>
            <rect x={1054} y={448} width={558} height={116} rx={20} fill="rgba(2, 12, 22, 0.95)" stroke={COLORS.layerAlert} strokeWidth={2.5} />
            <text x={1333} y={516} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerAlert}>
              Emite KrakenAlert + 2-Char
            </text>
          </svg>
        )}

        {/* 5.3: Kraken Alerts on WebSocket */}
        {id === 'ep2_s5_krakens' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bKraken.fadeIn }}>
            <rect x={80} y={64} width={1632} height={632} rx={30} fill="rgba(16, 6, 14, 0.92)" stroke={COLORS.layerAlert} strokeWidth={3} />
            <text x={W / 2} y={120} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerAlert}>
              ALERTAS KRAKEN EN VIVO · WS /V1/STREAM
            </text>

            {/* Expanding Kraken danger zone */}
            <circle cx={600} cy={410} r={110 + (frame % 45) * 3.5} fill="none" stroke={COLORS.layerAlert} strokeWidth={3} opacity={1 - (frame % 45) / 45} />
            <circle cx={600} cy={410} r={160} fill="rgba(255, 59, 92, 0.16)" stroke={COLORS.layerAlert} strokeWidth={3.5} />
            <text x={600} y={394} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerAlert}>
              KRAKEN_ALERT
            </text>
            <text x={600} y={436} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fill={COLORS.textPrimary}>
              Radio: 150–800 km
            </text>

            {[
              { k: 'InternetOutage', v: 'Caídas masivas de conectividad regional', c: COLORS.layerAlert },
              { k: 'DdosSpike', v: 'Picos anómalos detectados en infraestructura', c: COLORS.layerCommerce },
              { k: 'HoneypotTrip', v: 'Trampa defensiva disparada sin PII', c: COLORS.layerBio },
              { k: 'SimulatedKraken', v: 'is_simulation: true (separado de incidentes reales)', c: COLORS.layerPhysical },
            ].map((kind, i) => (
              <g key={kind.k} transform={`translate(930, ${172 + i * 124})`}>
                <rect x={0} y={0} width={720} height={102} rx={18} fill="rgba(4, 18, 34, 0.95)" stroke={kind.c} strokeWidth={2.2} />
                <text x={26} y={40} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={kind.c}>
                  {kind.k}
                </text>
                <text x={26} y={78} fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
                  {kind.v}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 5.4: Complete Layer 2 Summary */}
        {id === 'ep2_s5_layer2_dtk' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bSum.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              CAPA 2 INTEGRADA · ECONOMÍA REAL + DEFENSA + ENTROPÍA
            </text>
            {[
              { title: 'Marea Abierta', b1: 'GDELT · Wikimedia SSE', b2: 'RSS · GeoAccounts', c: COLORS.layerPhysical, x: 96, y: 150 },
              { title: 'Webhooks + Marcas', b1: 'GET/POST verificados', b2: 'Auto-enlaces · API $DTK', c: COLORS.layerCommerce, x: 636, y: 150 },
              { title: 'Simbiontes Vivos', b1: 'Uber/Eats ↔ DiDi/Comida', b2: 'Presencia multi-arrecife', c: COLORS.layerBioTeal, x: 1176, y: 150 },
              { title: 'Regla 2-Char', b1: '>96.8% descartado · 60 est.', b2: 'Cero sesgo en BLAKE3', c: COLORS.layerMatrix, x: 96, y: 420 },
              { title: 'Ping Currents', b1: 'Latencia MS / Disney', b2: 'Cloudflare → nudos', c: COLORS.layerPhysical, x: 636, y: 420 },
              { title: 'Krakens & Defensa', b1: 'Honeypots + WebSocket', b2: 'Alertas en tiempo real', c: COLORS.layerAlert, x: 1176, y: 420 },
            ].map((card) => (
              <g key={card.title} transform={`translate(${card.x}, ${card.y})`}>
                <rect x={0} y={0} width={520} height={224} rx={24} fill="rgba(4, 20, 36, 0.94)" stroke={card.c} strokeWidth={2.5} />
                <text x={260} y={64} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={card.c}>
                  {card.title}
                </text>
                <text x={260} y={126} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                  {card.b1}
                </text>
                <text x={260} y={166} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textSecondary}>
                  {card.b2}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 5.5: Bridge to Episode 3 */}
        {id === 'ep2_s5_ep3_bridge' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bBridge.fadeIn }}>
            <rect x={140} y={96} width={1512} height={560} rx={36} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={W / 2} y={190} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} letterSpacing={3} fill={COLORS.layerMatrix}>
              CONTINUARÁ EN EL EPISODIO 3 DE 4
            </text>
            <text x={W / 2} y={292} textAnchor="middle" fontFamily={FONTS.display} fontSize={62} fontWeight={900} fill={COLORS.textPrimary}>
              El Arquitecto (Rust + WASM)
            </text>
            <text x={W / 2} y={372} textAnchor="middle" fontFamily={FONTS.body} fontSize={28} fill={COLORS.textSecondary}>
              5 Crates en Rust · Onda Haversine 1,500 km/s · Quadkey z=30 · ZeroizeOnDrop
            </text>

            <rect x={496} y={448} width={800} height={116} rx={24} fill="rgba(0, 255, 157, 0.12)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={W / 2} y={502} textAnchor="middle" fontFamily={FONTS.mono} fontSize={25} fontWeight={900} fill={COLORS.layerMatrix}>
              digitalterrakey.com · ARCHITECT:v1.0.0 · $DTK
            </text>
            <text x={W / 2} y={540} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerPhysical}>
              Pruebas Merkle BLAKE3 + Wallets BIP-39 / BIP-32 / SLIP-0010 / AES-256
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
