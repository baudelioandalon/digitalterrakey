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

export const Ep4Act2FirstPerson: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[1];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bTri = getBeatState(frame, 'ep4_s2_triple_avatar', TIMELINE.beats);
  const bFish = getBeatState(frame, 'ep4_s2_fish_internet', TIMELINE.beats);
  const bMirror = getBeatState(frame, 'ep4_s2_human_bird_mirror', TIMELINE.beats);
  const bShare = getBeatState(frame, 'ep4_s2_share_location', TIMELINE.beats);
  const bZero = getBeatState(frame, 'ep4_s2_zero_tracking', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 04/04"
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
        {/* 2.1: Triple Biological Avatar in First Person */}
        {id === 'ep4_s2_triple_avatar' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bTri.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
              PRIMERA PERSONA · TRIPLE AVATAR SEGÚN TU DOMINIO
            </text>
            {[
              { domain: 'OCÉANO INTERNET', role: 'PEZ EN LA MAREA', d1: 'Buceas entre URLs, webhooks,', d2: 'reels y arrecifes comerciales', c: COLORS.layerPhysical, x: 90, icon: 'PEZ' },
              { domain: 'TIERRA FIRME', role: 'HUMANO EN CALLE', d1: 'Caminas avenidas sondeando', d2: 'locales con baliza Ed25519', c: COLORS.layerMatrix, x: 644, icon: 'HUMANO' },
              { domain: 'ESFERA AÉREA', role: 'AVE SOBRE EL MAPA', d1: 'Recorres rutas aéreas,', d2: 'cadenas y horizonte global', c: COLORS.layerCommerce, x: 1198, icon: 'AVE' },
            ].map((card) => (
              <g key={card.role} transform={`translate(${card.x}, 140)`}>
                <rect x={0} y={0} width={508} height={530} rx={28} fill="rgba(4, 20, 36, 0.94)" stroke={card.c} strokeWidth={3} />
                <text x={254} y={62} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={card.c}>
                  {card.domain}
                </text>
                <circle cx={254} cy={196} r={90 + hb * 6} fill={`${card.c}16`} stroke={card.c} strokeWidth={3} />
                <text x={254} y={208} textAnchor="middle" fontFamily={FONTS.display} fontSize={30} fontWeight={900} fill={COLORS.textPrimary}>
                  {card.icon}
                </text>
                <text x={254} y={336} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.textPrimary}>
                  {card.role}
                </text>
                <text x={254} y={404} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textSecondary}>
                  {card.d1}
                </text>
                <text x={254} y={442} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textSecondary}>
                  {card.d2}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 2.2: Swimming as a Fish through the Internet Tide */}
        {id === 'ep4_s2_fish_internet' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bFish.fadeIn }}>
            <rect x={80} y={76} width={1632} height={600} rx={30} fill="rgba(2, 16, 30, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={134} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
              POV EN PRIMERA PERSONA · NADANDO ENTRE CONTENIDOS Y ENLACES VIVOS
            </text>

            {/* Fish silhouette swimming left->center */}
            <g transform={`translate(${260 + Math.sin(frame * 0.08) * 18}, ${380 + Math.cos(frame * 0.06) * 12})`}>
              <path d="M -84 0 C -36 -54 46 -46 84 0 C 46 46 -36 54 -84 0 Z" fill="rgba(0, 229, 255, 0.25)" stroke={COLORS.layerPhysical} strokeWidth={3.5} />
              <polygon points="-84,0 -132,-38 -116,0 -132,38" fill={COLORS.layerMatrix} opacity={0.8} />
              <circle cx={42} cy={-10} r={7} fill={COLORS.layerCommerce} />
              <text x={-12} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={COLORS.layerPhysical}>
                TÚ (PEZ POV)
              </text>
            </g>

            {[
              { tag: 'REEL / VIDEO VIVO', x: 760, y: 210, c: COLORS.layerBio },
              { tag: 'MERCADITO EN $DTK', x: 1220, y: 230, c: COLORS.layerCommerce },
              { tag: 'GALAXIA WEBHOOKS', x: 840, y: 490, c: COLORS.layerMatrix },
              { tag: 'ARRECIFE DIDI / UBER', x: 1320, y: 470, c: COLORS.layerBioTeal },
            ].map((node) => (
              <g key={node.tag}>
                <line x1={380} y1={380} x2={node.x} y2={node.y} stroke={node.c} strokeWidth={2.5} strokeDasharray="8 6" />
                <rect x={node.x - 165} y={node.y - 46} width={330} height={92} rx={20} fill="rgba(4, 20, 36, 0.96)" stroke={node.c} strokeWidth={2.5} />
                <text x={node.x} y={node.y + 8} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={node.c}>
                  {node.tag}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 2.3: Human + Bird Mirroring Physical & Digital */}
        {id === 'ep4_s2_human_bird_mirror' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bMirror.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerBioTeal}>
              CONTINUIDAD ESPEJO · DE CALLE FÍSICA AL HORIZONTE AÉREO Y SUBMARINO
            </text>
            <rect x={80} y={140} width={500} height={500} rx={26} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={330} y={206} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              1. HUMANO EN CALLE
            </text>
            <text x={330} y={328} textAnchor="middle" fontFamily={FONTS.body} fontSize={25} fontWeight={700} fill={COLORS.textPrimary}>
              Puerto Plata · Manzanillo
            </text>
            <text x={330} y={392} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textSecondary}>
              Sondea negocios reales + firma Ed25519
            </text>

            <rect x={646} y={140} width={500} height={500} rx={26} fill="rgba(0, 229, 255, 0.08)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={896} y={206} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
              2. PEZ EN INTERNET
            </text>
            <text x={896} y={328} textAnchor="middle" fontFamily={FONTS.body} fontSize={25} fontWeight={700} fill={COLORS.textPrimary}>
              Reflejo Digital Vivo
            </text>
            <text x={896} y={392} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textSecondary}>
              Webhooks, sitios y mercaditos del punto
            </text>

            <rect x={1212} y={140} width={500} height={500} rx={26} fill="rgba(255, 184, 0, 0.08)" stroke={COLORS.layerCommerce} strokeWidth={3} />
            <text x={1462} y={206} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
              3. AVE EN EL CIELO
            </text>
            <text x={1462} y={328} textAnchor="middle" fontFamily={FONTS.body} fontSize={25} fontWeight={700} fill={COLORS.textPrimary}>
              Vista Aérea &amp; Logística
            </text>
            <text x={1462} y={392} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textSecondary}>
              Rutas aéreas, mareas globales y corrientes
            </text>
          </svg>
        )}

        {/* 2.4: Shareable Virtual Location (lat, lon) */}
        {id === 'ep4_s2_share_location' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bShare.fadeIn }}>
            <rect x={90} y={84} width={676} height={580} rx={28} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={428} y={148} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
              TÚ EXPLORANDO EN DIRECTO
            </text>
            <rect x={140} y={204} width={576} height={156} rx={18} fill="rgba(0, 229, 255, 0.1)" stroke={COLORS.layerPhysical} strokeWidth={2} />
            <text x={428} y={266} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerCommerce}>
              lat: 19.7959 · lon: -70.6920
            </text>
            <text x={428} y={318} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
              Ubicación compartida sin pasar tu teléfono
            </text>

            <rect x={140} y={404} width={576} height={190} rx={18} fill="rgba(255, 184, 0, 0.1)" stroke={COLORS.layerCommerce} strokeWidth={2} />
            <text x={428} y={462} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerCommerce}>
              ANUNCIO ACTIVO EN EL ARRECIFE
            </text>
            <text x={428} y={518} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={800} fill={COLORS.textPrimary}>
              &quot;2x1 Café del Puerto · 12.5 $DTK&quot;
            </text>

            <line x1={772} y1={374} x2={1020} y2={374} stroke={COLORS.layerMatrix} strokeWidth={5} strokeDasharray="10 6" />
            <rect x={788} y={316} width={216} height={42} rx={10} fill="rgba(2, 12, 22, 0.96)" stroke={COLORS.layerMatrix} strokeWidth={1.8} />
            <text x={896} y={344} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={900} fill={COLORS.layerMatrix}>
              ENLACE (LAT, LON)
            </text>

            <rect x={1026} y={84} width={676} height={580} rx={28} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={1364} y={148} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              TU AMIGO SE PARA EXACTAMENTE AHÍ
            </text>
            <rect x={1076} y={204} width={576} height={156} rx={18} fill="rgba(0, 255, 157, 0.1)" stroke={COLORS.layerMatrix} strokeWidth={2} />
            <text x={1364} y={266} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerCommerce}>
              Mismo punto: (19.7959, -70.6920)
            </text>
            <text x={1364} y={318} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
              Ve el mismo océano y los mismos anuncios
            </text>
            <rect x={1076} y={404} width={576} height={190} rx={18} fill="rgba(255, 184, 0, 0.1)" stroke={COLORS.layerCommerce} strokeWidth={2} />
            <text x={1364} y={462} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerCommerce}>
              MISMO ANUNCIO SINCRONIZADO
            </text>
            <text x={1364} y={518} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={800} fill={COLORS.textPrimary}>
              &quot;2x1 Café del Puerto · 12.5 $DTK&quot;
            </text>
          </svg>
        )}

        {/* 2.5: Zero tracking session */}
        {id === 'ep4_s2_zero_tracking' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bZero.fadeIn }}>
            <rect x={160} y={96} width={1472} height={556} rx={34} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={W / 2} y={176} textAnchor="middle" fontFamily={FONTS.mono} fontSize={25} fontWeight={900} fill={COLORS.layerMatrix}>
              ENCUENTRO VIRTUAL COMPARTIDO CON PRIVACIDAD CERO RASTREO
            </text>
            {[
              { lbl: '0 HISTORIAL GPS', v: 'El servidor no guarda rutas ni desplazamientos del jugador', c: COLORS.layerPhysical },
              { lbl: '0 NÚMERO O TELÉFONO', v: 'Compartes coordenada virtual efímera, no cuentas personales', c: COLORS.layerCommerce },
              { lbl: '0 EXPOSICIÓN BIOMÉTRICA', v: 'FaceCheck opcional opera por fish_id HMAC de 64 chars', c: COLORS.layerBio },
            ].map((it, i) => (
              <g key={it.lbl} transform={`translate(230, ${234 + i * 124})`}>
                <rect x={0} y={0} width={1332} height={96} rx={18} fill={`${it.c}12`} stroke={it.c} strokeWidth={2.2} />
                <text x={32} y={58} fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={it.c}>
                  ✓ {it.lbl}
                </text>
                <text x={420} y={58} fontFamily={FONTS.body} fontSize={23} fill={COLORS.textPrimary}>
                  {it.v}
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
