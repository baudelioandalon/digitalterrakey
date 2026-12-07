import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  getActiveBeatForScene,
  getBeatState,
  pulse1Hz,
  seededRand,
} from '../../../components/BeatHelpers';
import { COLORS, FONTS, WIDE_ZONE } from '../../shared/Tokens16x9';
import { WidescreenAbyssBackground } from '../../shared/WidescreenAbyssBackground';
import { WidescreenChrome } from '../../shared/WidescreenChrome';
import { WidescreenFooterCard } from '../../shared/WidescreenFooterCard';
import { TIMELINE } from '../timeline.generated';

const W = WIDE_ZONE.contentWidth;
const H = WIDE_ZONE.stageHeight;
const ACT_LABELS = ['ACTO 1 · MATRIX 3D', 'ACTO 2 · 1RA PERSONA', 'ACTO 3 · MERCADITOS', 'ACTO 4 · DAAS & $DTK', 'ACTO 5 · APACHE & CIERRE'];

export const Ep4Act1SurfaceDepths: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[0];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bOpen = getBeatState(frame, 'ep4_s1_finale_open', TIMELINE.beats);
  const bSurf = getBeatState(frame, 'ep4_s1_surface_forge', TIMELINE.beats);
  const bGal = getBeatState(frame, 'ep4_s1_cables_galaxies', TIMELINE.beats);
  const bEco = getBeatState(frame, 'ep4_s1_water_ecosystems', TIMELINE.beats);
  const bDoom = getBeatState(frame, 'ep4_s1_doom_raycaster', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 04/04"
        architectVersion={TIMELINE.architectVersion}
        totalLabel="09:00"
        actLabels={ACT_LABELS}
        sceneIndex={0}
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
        {/* 1.1: Episode 4 Opening */}
        {id === 'ep4_s1_finale_open' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bOpen.fadeIn }}>
            <rect x={110} y={80} width={1572} height={600} rx={34} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={162} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} letterSpacing={3} fill={COLORS.layerCommerce}>
              EPISODIO FINAL · CAPA 4: PRODUCTOS, 1RA PERSONA Y $DTK
            </text>
            <text x={W / 2} y={248} textAnchor="middle" fontFamily={FONTS.display} fontSize={64} fontWeight={900} fill={COLORS.textPrimary}>
              Los Mundos Vivos y $DTK
            </text>

            {[
              { tag: 'LA SUPERFICIE v2', sub: 'Mapa 1 Hz + Forja Interactiva', c: COLORS.layerPhysical, x: 168 },
              { tag: 'PROFUNDIDADES v3', sub: 'Matrix 3D + Raycaster POV', c: COLORS.layerMatrix, x: 564 },
              { tag: 'MERCADOS & STATS', sub: 'Mercaditos + 6 Encuestas', c: COLORS.layerCommerce, x: 960 },
              { tag: 'ECONOMÍA $DTK v4', sub: 'DaaS + Consenso + Herencia', c: COLORS.layerBio, x: 1356 },
            ].map((b) => (
              <g key={b.tag} transform={`translate(${b.x}, 328)`}>
                <rect x={0} y={0} width={356} height={240} rx={22} fill={`${b.c}12`} stroke={b.c} strokeWidth={2.5} />
                <circle cx={178} cy={66} r={18 + hb * 5} fill={b.c} />
                <text x={178} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={b.c}>
                  {b.tag}
                </text>
                <text x={178} y={182} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fontWeight={700} fill={COLORS.textPrimary}>
                  {b.sub}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 1.2: La Superficie v2.0.0 + Interactive Forge */}
        {id === 'ep4_s1_surface_forge' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bSurf.fadeIn }}>
            {(() => {
              const sec = Math.floor(frame / 30);
              const digits = ['7f', '0a', '9c', '4e', '2b', '8d', '3a', '5f'];
              const dial = ((frame % 30) / 30) * 360;
              return (
                <>
                  <rect x={68} y={64} width={1040} height={640} rx={26} fill="rgba(3, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
                  <rect x={68} y={64} width={1040} height={58} rx={26} fill="rgba(0, 229, 255, 0.14)" />
                  <text x={588} y={102} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.textPrimary}>
                    LA SUPERFICIE · ARCHITECT:v2.0.0 · OBSERVATORIO A 1.0 Hz
                  </text>

                  {[
                    { lbl: 'BOYA NOAA', x: 260, y: 270, c: COLORS.layerPhysical },
                    { lbl: 'FARO MXZLO', x: 540, y: 420, c: COLORS.layerCommerce },
                    { lbl: 'CARDUMEN', x: 860, y: 260, c: COLORS.layerBio },
                    { lbl: 'ALERTA KRAKEN', x: 840, y: 540, c: COLORS.layerAlert },
                    { lbl: 'ONDA 1 Hz', x: 290, y: 540, c: COLORS.layerMatrix },
                  ].map((node, i) => {
                    const r = 18 + ((frame * 2.8 + i * 24) % 72);
                    return (
                      <g key={node.lbl}>
                        <circle cx={node.x} cy={node.y} r={r} fill="none" stroke={node.c} strokeWidth={2.5} opacity={1 - r / 90} />
                        <circle cx={node.x} cy={node.y} r={12} fill={node.c} />
                        <text x={node.x} y={node.y + 36} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={900} fill={node.c}>
                          {node.lbl}
                        </text>
                      </g>
                    );
                  })}

                  <rect x={1144} y={64} width={580} height={640} rx={26} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={3} />
                  <text x={1434} y={120} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerCommerce}>
                    FORJA INTERACTIVA (1 DÍGITO/SEG)
                  </text>
                  <circle cx={1434} cy={274} r={88} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                  <g transform={`translate(1434, 274) rotate(${dial})`}>
                    <line x1={0} y1={0} x2={0} y2={-74} stroke={COLORS.layerCommerce} strokeWidth={4} />
                  </g>
                  <text x={1434} y={286} textAnchor="middle" fontFamily={FONTS.mono} fontSize={36} fontWeight={900} fill={COLORS.textPrimary}>
                    {digits[sec % digits.length]}
                  </text>

                  <text x={1434} y={422} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
                    {digits.slice(0, (sec % 8) + 1).join(' · ')}
                  </text>
                  <text x={1434} y={492} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textSecondary}>
                    POST /v1/forge/session → /pick
                  </text>
                  <text x={1434} y={544} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                    Captura hasta 64 pulsos → BIP-39 / Ed25519
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 1.3: Submarine cables + Urban physical map x Internet galaxies */}
        {id === 'ep4_s1_cables_galaxies' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bGal.fadeIn }}>
            <rect x={68} y={64} width={760} height={632} rx={26} fill="rgba(3, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
            <text x={448} y={122} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerPhysical}>
              MAPA FÍSICO (CALLES + CABLES SUBMARINOS)
            </text>
            {/* Stylized coastal city grid + submarine fiber cables */}
            {Array.from({ length: 6 }, (_, i) => (
              <line key={`ux-${i}`} x1={120 + i * 116} y1={164} x2={120 + i * 116} y2={420} stroke="rgba(0, 229, 255, 0.25)" strokeWidth={2} />
            ))}
            {Array.from({ length: 4 }, (_, i) => (
              <line key={`uy-${i}`} x1={120} y1={164 + i * 85} x2={700} y2={164 + i * 85} stroke="rgba(0, 229, 255, 0.25)" strokeWidth={2} />
            ))}
            <path d="M 140 460 Q 440 620 760 510" fill="none" stroke={COLORS.layerCommerce} strokeWidth={4} strokeDasharray="10 6" />
            <text x={448} y={626} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
              Puerto Plata · Manzanillo · IXPs · Fibra transoceánica
            </text>

            <text x={896} y={400} textAnchor="middle" fontFamily={FONTS.display} fontSize={54} fontWeight={900} fill={COLORS.layerMatrix}>
              ×
            </text>

            <rect x={964} y={64} width={760} height={632} rx={26} fill="rgba(2, 16, 28, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
            <text x={1344} y={122} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerMatrix}>
              GALAXIAS VIVAS DE INTERNET (MATRIX 3D)
            </text>
            {[
              { name: 'Google / Cloud', r: 88, x: 1180, y: 300, c: COLORS.layerPhysical },
              { name: 'Wikimedia', r: 74, x: 1500, y: 260, c: COLORS.layerBioTeal },
              { name: 'DiDi / Uber Reefs', r: 94, x: 1440, y: 495, c: COLORS.layerCommerce },
              { name: 'Mercaditos DTK', r: 86, x: 1140, y: 515, c: COLORS.layerMatrix },
            ].map((g) => (
              <g key={g.name}>
                <circle cx={g.x} cy={g.y} r={g.r} fill={`${g.c}16`} stroke={g.c} strokeWidth={2.5} />
                <text x={g.x} y={g.y + 6} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fontWeight={900} fill={COLORS.textPrimary}>
                  {g.name}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 1.4: Matrix 3D Water Ecosystems */}
        {id === 'ep4_s1_water_ecosystems' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bEco.fadeIn }}>
            {(() => {
              const rng = seededRand(4104);
              return (
                <>
                  <rect x={68} y={64} width={1656} height={636} rx={28} fill="rgba(1, 16, 18, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                  {Array.from({ length: 24 }, (_, c) => {
                    const y = (frame * 5 + Math.floor(rng() * 600)) % 560;
                    return (
                      <text key={c} x={106 + c * 68} y={110 + y} fontFamily={FONTS.mono} fontSize={15} fill="rgba(0, 255, 157, 0.16)">
                        0f a4 7c 9e
                      </text>
                    );
                  })}
                  <text x={W / 2} y={122} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
                    LAS PROFUNDIDADES 3D MATRIX (ARCHITECT:v3.0.0)
                  </text>
                  {[
                    { name: 'AGUA SALADA', s1: 'Internet público', s2: 'abierto e indexado', x: 116, c: COLORS.layerPhysical },
                    { name: 'AGUA DULCE', s1: 'Fuentes científicas', s2: 'y redes curadas', x: 522, c: COLORS.layerBioTeal },
                    { name: 'ESTUARIOS', s1: 'Puentes API y', s2: 'webhooks de marcas', x: 928, c: COLORS.layerCommerce },
                    { name: 'FOSAS ABISALES', s1: 'Repositorios y', s2: 'bases de datos', x: 1334, c: COLORS.layerBio },
                  ].map((zone) => (
                    <g key={zone.name} transform={`translate(${zone.x}, 184)`}>
                      <rect x={0} y={0} width={358} height={430} rx={24} fill="rgba(4, 20, 36, 0.92)" stroke={zone.c} strokeWidth={3} />
                      <text x={179} y={70} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={zone.c}>
                        {zone.name}
                      </text>
                      <circle cx={179} cy={210} r={58 + hb * 8} fill={`${zone.c}18`} stroke={zone.c} strokeWidth={2.5} />
                      <text x={179} y={328} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textPrimary}>
                        {zone.s1}
                      </text>
                      <text x={179} y={362} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textSecondary}>
                        {zone.s2}
                      </text>
                    </g>
                  ))}
                </>
              );
            })()}
          </svg>
        )}

        {/* 1.5: First-person HTML5 Raycaster doom-engine.js */}
        {id === 'ep4_s1_doom_raycaster' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bDoom.fadeIn }}>
            <rect x={100} y={68} width={1592} height={630} rx={26} fill="#020D14" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
            <text x={W / 2} y={116} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerMatrix}>
              VISOR SUBMARINO RAYCASTER EN NAVEGADOR · WEB/DOOM-ENGINE.JS (60 FPS)
            </text>

            {/* First-person 3D DDA raycaster corridor walls */}
            <polygon points="160,150 560,260 560,480 160,590" fill="rgba(0, 229, 255, 0.14)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
            <polygon points="1632,150 1232,260 1232,480 1632,590" fill="rgba(0, 255, 157, 0.14)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
            <rect x={560} y={260} width={672} height={220} fill="rgba(4, 24, 42, 0.72)" stroke={COLORS.layerBioTeal} strokeWidth={2} />

            {/* Crosshair + Captured Entities */}
            <circle cx={W / 2} cy={370} r={34} fill="none" stroke={COLORS.layerCommerce} strokeWidth={2.5} />
            <line x1={W / 2 - 48} y1={370} x2={W / 2 + 48} y2={370} stroke={COLORS.layerCommerce} strokeWidth={2} />
            <line x1={W / 2} y1={322} x2={W / 2} y2={418} stroke={COLORS.layerCommerce} strokeWidth={2} />

            <rect x={630} y={310} width={190} height={60} rx={12} fill="rgba(0, 229, 255, 0.2)" stroke={COLORS.layerPhysical} strokeWidth={2} />
            <text x={725} y={346} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={900} fill={COLORS.layerPhysical}>
              NOAA-46059 · &quot;4c&quot;
            </text>

            <rect x={972} y={310} width={190} height={60} rx={12} fill="rgba(255, 184, 0, 0.2)" stroke={COLORS.layerCommerce} strokeWidth={2} />
            <text x={1067} y={346} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={900} fill={COLORS.layerCommerce}>
              MXZLO · &quot;8a&quot;
            </text>

            <rect x={160} y={606} width={1472} height={64} rx={14} fill="rgba(0, 255, 157, 0.1)" stroke={COLORS.layerMatrix} strokeWidth={2} />
            <text x={W / 2} y={646} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.textPrimary}>
              [W A S D] Navegar arrecife · [Ratón] Girar cámara · [Espacio / Clic] Capturar 2-Char → Forja WASM local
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
