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
const ACT_LABELS = ['ACTO 1 · MAREA', 'ACTO 2 · WEBHOOKS', 'ACTO 3 · SIMBIONTES', 'ACTO 4 · REGLA 2-CHAR', 'ACTO 5 · PING & KRAKEN'];

export const Ep2Act3Symbionts: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[2];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bTax = getBeatState(frame, 'ep2_s3_taxonomy_types', TIMELINE.beats);
  const bUber = getBeatState(frame, 'ep2_s3_uber_pair', TIMELINE.beats);
  const bDidi = getBeatState(frame, 'ep2_s3_didi_mirror', TIMELINE.beats);
  const bChain = getBeatState(frame, 'ep2_s3_symbiotic_chain', TIMELINE.beats);
  const bLiving = getBeatState(frame, 'ep2_s3_living_internet', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 02/04"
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
        {/* 3.1: Rust domain taxonomy */}
        {id === 'ep2_s3_taxonomy_types' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bTax.fadeIn }}>
            <rect x={68} y={64} width={660} height={632} rx={28} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
            <text x={398} y={122} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
              ENUM WATERTYPE (3 AGUAS)
            </text>
            {[
              { name: 'Saltwater', desc: 'Internet abierto e indexado públicamente', c: COLORS.layerPhysical, y: 170 },
              { name: 'Freshwater', desc: 'Fuentes curadas, académicas y redes autorizadas', c: COLORS.layerBioTeal, y: 344 },
              { name: 'Estuary', desc: 'Puentes API y webhooks entre privado y abierto', c: COLORS.layerCommerce, y: 518 },
            ].map((w) => (
              <g key={w.name} transform={`translate(106, ${w.y})`}>
                <rect x={0} y={0} width={584} height={134} rx={18} fill={`${w.c}14`} stroke={w.c} strokeWidth={2.2} />
                <text x={28} y={48} fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={w.c}>
                  {w.name}
                </text>
                <text x={28} y={96} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                  {w.desc}
                </text>
              </g>
            ))}

            <rect x={768} y={64} width={956} height={632} rx={28} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerBioTeal} strokeWidth={2.5} />
            <text x={1246} y={122} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerBioTeal}>
              ENUM ECOSYSTEMKIND (5 ECOSISTEMAS MARINOS)
            </text>
            {[
              { name: 'CoralReef', desc: 'Hub denso de sitios y enlaces interconectados', c: COLORS.layerMatrix },
              { name: 'Atoll', desc: 'Clúster circular o ecosistema cerrado de servicios', c: COLORS.layerCommerce },
              { name: 'AbyssalTrench', desc: 'Bases de datos profundas y repositorios masivos', c: COLORS.layerPhysical },
              { name: 'Shoal', desc: 'Cardumen móvil de usuarios y latidos FaceCheck', c: COLORS.layerBio },
              { name: 'PelagicCloud', desc: 'Entidades puramente digitales sin local físico', c: COLORS.layerBioTeal },
            ].map((e, i) => (
              <g key={e.name} transform={`translate(808, ${158 + i * 102})`}>
                <rect x={0} y={0} width={876} height={84} rx={16} fill="rgba(255,255,255,0.03)" stroke={e.c} strokeWidth={2} />
                <text x={28} y={50} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={e.c}>
                  {e.name}
                </text>
                <text x={260} y={50} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                  {e.desc}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 3.2: Complementary species Uber + Uber Eats */}
        {id === 'ep2_s3_uber_pair' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bUber.fadeIn }}>
            {(() => {
              const orbit = frame * 0.04;
              const ux = 375 + Math.cos(orbit) * 24;
              const uy = 394 + Math.sin(orbit) * 18;
              const ex = 1415 - Math.cos(orbit) * 24;
              const ey = 394 - Math.sin(orbit) * 18;
              return (
                <>
                  <rect x={80} y={64} width={1632} height={636} rx={30} fill="rgba(3, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                  <text x={W / 2} y={120} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
                    ESPECIES COMPLEMENTARIAS EN ARRECIFE · COOPERACIÓN SIMBIÓTICA
                  </text>

                  <path d={`M ${ux + 155} ${uy - 36} Q ${W / 2} ${uy - 150} ${ex - 155} ${ey - 36}`} fill="none" stroke={COLORS.layerMatrix} strokeWidth={4} strokeDasharray="12 8" />
                  <path d={`M ${ex - 155} ${ey + 36} Q ${W / 2} ${ey + 150} ${ux + 155} ${uy + 36}`} fill="none" stroke={COLORS.layerCommerce} strokeWidth={4} strokeDasharray="12 8" />

                  <g transform={`translate(${ux}, ${uy})`}>
                    <circle cx={0} cy={0} r={164 + hb * 8} fill="rgba(0, 229, 255, 0.14)" stroke={COLORS.layerPhysical} strokeWidth={3.5} />
                    <text x={0} y={-14} textAnchor="middle" fontFamily={FONTS.display} fontSize={44} fontWeight={900} fill={COLORS.textPrimary}>
                      Uber
                    </text>
                    <text x={0} y={32} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.layerPhysical}>
                      Movilidad Urbana · Zonas
                    </text>
                  </g>

                  <g transform={`translate(${ex}, ${ey})`}>
                    <circle cx={0} cy={0} r={164 + hb * 8} fill="rgba(0, 255, 157, 0.14)" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                    <text x={0} y={-14} textAnchor="middle" fontFamily={FONTS.display} fontSize={40} fontWeight={900} fill={COLORS.textPrimary}>
                      Uber Eats
                    </text>
                    <text x={0} y={32} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerMatrix}>
                      Reparto + Comercios Locales
                    </text>
                  </g>

                  <rect x={680} y={348} width={432} height={64} rx={16} fill="rgba(2, 12, 22, 0.96)" stroke={COLORS.layerCommerce} strokeWidth={2.5} />
                  <text x={896} y={388} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={COLORS.layerCommerce}>
                    SIMBIOSIS POR WEBHOOK VERIFICADO
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 3.3: Maritime school mirror: Uber+Eats vs DiDi+DiDi Comida */}
        {id === 'ep2_s3_didi_mirror' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bDidi.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              GRUPOS MARÍTIMOS VECINOS MIDIENDO CORRIENTES EN TIEMPO REAL
            </text>

            {/* Left Maritime Group */}
            <rect x={80} y={136} width={756} height={540} rx={28} fill="rgba(0, 229, 255, 0.08)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={458} y={194} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
              CARDUMEN A · UBER + UBER EATS
            </text>
            <rect x={140} y={240} width={636} height={164} rx={20} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2} />
            <text x={458} y={306} textAnchor="middle" fontFamily={FONTS.display} fontSize={32} fontWeight={900} fill={COLORS.textPrimary}>
              Uber ↔ Uber Eats
            </text>
            <text x={458} y={356} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
              Conductores + repartidores + webhooks de restaurantes
            </text>
            <text x={458} y={540} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              ✓ Latencia / Demanda pública por Quadkey
            </text>

            {/* Center current mirror */}
            <line x1={844} y1={406} x2={948} y2={406} stroke={COLORS.layerBioTeal} strokeWidth={5} strokeDasharray="10 6" />
            <circle cx={896} cy={406} r={34} fill="rgba(45, 212, 191, 0.25)" stroke={COLORS.layerBioTeal} strokeWidth={3} />
            <text x={896} y={414} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.textPrimary}>
              ⇄
            </text>

            {/* Right Maritime Group */}
            <rect x={956} y={136} width={756} height={540} rx={28} fill="rgba(255, 184, 0, 0.08)" stroke={COLORS.layerCommerce} strokeWidth={3} />
            <text x={1334} y={194} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
              CARDUMEN B · DIDI + DIDI COMIDA
            </text>
            <rect x={1016} y={240} width={636} height={164} rx={20} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={2} />
            <text x={1334} y={306} textAnchor="middle" fontFamily={FONTS.display} fontSize={32} fontWeight={900} fill={COLORS.textPrimary}>
              DiDi ↔ DiDi Comida
            </text>
            <text x={1334} y={356} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
              Corredores urbanos + estuarios locales + pagos $DTK
            </text>
            <text x={1334} y={540} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
              ✓ Espejo económico competitivo sin espiar usuarios
            </text>
          </svg>
        )}

        {/* 3.4: Symbiotic Chain */}
        {id === 'ep2_s3_symbiotic_chain' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bChain.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerBioTeal}>
              CADENA COMPLETA DE SIMBIONTES EN EL ARRECIFE
            </text>
            <circle cx={W / 2} cy={406} r={140} fill="rgba(45, 212, 191, 0.14)" stroke={COLORS.layerBioTeal} strokeWidth={4} />
            <text x={W / 2} y={396} textAnchor="middle" fontFamily={FONTS.display} fontSize={30} fontWeight={900} fill={COLORS.textPrimary}>
              APPS ANCLA
            </text>
            <text x={W / 2} y={436} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerBioTeal}>
              Uber · DiDi · Comercios
            </text>

            {[
              { title: 'Pasarelas $DTK', desc: 'Liquidación directa', x: 280, y: 210, c: COLORS.layerCommerce },
              { title: 'FaceCheck (0 PII)', desc: 'Anti-Sybil biométrico', x: 1512, y: 210, c: COLORS.layerBio },
              { title: 'Mapas & Sondas', desc: 'Cobertura real', x: 280, y: 600, c: COLORS.layerPhysical },
              { title: 'Inventarios POS', desc: 'Stock por webhook', x: 1512, y: 600, c: COLORS.layerMatrix },
            ].map((s) => (
              <g key={s.title}>
                <line x1={s.x} y1={s.y} x2={W / 2} y2={406} stroke={s.c} strokeWidth={3} strokeDasharray="8 6" />
                <rect x={s.x - 190} y={s.y - 68} width={380} height={136} rx={22} fill="rgba(4, 20, 36, 0.96)" stroke={s.c} strokeWidth={2.5} />
                <text x={s.x} y={s.y - 10} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={s.c}>
                  {s.title}
                </text>
                <text x={s.x} y={s.y + 32} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                  {s.desc}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 3.5: Living self-contained internet */}
        {id === 'ep2_s3_living_internet' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bLiving.fadeIn }}>
            <rect x={110} y={84} width={1572} height={592} rx={34} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerBioTeal} strokeWidth={3} />
            <circle cx={W / 2} cy={360} r={210 + hb * 12} fill="none" stroke={COLORS.layerMatrix} strokeWidth={3} strokeDasharray="14 8" />
            <circle cx={W / 2} cy={360} r={150 + hb * 8} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={338} textAnchor="middle" fontFamily={FONTS.display} fontSize={44} fontWeight={900} fill={COLORS.textPrimary}>
              INTERNET VISIBLE Y AUTOCONTENIDO
            </text>
            <text x={W / 2} y={396} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerBioTeal}>
              Ecosistema vivo · Respira, coopera y liquida valor a 1.0 Hz
            </text>
            <text x={W / 2} y={626} textAnchor="middle" fontFamily={FONTS.body} fontSize={26} fontWeight={700} fill={COLORS.textSecondary}>
              De direcciones estáticas e invisibles a una biología digital auditable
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
