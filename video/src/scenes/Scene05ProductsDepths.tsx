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
  seededRand,
} from '../components/BeatHelpers';
import { LayerChrome } from '../components/LayerChrome';
import { SafeFooterCard } from '../components/SafeFooterCard';
import { TIMELINE } from '../timeline.generated';
import { COLORS, FONTS, SAFE_ZONE, VIDEO_FPS } from '../tokens';

const STAGE_W = SAFE_ZONE.contentWidth;
const STAGE_H = SAFE_ZONE.stageHeight;

const MATRIX_GLYPHS = '0123456789abcdef∑λΨΩ';

export const Scene05ProductsDepths: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[4];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
  );
  const hb = pulse1Hz(frame);

  const bSurf = getBeatState(frame, 's5_surface');
  const bDepths = getBeatState(frame, 's5_depths_ecosystem');
  const bFish = getBeatState(frame, 's5_fish_serendipity');
  const bShare = getBeatState(frame, 's5_share_loc');
  const bMkt = getBeatState(frame, 's5_mercaditos');
  const bStats = getBeatState(frame, 's5_surveys_stats');
  const bDaas = getBeatState(frame, 's5_radar_daas');

  const currentId = activeBeat.id;
  const activeAccent =
    currentId === 's5_depths_ecosystem' || currentId === 's5_fish_serendipity'
      ? COLORS.layerMatrix
      : currentId === 's5_surface' || currentId === 's5_surveys_stats'
        ? COLORS.layerPhysical
        : COLORS.layerCommerce;

  return (
    <AbsoluteFill>
      <AbyssBackground
        depth={
          currentId === 's5_depths_ecosystem' || currentId === 's5_fish_serendipity'
            ? 0.95
            : 0.55
        }
        accent={activeAccent}
      />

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
        {/* 5A: La Superficie (v2.0.0) — Live World Map & Interactive 1 Digit/Sec Forge */}
        {currentId === 's5_surface' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bSurf.fadeIn }}
          >
            {(() => {
              const cx = STAGE_W / 2;
              const sec = Math.floor(frame / VIDEO_FPS);
              const digits = ['7f', '0a', '9c', '4e', '2b', '8d', '3a', '5f'];
              const pickedCount = Math.min(8, Math.max(1, (sec % 8) + 1));
              const dialAngle = ((frame % VIDEO_FPS) / VIDEO_FPS) * 360;

              return (
                <>
                  {/* Browser Frame: La Superficie Live Map */}
                  <rect x={64} y={64} width={784} height={476} rx={24} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
                  <rect x={64} y={64} width={784} height={54} rx={24} fill="rgba(0, 229, 255, 0.14)" />
                  <circle cx={102} cy={91} r={8} fill={COLORS.layerAlert} />
                  <circle cx={128} cy={91} r={8} fill={COLORS.layerCommerce} />
                  <circle cx={154} cy={91} r={8} fill={COLORS.layerMatrix} />
                  <text x={cx} y={98} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.textPrimary}>
                    LA SUPERFICIE · ARCHITECT:v2.0.0 · LIVE MAP
                  </text>

                  {/* Stylized Live World Entities on Map */}
                  {[
                    { x: 196, y: 264, lbl: 'BOYA NOAA', c: COLORS.layerPhysical },
                    { x: 430, y: 310, lbl: 'FARO MXZLO', c: COLORS.layerCommerce },
                    { x: 676, y: 248, lbl: 'CARDUMEN', c: COLORS.layerBio },
                    { x: 620, y: 424, lbl: 'ALERTA KRAKEN', c: COLORS.layerAlert },
                    { x: 266, y: 428, lbl: 'ONDA 1 Hz', c: COLORS.layerMatrix },
                  ].map((node, i) => {
                    const r = 16 + ((frame * 2.4 + i * 24) % 52);
                    return (
                      <g key={node.lbl}>
                        <circle cx={node.x} cy={node.y} r={r} fill="none" stroke={node.c} strokeWidth={2} opacity={1 - r / 68} />
                        <circle cx={node.x} cy={node.y} r={10} fill={node.c} />
                        <text x={node.x} y={node.y + 32} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fontWeight={700} fill={node.c}>
                          {node.lbl}
                        </text>
                      </g>
                    );
                  })}

                  {/* Interactive Forge: 1 Digit per Second */}
                  <rect x={64} y={576} width={784} height={446} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                  <text x={cx} y={628} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
                    FORJA INTERACTIVA · 1 DÍGITO POR SEGUNDO
                  </text>

                  {/* 1 Hz Circular Forge Dial */}
                  <g transform={`translate(${cx}, 768)`}>
                    <circle cx={0} cy={0} r={96} fill="rgba(0, 255, 157, 0.08)" stroke="rgba(0, 255, 157, 0.35)" strokeWidth={4} />
                    <g transform={`rotate(${dialAngle})`}>
                      <line x1={0} y1={0} x2={0} y2={-88} stroke={COLORS.layerMatrix} strokeWidth={5} strokeLinecap="round" />
                      <circle cx={0} cy={-88} r={9} fill="#FFF" />
                    </g>
                    <text x={0} y={14} textAnchor="middle" fontFamily={FONTS.mono} fontSize={44} fontWeight={900} fill="#FFF">
                      {digits[sec % digits.length]}
                    </text>
                    <text x={0} y={44} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fill={COLORS.layerMatrix}>
                      LOCK 1.0 Hz
                    </text>
                  </g>

                  {/* Growing Forged Key Slots */}
                  <g transform="translate(104, 906)">
                    {digits.map((d, i) => {
                      const locked = i < pickedCount;
                      return (
                        <g key={d + i} transform={`translate(${i * 89}, 0)`}>
                          <rect
                            x={0}
                            y={0}
                            width={78}
                            height={72}
                            rx={14}
                            fill={locked ? 'rgba(0, 255, 157, 0.22)' : 'rgba(255,255,255,0.04)'}
                            stroke={locked ? COLORS.layerMatrix : 'rgba(158,197,220,0.22)'}
                            strokeWidth={locked ? 2.8 : 1.5}
                          />
                          <text x={39} y={46} textAnchor="middle" fontFamily={FONTS.mono} fontSize={28} fontWeight={900} fill={locked ? '#FFF' : COLORS.textMuted}>
                            {locked ? d : '--'}
                          </text>
                        </g>
                      );
                    })}
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 5B: Las Profundidades 3D Matrix — Submarine Fiber Infrastructure (map.kmcd.dev) x Web Traffic Galaxies (internet-map.net) */}
        {currentId === 's5_depths_ecosystem' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bDepths.fadeIn }}
          >
            {(() => {
              const p = bDepths.progress;
              const cx = STAGE_W / 2;
              const rng = seededRand(5050);

              const rainCols = Array.from({ length: 20 }, (_, i) => ({
                x: 64 + i * 42,
                speed: 4 + (i % 5) * 1.6,
                offset: rng() * 900,
                len: 5 + (i % 3),
              }));

              // Organic website galaxy bubbles (internet-map.net style) clustered by links & traffic
              const webClusters = [
                { x: 244, y: 288, r: 58, lbl: 'WEB GLOBAL', c: COLORS.layerMatrix },
                { x: 162, y: 230, r: 24, lbl: '', c: COLORS.layerMatrix },
                { x: 316, y: 222, r: 28, lbl: '', c: COLORS.layerPhysical },
                { x: 202, y: 364, r: 22, lbl: '', c: COLORS.layerBioTeal },
                { x: 646, y: 298, r: 52, lbl: 'REDES · VIDEO', c: COLORS.layerPhysical },
                { x: 570, y: 242, r: 24, lbl: '', c: COLORS.layerCommerce },
                { x: 724, y: 256, r: 26, lbl: '', c: COLORS.layerPhysical },
                { x: 694, y: 368, r: 20, lbl: '', c: COLORS.layerMatrix },
                { x: 454, y: 422, r: 46, lbl: 'IXP · API HUB', c: COLORS.layerCommerce },
                { x: 382, y: 458, r: 19, lbl: '', c: COLORS.layerBio },
                { x: 530, y: 462, r: 22, lbl: '', c: COLORS.layerBioTeal },
                { x: 252, y: 486, r: 32, lbl: 'LOCAL', c: COLORS.layerBio },
                { x: 668, y: 486, r: 34, lbl: 'DATOS', c: COLORS.layerBioTeal },
              ];

              const ecosystems = [
                { title: 'AGUA SALADA', desc: 'Web abierta e indexada', color: COLORS.layerMatrix, x: 68, y: 636 },
                { title: 'AGUA DULCE', desc: 'Redes curadas y ciencia', color: COLORS.layerPhysical, x: 472, y: 636 },
                { title: 'ESTUARIOS', desc: 'Puentes API y tráfico', color: COLORS.layerBioTeal, x: 68, y: 816 },
                { title: 'FOSAS ABISALES', desc: 'Bases de datos profundas', color: COLORS.layerBio, x: 472, y: 816 },
              ];

              return (
                <>
                  {/* Cascading Matrix Rain Backdrop */}
                  {rainCols.map((col, idx) => (
                    <g key={idx} opacity={0.22}>
                      {Array.from({ length: col.len }, (_, k) => {
                        const gy =
                          ((col.offset + frame * col.speed - k * 34) % 1040 + 1040) % 1040 + 30;
                        const ch = MATRIX_GLYPHS[(idx * 7 + k * 3 + Math.floor(frame / 4)) % MATRIX_GLYPHS.length];
                        return (
                          <text key={k} x={col.x} y={gy} fontFamily={FONTS.mono} fontSize={20} fontWeight={700} fill={COLORS.layerMatrix}>
                            {ch}
                          </text>
                        );
                      })}
                    </g>
                  ))}

                  <text x={cx} y={76} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} letterSpacing={2} fill={COLORS.layerMatrix}>
                    CABLES SUBMARINOS × GALAXIAS DE INTERNET
                  </text>
                  <text x={cx} y={114} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                    Infraestructura física global + nodos web vivos por tráfico y enlaces
                  </text>

                  {/* Unified Submarine Fiber + Internet Galaxy Canvas */}
                  <rect x={68} y={142} width={776} height={456} rx={26} fill="rgba(2, 16, 28, 0.90)" stroke={COLORS.layerMatrix} strokeWidth={2.8} />

                  {/* Glowing Submarine Fiber Optic Arcs connecting IXPs & Galaxies */}
                  {[
                    'M 118 470 Q 320 260 454 422',
                    'M 454 422 Q 590 250 792 464',
                    'M 244 288 Q 454 184 646 298',
                    'M 252 486 Q 454 554 668 486',
                    'M 244 288 L 454 422 L 646 298',
                  ].map((d, i) => (
                    <g key={i}>
                      <path d={d} fill="none" stroke={i < 2 ? COLORS.layerPhysical : COLORS.layerCommerce} strokeWidth={3} opacity={0.55} />
                      <path
                        d={d}
                        fill="none"
                        stroke="#FFFFFF"
                        strokeWidth={2}
                        strokeDasharray="14 48"
                        strokeDashoffset={-frame * (3 + i)}
                        opacity={0.75}
                      />
                    </g>
                  ))}

                  {/* Organic Traffic-Sized Website Galaxies */}
                  {webClusters.map((node, i) => {
                    const pulse = 1 + Math.sin(frame * 0.08 + i) * 0.06;
                    return (
                      <g key={i} transform={`translate(${node.x}, ${node.y}) scale(${pulse})`}>
                        <circle cx={0} cy={0} r={node.r + 10} fill={`${node.c}12`} />
                        <circle cx={0} cy={0} r={node.r} fill={`${node.c}28`} stroke={node.c} strokeWidth={node.lbl ? 3 : 1.8} />
                        {node.lbl && (
                          <text x={0} y={6} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fontWeight={900} fill="#FFF">
                            {node.lbl}
                          </text>
                        )}
                      </g>
                    );
                  })}

                  <text x={cx} y={576} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={800} fill={COLORS.layerCommerce}>
                    FIBRA SUBMARINA + WEBHOOKS/GET/POST VERIFICADOS + AUTO-ENLACES
                  </text>

                  {/* 2x2 Marine Biology Strata Cards */}
                  {ecosystems.map((eco, i) => {
                    const enter = easeOutCubic(clamp01((p - 0.18 - i * 0.12) / 0.2));
                    return (
                      <g key={eco.title} opacity={enter} transform={`translate(0, ${(1 - enter) * 20})`}>
                        <rect x={eco.x} y={eco.y} width={372} height={154} rx={22} fill="rgba(3, 18, 30, 0.94)" stroke={eco.color} strokeWidth={2.6} />
                        <rect x={eco.x} y={eco.y} width={10} height={154} rx={5} fill={eco.color} />
                        <text x={eco.x + 28} y={eco.y + 60} fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={eco.color}>
                          {eco.title}
                        </text>
                        <text x={eco.x + 28} y={eco.y + 106} fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
                          {eco.desc}
                        </text>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 5C: STAR EXPERIENTIAL ANIMATION — FIRST-PERSON POV TRIPLE AVATAR (Bird in Air · Human on Land · Fish in Internet Ocean) */}
        {currentId === 's5_fish_serendipity' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bFish.fadeIn }}
          >
            {(() => {
              const p = bFish.progress;
              const cx = STAGE_W / 2;
              // Highlight progresses across the 3 biological first-person realms matching narration:
              // 0.00-0.46: Fish in Internet Ocean, 0.46-0.70: Human on Land, 0.70-1.00: Bird in Air (all 3 stay alive!)
              const fishFocus = p < 0.50;
              const humanFocus = p >= 0.45 && p < 0.72;
              const birdFocus = p >= 0.68;

              const swimX = 160 + ((frame * 3.2) % 560);
              const birdX = 180 + ((frame * 4.0) % 540);
              const walkPulse = Math.sin(frame * 0.25) * 6;

              return (
                <>
                  {/* First-Person POV Header Pill */}
                  <rect x={64} y={56} width={784} height={66} rx={33} fill="rgba(0, 255, 157, 0.12)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
                  <text x={cx} y={96} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} letterSpacing={1.5} fill={COLORS.layerMatrix}>
                    ◉ PRIMERA PERSONA · 3 PLANOS BIOLÓGICOS DEL PLANETA
                  </text>

                  {/* REALM 1 (TOP): AIR / SKY — 🦅 BIRD POV */}
                  <g opacity={birdFocus ? 1 : 0.72}>
                    <rect
                      x={64}
                      y={144}
                      width={784}
                      height={224}
                      rx={24}
                      fill={birdFocus ? 'rgba(0, 229, 255, 0.16)' : 'rgba(4, 20, 36, 0.90)'}
                      stroke={COLORS.layerPhysical}
                      strokeWidth={birdFocus ? 4 : 2.2}
                    />
                    {/* Horizon flight HUD arcs */}
                    <line x1={120} y1={284} x2={792} y2={284} stroke={`${COLORS.layerPhysical}44`} strokeWidth={2} strokeDasharray="10 8" />
                    {/* Stylized Gliding Bird Silhouette + Aerial Routes */}
                    <path d="M 110 258 Q 456 218 802 260" fill="none" stroke={`${COLORS.layerPhysical}66`} strokeWidth={2.2} strokeDasharray="6 8" />
                    <g transform={`translate(${birdX}, ${248 + Math.sin(frame * 0.14) * 9})`}>
                      <path
                        d={`M -44 ${-6 + Math.sin(frame * 0.24) * 12} Q -18 -24 0 -4 Q 18 -24 44 ${-6 + Math.sin(frame * 0.24) * 12}`}
                        fill="none"
                        stroke={COLORS.layerPhysical}
                        strokeWidth={5}
                        strokeLinecap="round"
                      />
                    </g>
                    <text x={94} y={190} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerPhysical}>
                      🦅 MODO AVE · ASPECTOS AÉREOS
                    </text>
                    <text x={94} y={334} fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
                      Vuelas sobre rutas aéreas, atmósfera, clima y ondas globales a 1 Hz
                    </text>
                    <text x={818} y={190} textAnchor="end" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.textSecondary}>
                      ALT +8,400 m
                    </text>
                  </g>

                  {/* REALM 2 (MIDDLE): LAND / STREETS — 🚶 HUMAN POV */}
                  <g opacity={humanFocus ? 1 : 0.72}>
                    <rect
                      x={64}
                      y={394}
                      width={784}
                      height={224}
                      rx={24}
                      fill={humanFocus ? 'rgba(255, 184, 0, 0.16)' : 'rgba(4, 20, 36, 0.90)'}
                      stroke={COLORS.layerCommerce}
                      strokeWidth={humanFocus ? 4 : 2.2}
                    />
                    {/* First-person street perspective converging lines */}
                    <line x1={cx} y1={454} x2={150} y2={606} stroke={`${COLORS.layerCommerce}44`} strokeWidth={2.5} />
                    <line x1={cx} y1={454} x2={762} y2={606} stroke={`${COLORS.layerCommerce}44`} strokeWidth={2.5} />
                    {/* Walking Human POV Indicator */}
                    <g transform={`translate(${cx}, ${522 + walkPulse})`}>
                      <circle cx={0} cy={-26} r={12} fill={COLORS.layerCommerce} />
                      <line x1={0} y1={-12} x2={0} y2={16} stroke={COLORS.layerCommerce} strokeWidth={5} strokeLinecap="round" />
                      <line x1={0} y1={16} x2={-12} y2={34} stroke={COLORS.layerCommerce} strokeWidth={4.5} strokeLinecap="round" />
                      <line x1={0} y1={16} x2={12} y2={34} stroke={COLORS.layerCommerce} strokeWidth={4.5} strokeLinecap="round" />
                    </g>
                    <text x={94} y={440} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerCommerce}>
                      🚶 MODO HUMANO · TIERRA FIRME
                    </text>
                    <text x={94} y={586} fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
                      Caminas por calles reales descubriendo locales, anuncios y mercaditos
                    </text>
                    <text x={818} y={440} textAnchor="end" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.textSecondary}>
                      CALLE · 0 m
                    </text>
                  </g>

                  {/* REALM 3 (BOTTOM HERO): OCEAN / INTERNET — 🐟 FISH POV NAVIGATING URLs */}
                  <g opacity={fishFocus ? 1 : 0.88}>
                    <rect
                      x={64}
                      y={644}
                      width={784}
                      height={386}
                      rx={26}
                      fill={fishFocus ? 'rgba(0, 255, 157, 0.14)' : 'rgba(3, 18, 30, 0.94)'}
                      stroke={COLORS.layerMatrix}
                      strokeWidth={fishFocus ? 4 : 2.5}
                    />
                    <text x={94} y={692} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerMatrix}>
                      🐟 MODO PEZ · NAVEGANDO INTERNET
                    </text>
                    <text x={818} y={692} textAnchor="end" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.layerBioTeal}>
                      -120 m · MAREA
                    </text>

                    {/* Flowing Matrix URL Tide Wave */}
                    <path
                      d={`M 84 824 Q 280 ${786 + Math.sin(frame * 0.1) * 18} 456 824 T 828 824`}
                      fill="none"
                      stroke={COLORS.layerMatrix}
                      strokeWidth={3.5}
                      opacity={0.65}
                    />

                    {/* Swimming Bioluminescent Fish */}
                    <g transform={`translate(${swimX}, ${824 + Math.sin(frame * 0.16) * 14})`}>
                      <path d={`M -34 0 L -60 ${-18 + Math.sin(frame * 0.3) * 7} L -50 0 L -60 ${18 + Math.sin(frame * 0.3) * 7} Z`} fill={COLORS.layerMatrix} />
                      <path d="M -36 0 C -22 -24, 20 -26, 46 0 C 20 26, -22 24, -36 0 Z" fill="rgba(0,255,157,0.32)" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                      <circle cx={26} cy={-4} r={4.5} fill="#FFF" />
                    </g>

                    {/* 4 Serendipity Discovery Pills Opened by the Tide */}
                    {[
                      { k: '▶ VIDEO', x: 92, c: COLORS.layerPhysical },
                      { k: '🖼 IMAGEN', x: 280, c: COLORS.layerBioTeal },
                      { k: '⚡ REEL', x: 468, c: COLORS.layerCommerce },
                      { k: '🔗 ENLACE', x: 656, c: COLORS.layerBio },
                    ].map((pill, idx) => {
                      const pop = easeOutBack(clamp01((p - idx * 0.08) / 0.18));
                      return (
                        <g key={pill.k} opacity={clamp01(pop)}>
                          <rect x={pill.x} y={886} width={166} height={64} rx={16} fill="rgba(4, 20, 36, 0.96)" stroke={pill.c} strokeWidth={2.4} />
                          <text x={pill.x + 83} y={926} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={pill.c}>
                            {pill.k}
                          </text>
                        </g>
                      );
                    })}

                    <text x={cx} y={998} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fontWeight={700} fill={COLORS.textPrimary}>
                      Te dejas guiar por la marea abriendo URLs · Espejo físico ↔ digital
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 5D: STAR VIRAL ANIMATION — Shareable Virtual (lat, lon) "Pass Your Phone Without Passing It" */}
        {currentId === 's5_share_loc' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bShare.fadeIn }}
          >
            {(() => {
              const p = bShare.progress;
              const cx = STAGE_W / 2;
              const travel = easeInOutCubic(clamp01((p - 0.22) / 0.34));
              const synced = p >= 0.56;
              const syncFade = easeOutCubic(clamp01((p - 0.54) / 0.22));

              // Glowing coordinate pin traveling in parabolic arc from Phone A to Phone B
              const pinX = 248 + travel * 416;
              const pinY = 390 - Math.sin(Math.PI * travel) * 210;

              const ads = [
                { t: '🔥 CAFÉ PUERTO -20%', sub: 'Anuncio digital local', c: COLORS.layerCommerce },
                { t: '🎵 MÚSICA EN VIVO 8PM', sub: 'Stream del lugar', c: COLORS.layerPhysical },
                { t: '💎 DROP MARCA LOCAL', sub: 'Oferta en coordenada', c: COLORS.layerMatrix },
              ];

              const renderPhone = (px: number, user: string, active: boolean, alpha: number) => (
                <g transform={`translate(${px}, 228)`}>
                  <rect
                    x={-166}
                    y={0}
                    width={332}
                    height={598}
                    rx={38}
                    fill="rgba(4, 18, 34, 0.96)"
                    stroke={active ? COLORS.layerCommerce : 'rgba(158, 197, 220, 0.32)'}
                    strokeWidth={active ? 4 : 2.5}
                  />
                  {/* Notch */}
                  <rect x={-52} y={14} width={104} height={16} rx={8} fill="#01070E" />
                  <text x={0} y={66} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={active ? COLORS.layerCommerce : COLORS.textSecondary}>
                    {user}
                  </text>

                  {/* Virtual Lat/Lon Pill inside Phone */}
                  <rect x={-140} y={84} width={280} height={68} rx={14} fill={active ? 'rgba(0, 229, 255, 0.16)' : 'rgba(255,255,255,0.04)'} stroke={active ? COLORS.layerPhysical : 'rgba(158,197,220,0.2)'} strokeWidth={2} />
                  <text x={0} y={114} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={800} fill={active ? COLORS.layerPhysical : COLORS.textMuted}>
                    {active ? '📍 20.65341° N' : 'Esperando pin...'}
                  </text>
                  <text x={0} y={140} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={800} fill={active ? COLORS.layerPhysical : COLORS.textMuted}>
                    {active ? '-105.22533° W' : 'Ubicación virtual'}
                  </text>

                  {/* Mirrored Live Digital Ads */}
                  <g opacity={alpha}>
                    {ads.map((ad, idx) => (
                      <g key={ad.t} transform={`translate(0, ${178 + idx * 124})`}>
                        <rect x={-140} y={0} width={280} height={106} rx={16} fill={`${ad.c}16`} stroke={ad.c} strokeWidth={2} />
                        <text x={-122} y={42} fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={ad.c}>
                          {ad.t}
                        </text>
                        <text x={-122} y={76} fontFamily={FONTS.body} fontSize={18} fill={COLORS.textPrimary}>
                          {ad.sub}
                        </text>
                      </g>
                    ))}
                  </g>
                </g>
              );

              return (
                <>
                  <text x={cx} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2} fill={COLORS.layerCommerce}>
                    UBICACIÓN VIRTUAL COMPARTIBLE (LAT, LON)
                  </text>
                  <text x={cx} y={122} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
                    Teletransporte exacto al mismo punto digital y sus anuncios
                  </text>

                  {/* Two Separated Smartphones */}
                  {renderPhone(248, 'TU CELULAR (A)', true, 1)}
                  {renderPhone(664, 'OTRA PERSONA (B)', synced, syncFade)}

                  {/* Arc & Flying Coordinate Pin */}
                  <path
                    d="M 248 220 Q 456 90 664 220"
                    fill="none"
                    stroke={COLORS.layerCommerce}
                    strokeWidth={3.5}
                    strokeDasharray="10 8"
                    opacity={0.75}
                  />
                  {travel > 0 && travel < 1 && (
                    <g transform={`translate(${pinX}, ${pinY})`}>
                      <rect x={-118} y={-32} width={236} height={64} rx={32} fill={COLORS.layerCommerce} />
                      <text x={0} y={8} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill="#020810">
                        📍 SHARE (lat, lon)
                      </text>
                    </g>
                  )}

                  {/* Memorable Quote Callout */}
                  <g opacity={0.35 + syncFade * 0.65}>
                    <rect x={76} y={866} width={760} height={148} rx={24} fill="rgba(255, 184, 0, 0.16)" stroke={COLORS.layerCommerce} strokeWidth={3} />
                    <text x={cx} y={926} textAnchor="middle" fontFamily={FONTS.display} fontSize={32} fontWeight={900} fill={COLORS.textPrimary}>
                      "Como pasarle tu celular… sin pasárselo"
                    </text>
                    <text x={cx} y={978} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={700} fill={COLORS.layerMatrix}>
                      MISMA COORDENADA VIRTUAL · MISMOS ANUNCIOS EN ESPEJO
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 5E: LIVE MERCADITOS DIGITALES (Replacing Ephemeral WhatsApp Statuses) */}
        {currentId === 's5_mercaditos' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bMkt.fadeIn }}
          >
            {(() => {
              const p = bMkt.progress;
              const cx = STAGE_W / 2;
              const marketIn = easeOutCubic(clamp01((p - 0.22) / 0.25));
              const salesTick = Math.floor(frame / 22);

              const stalls = [
                { icon: '🌮', name: 'ANTOJITOS DEL PUERTO', price: '$85 MXN', tag: 'COMIDA EN VIVO', x: 82, y: 454, c: COLORS.layerCommerce },
                { icon: '👟', name: 'SNEAKERS LOCALES', price: '$1,250 MXN', tag: 'ENVÍO HOY', x: 472, y: 454, c: COLORS.layerPhysical },
                { icon: '🎨', name: 'ARTESANÍAS COSTA', price: '$390 MXN', tag: 'HECHO A MANO', x: 82, y: 694, c: COLORS.layerBio },
                { icon: '☕', name: 'CAFÉ DE ALTURA', price: '$210 MXN', tag: 'TOSTADO HOY', x: 472, y: 694, c: COLORS.layerMatrix },
              ];

              return (
                <>
                  {/* Top Fading Problem: WhatsApp Statuses */}
                  <rect x={82} y={70} width={748} height={198} rx={24} fill="rgba(255, 59, 92, 0.08)" stroke={`${COLORS.layerAlert}88`} strokeWidth={2.5} strokeDasharray="8 8" />
                  <text x={cx} y={118} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={800} fill={COLORS.layerAlert}>
                    ANTES: PUBLICAR EN ESTADOS DE WHATSAPP
                  </text>
                  <g opacity={0.75}>
                    {[0, 1, 2, 3].map((k) => (
                      <circle key={k} cx={226 + k * 150} cy={176} r={30} fill="none" stroke={COLORS.textMuted} strokeWidth={3} strokeDasharray="12 6" />
                    ))}
                  </g>
                  <text x={cx} y={240} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.textSecondary}>
                    ✕ Desaparece en 24h   ·   ✕ Solo lo ven tus contactos   ·   ✕ Sin mapa
                  </text>

                  {/* Golden Upgrade Arrow */}
                  <line x1={cx} y1={268} x2={cx} y2={352} stroke={COLORS.layerCommerce} strokeWidth={5} />
                  <polygon points={`${cx},368 ${cx - 18},342 ${cx + 18},342`} fill={COLORS.layerCommerce} />

                  {/* Live Digital Markets Marketplace Grid */}
                  <g opacity={marketIn} transform={`translate(0, ${(1 - marketIn) * 28})`}>
                    <text x={cx} y={418} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerCommerce}>
                      MERCADITOS DIGITALES EN TIEMPO REAL · EN VIVO
                    </text>

                    {stalls.map((st, idx) => {
                      const saleNow = (salesTick + idx) % 4 === 0;
                      return (
                        <g key={st.name}>
                          <rect
                            x={st.x}
                            y={st.y}
                            width={358}
                            height={212}
                            rx={22}
                            fill="rgba(5, 22, 38, 0.95)"
                            stroke={saleNow ? COLORS.layerMatrix : st.c}
                            strokeWidth={saleNow ? 3.5 : 2.5}
                          />
                          <text x={st.x + 24} y={st.y + 52} fontSize={36}>
                            {st.icon}
                          </text>
                          <rect x={st.x + 224} y={st.y + 22} width={112} height={34} rx={17} fill="rgba(0, 255, 157, 0.18)" stroke={COLORS.layerMatrix} strokeWidth={1.5} />
                          <text x={st.x + 280} y={st.y + 45} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fontWeight={800} fill={COLORS.layerMatrix}>
                            ● EN VIVO
                          </text>

                          <text x={st.x + 24} y={st.y + 102} fontFamily={FONTS.display} fontSize={22} fontWeight={800} fill={COLORS.textPrimary}>
                            {st.name}
                          </text>
                          <text x={st.x + 24} y={st.y + 136} fontFamily={FONTS.mono} fontSize={17} fill={st.c}>
                            {st.tag}
                          </text>
                          <text x={st.x + 24} y={st.y + 184} fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill="#FFF">
                            {st.price}
                          </text>
                          {saleNow && (
                            <text x={st.x + 334} y={st.y + 184} textAnchor="end" fontFamily={FONTS.mono} fontSize={17} fontWeight={900} fill={COLORS.layerMatrix}>
                              +1 VENTA ✓
                            </text>
                          )}
                        </g>
                      );
                    })}

                    <rect x={64} y={934} width={784} height={92} rx={20} fill="rgba(0, 255, 157, 0.14)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
                    <text x={cx} y={973} textAnchor="middle" fontFamily={FONTS.display} fontSize={21} fontWeight={800} fill={COLORS.textPrimary}>
                      Cualquiera descubre mercados vivos y compra en línea real
                    </text>
                    <text x={cx} y={1008} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={700} fill={COLORS.layerCommerce}>
                      ANCLADO AL MAPA · COMPARTIBLE POR (LAT, LON) · SIN INTERMEDIARIOS
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 5F: LIVE SURVEYS & 6 REAL PROBABILITY DISTRIBUTIONS (Bernoulli, Binomial, Poisson, Exponential, Normal, Uniform Ed25519) */}
        {currentId === 's5_surveys_stats' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bStats.fadeIn }}
          >
            {(() => {
              const p = bStats.progress;
              const cx = STAGE_W / 2;
              const activeIdx = Math.min(5, Math.floor(clamp01((p - 0.14) / 0.80) * 6));
              const cw = 376;
              const ch = 258;
              const colsX = [64, 472];
              const rowsY = [148, 424, 700];

              // Exact statistical distributions
              const binom = [0.006, 0.04, 0.121, 0.215, 0.251, 0.201, 0.111, 0.042, 0.011, 0.002, 0.0001];
              const poisson = [0.05, 0.149, 0.224, 0.224, 0.168, 0.101, 0.05, 0.022, 0.008, 0.003];

              const expPts: string[] = [];
              const expArea: string[] = ['0,114'];
              for (let i = 0; i <= 32; i++) {
                const t = (i / 32) * 12;
                const x = (i / 32) * 316;
                const y = 114 - Math.exp(-0.32 * t) * 102;
                expPts.push(`${x.toFixed(1)},${y.toFixed(1)}`);
                expArea.push(`${x.toFixed(1)},${y.toFixed(1)}`);
              }
              expArea.push('316,114');

              const normPts: string[] = [];
              const normTail: string[] = [];
              for (let i = 0; i <= 40; i++) {
                const xv = 0.2 + (i / 40) * 5.6; // 0.2..5.8 (mean=3.0, sd=1.0)
                const px = (i / 40) * 316;
                const g = Math.exp(-0.5 * Math.pow((xv - 3.0) / 1.0, 2));
                const py = 114 - g * 100;
                normPts.push(`${px.toFixed(1)},${py.toFixed(1)}`);
                if (xv >= 4.0) {
                  if (normTail.length === 0) normTail.push(`${px.toFixed(1)},114`);
                  normTail.push(`${px.toFixed(1)},${py.toFixed(1)}`);
                }
              }
              normTail.push('316,114');

              const winningTicket = Math.floor(frame / 18) % 10;

              const cardStyle = (idx: number, color: string) => {
                const lit = idx <= activeIdx;
                const focused = idx === activeIdx;
                return {
                  opacity: lit ? 1 : 0.38,
                  stroke: focused ? color : lit ? `${color}99` : 'rgba(158,197,220,0.2)',
                  strokeWidth: focused ? 3.5 : 2,
                  fill: focused ? `${color}14` : 'rgba(4, 20, 36, 0.94)',
                };
              };

              return (
                <>
                  <text x={cx} y={76} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} letterSpacing={1.8} fill={COLORS.layerPhysical}>
                    ENCUESTAS VIVAS · ANÁLISIS PROBABILÍSTICO REAL
                  </text>
                  <text x={cx} y={114} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                    Cada pregunta sobre datos reales (0 PII) usa su distribución exacta
                  </text>

                  {/* 1. BERNOULLI */}
                  {(() => {
                    const st = cardStyle(0, COLORS.layerPhysical);
                    const grow = easeOutCubic(clamp01((p - 0.10) / 0.14));
                    return (
                      <g transform={`translate(${colsX[0]}, ${rowsY[0]})`} opacity={st.opacity}>
                        <rect x={0} y={0} width={cw} height={ch} rx={20} fill={st.fill} stroke={st.stroke} strokeWidth={st.strokeWidth} />
                        <text x={22} y={38} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerPhysical}>
                          1 · BERNOULLI
                        </text>
                        <text x={22} y={66} fontFamily={FONTS.body} fontSize={18} fill={COLORS.textPrimary}>
                          ¿El cliente compra? (Sí / No)
                        </text>
                        <g transform="translate(30, 96)">
                          <line x1={0} y1={114} x2={316} y2={114} stroke="rgba(158,197,220,0.28)" strokeWidth={1.5} />
                          <rect x={54} y={114 - 88 * grow} width={78} height={88 * grow} rx={8} fill={COLORS.textMuted} opacity={0.85} />
                          <text x={93} y={104 - 88 * grow} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.textSecondary}>
                            60%
                          </text>
                          <text x={93} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fill={COLORS.textSecondary}>
                            NO
                          </text>

                          <rect x={184} y={114 - 60 * grow} width={78} height={60 * grow} rx={8} fill={COLORS.layerPhysical} />
                          <text x={223} y={104 - 60 * grow} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={900} fill={COLORS.layerPhysical}>
                            40%
                          </text>
                          <text x={223} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={800} fill={COLORS.layerPhysical}>
                            SÍ
                          </text>
                        </g>
                      </g>
                    );
                  })()}

                  {/* 2. BINOMIAL */}
                  {(() => {
                    const st = cardStyle(1, COLORS.layerBioTeal);
                    const grow = easeOutCubic(clamp01((p - 0.24) / 0.14));
                    return (
                      <g transform={`translate(${colsX[1]}, ${rowsY[0]})`} opacity={st.opacity}>
                        <rect x={0} y={0} width={cw} height={ch} rx={20} fill={st.fill} stroke={st.stroke} strokeWidth={st.strokeWidth} />
                        <text x={22} y={38} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerBioTeal}>
                          2 · BINOMIAL
                        </text>
                        <text x={22} y={66} fontFamily={FONTS.body} fontSize={18} fill={COLORS.textPrimary}>
                          ¿Cuántos de 10 convierten?
                        </text>
                        <g transform="translate(30, 96)">
                          <line x1={0} y1={114} x2={316} y2={114} stroke="rgba(158,197,220,0.28)" strokeWidth={1.5} />
                          {binom.map((v, k) => {
                            const h = (v / 0.26) * 98 * grow;
                            const isPeak = k === 4;
                            return (
                              <rect
                                key={k}
                                x={4 + k * 28}
                                y={114 - h}
                                width={21}
                                height={h}
                                rx={4}
                                fill={isPeak ? COLORS.layerCommerce : COLORS.layerBioTeal}
                                opacity={isPeak ? 1 : 0.8}
                              />
                            );
                          })}
                          <text x={158} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fill={COLORS.layerCommerce}>
                            n=10 · pico esperado k=4
                          </text>
                        </g>
                      </g>
                    );
                  })()}

                  {/* 3. POISSON */}
                  {(() => {
                    const st = cardStyle(2, COLORS.layerMatrix);
                    const grow = easeOutCubic(clamp01((p - 0.38) / 0.14));
                    return (
                      <g transform={`translate(${colsX[0]}, ${rowsY[1]})`} opacity={st.opacity}>
                        <rect x={0} y={0} width={cw} height={ch} rx={20} fill={st.fill} stroke={st.stroke} strokeWidth={st.strokeWidth} />
                        <text x={22} y={38} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerMatrix}>
                          3 · POISSON
                        </text>
                        <text x={22} y={66} fontFamily={FONTS.body} fontSize={18} fill={COLORS.textPrimary}>
                          ¿Cuántos llegan en 10 min?
                        </text>
                        <g transform="translate(30, 96)">
                          <line x1={0} y1={114} x2={316} y2={114} stroke="rgba(158,197,220,0.28)" strokeWidth={1.5} />
                          {poisson.map((v, k) => {
                            const h = (v / 0.23) * 98 * grow;
                            return (
                              <rect
                                key={k}
                                x={6 + k * 31}
                                y={114 - h}
                                width={23}
                                height={h}
                                rx={4}
                                fill={k === 3 ? COLORS.layerMatrix : COLORS.layerPhysical}
                                opacity={k === 3 ? 1 : 0.72}
                              />
                            );
                          })}
                          <text x={158} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fill={COLORS.layerMatrix}>
                            Ritmo medio λ = 3 / 10 min
                          </text>
                        </g>
                      </g>
                    );
                  })()}

                  {/* 4. EXPONENCIAL */}
                  {(() => {
                    const st = cardStyle(3, COLORS.layerBio);
                    return (
                      <g transform={`translate(${colsX[1]}, ${rowsY[1]})`} opacity={st.opacity}>
                        <rect x={0} y={0} width={cw} height={ch} rx={20} fill={st.fill} stroke={st.stroke} strokeWidth={st.strokeWidth} />
                        <text x={22} y={38} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerBio}>
                          4 · EXPONENCIAL
                        </text>
                        <text x={22} y={66} fontFamily={FONTS.body} fontSize={18} fill={COLORS.textPrimary}>
                          ¿Espera al próximo cliente?
                        </text>
                        <g transform="translate(30, 96)">
                          <line x1={0} y1={114} x2={316} y2={114} stroke="rgba(158,197,220,0.28)" strokeWidth={1.5} />
                          <polygon points={expArea.join(' ')} fill="rgba(168, 85, 247, 0.22)" />
                          <polyline points={expPts.join(' ')} fill="none" stroke={COLORS.layerBio} strokeWidth={3.5} />
                          <text x={158} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fill={COLORS.layerBio}>
                            Densidad · 0 → 12 min espera
                          </text>
                        </g>
                      </g>
                    );
                  })()}

                  {/* 5. NORMAL */}
                  {(() => {
                    const st = cardStyle(4, COLORS.layerCommerce);
                    return (
                      <g transform={`translate(${colsX[0]}, ${rowsY[2]})`} opacity={st.opacity}>
                        <rect x={0} y={0} width={cw} height={ch} rx={20} fill={st.fill} stroke={st.stroke} strokeWidth={st.strokeWidth} />
                        <text x={22} y={38} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerCommerce}>
                          5 · NORMAL (GAUSS)
                        </text>
                        <text x={22} y={66} fontFamily={FONTS.body} fontSize={18} fill={COLORS.textPrimary}>
                          ¿Qué % tarda más de 4 min?
                        </text>
                        <g transform="translate(30, 96)">
                          <line x1={0} y1={114} x2={316} y2={114} stroke="rgba(158,197,220,0.28)" strokeWidth={1.5} />
                          <polygon points={normTail.join(' ')} fill="rgba(255, 59, 92, 0.45)" />
                          <polyline points={normPts.join(' ')} fill="none" stroke={COLORS.layerCommerce} strokeWidth={3.5} />
                          <text x={274} y={62} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.layerAlert}>
                            ≈ 16%
                          </text>
                          <text x={158} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fill={COLORS.layerCommerce}>
                            Cola &gt; 4 min · Tiempo de servicio
                          </text>
                        </g>
                      </g>
                    );
                  })()}

                  {/* 6. UNIFORME DISCRETA + FARO Ed25519 */}
                  {(() => {
                    const st = cardStyle(5, COLORS.layerMatrix);
                    return (
                      <g transform={`translate(${colsX[1]}, ${rowsY[2]})`} opacity={st.opacity}>
                        <rect x={0} y={0} width={cw} height={ch} rx={20} fill={st.fill} stroke={st.stroke} strokeWidth={st.strokeWidth} />
                        <text x={22} y={38} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerMatrix}>
                          6 · UNIFORME
                        </text>
                        <text x={22} y={66} fontFamily={FONTS.body} fontSize={18} fill={COLORS.textPrimary}>
                          Sorteos verificables (10% c/u)
                        </text>
                        <g transform="translate(30, 96)">
                          <line x1={0} y1={114} x2={316} y2={114} stroke="rgba(158,197,220,0.28)" strokeWidth={1.5} />
                          {Array.from({ length: 10 }, (_, k) => {
                            const win = k === winningTicket;
                            return (
                              <rect
                                key={k}
                                x={6 + k * 31}
                                y={34}
                                width={23}
                                height={80}
                                rx={4}
                                fill={win ? COLORS.layerCommerce : COLORS.layerMatrix}
                                opacity={win ? 1 : 0.58}
                              />
                            );
                          })}
                          <text x={158} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fontWeight={800} fill={COLORS.layerCommerce}>
                            ✓ FARO PÚBLICO Ed25519 · JUSTO
                          </text>
                        </g>
                      </g>
                    );
                  })()}

                  {/* Bottom Synthesis Banner */}
                  <rect x={64} y={980} width={784} height={68} rx={18} fill="rgba(0, 229, 255, 0.12)" stroke={COLORS.layerPhysical} strokeWidth={2.2} />
                  <text x={cx} y={1022} textAnchor="middle" fontFamily={FONTS.display} fontSize={21} fontWeight={800} fill={COLORS.textPrimary}>
                    Encuestas en vivo + estadística real sobre el tráfico del ecosistema
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 5G: B2B Niche Radar (physical_only) + Brands Stream + DaaS (Heatmap, Top 5, Scoped API Keys) */}
        {currentId === 's5_radar_daas' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bDaas.fadeIn }}
          >
            {(() => {
              const p = bDaas.progress;
              const cx = STAGE_W / 2;
              const daasIn = easeOutCubic(clamp01((p - 0.34) / 0.24));

              return (
                <>
                  {/* Top Half: Dual Layer Niche Radar (physical_only) */}
                  <rect x={68} y={66} width={776} height={382} rx={24} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={2.8} />
                  <text x={cx} y={114} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerCommerce}>
                    RADAR B2B DE NICHOS · FÍSICO VS. DIGITAL
                  </text>

                  {/* Isometric Map Planes */}
                  <polygon points="184,248 476,168 768,248 476,328" fill="rgba(0, 229, 255, 0.12)" stroke={COLORS.layerPhysical} strokeWidth={2.2} />
                  <polygon points="184,332 476,252 768,332 476,412" fill="rgba(0, 255, 157, 0.10)" stroke={COLORS.layerMatrix} strokeWidth={2.2} />
                  <text x={94} y={252} fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerPhysical}>FÍSICO</text>
                  <text x={88} y={336} fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerMatrix}>DIGITAL</text>

                  {/* Matched vs physical_only Markers */}
                  {[
                    { x: 350, y: 236, offline: false },
                    { x: 468, y: 214, offline: true },
                    { x: 560, y: 266, offline: true },
                    { x: 416, y: 292, offline: false },
                  ].map((pt, i) => (
                    <g key={i}>
                      {pt.offline && (
                        <circle
                          cx={pt.x}
                          cy={pt.y}
                          r={14 + ((frame * 1.8 + i * 20) % 34)}
                          fill="none"
                          stroke={COLORS.layerCommerce}
                          strokeWidth={2.8}
                          opacity={0.85}
                        />
                      )}
                      <circle cx={pt.x} cy={pt.y} r={10} fill={pt.offline ? COLORS.layerCommerce : COLORS.layerMatrix} />
                      {pt.offline && i === 1 && (
                        <text x={pt.x + 22} y={pt.y - 10} fontFamily={FONTS.mono} fontSize={17} fontWeight={900} fill={COLORS.layerCommerce}>
                          ★ physical_only (sin web)
                        </text>
                      )}
                    </g>
                  ))}

                  {/* Bottom Half: Data-as-a-Service (Brands Stream + Heatmap + Top 5 + API Keys) */}
                  <g opacity={daasIn} transform={`translate(0, ${(1 - daasIn) * 28})`}>
                    <rect x={68} y={482} width={776} height={542} rx={26} fill="rgba(4, 18, 34, 0.96)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                    <text x={cx} y={534} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
                      DATA-AS-A-SERVICE · STREAM DE MARCAS Y ANÁLISIS
                    </text>

                    {/* Left Widget: Quadkey Anonymized Heatmap */}
                    <rect x={98} y={562} width={346} height={290} rx={18} fill="rgba(255,255,255,0.03)" stroke={`${COLORS.layerPhysical}66`} strokeWidth={2} />
                    <text x={271} y={598} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerPhysical}>
                      MAPA DE CALOR QUADKEY
                    </text>
                    {Array.from({ length: 16 }, (_, idx) => {
                      const r = Math.floor(idx / 4);
                      const c = idx % 4;
                      const heat = ((idx * 17 + Math.floor(frame / 12)) % 10) / 10;
                      const col =
                        heat > 0.7
                          ? COLORS.layerAlert
                          : heat > 0.4
                            ? COLORS.layerCommerce
                            : COLORS.layerPhysical;
                      return (
                        <rect
                          key={idx}
                          x={132 + c * 70}
                          y={618 + r * 52}
                          width={60}
                          height={44}
                          rx={8}
                          fill={col}
                          opacity={0.22 + heat * 0.7}
                        />
                      );
                    })}

                    {/* Right Widget: Top 5 Plazas Live Ranking */}
                    <rect x={468} y={562} width={346} height={290} rx={18} fill="rgba(255,255,255,0.03)" stroke={`${COLORS.layerCommerce}66`} strokeWidth={2} />
                    <text x={641} y={598} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerCommerce}>
                      TOP 5 PLAZAS ACTIVAS
                    </text>
                    {[
                      { p: '#1 Malecón Centro', w: 260 },
                      { p: '#2 Marina Sur', w: 215 },
                      { p: '#3 Plaza Galerías', w: 185 },
                      { p: '#4 Zona Romántica', w: 155 },
                      { p: '#5 Puerto Norte', w: 120 },
                    ].map((row, rIdx) => (
                      <g key={row.p}>
                        <text x={490} y={634 + rIdx * 46} fontFamily={FONTS.body} fontSize={16} fill={COLORS.textPrimary}>
                          {row.p}
                        </text>
                        <rect
                          x={490}
                          y={642 + rIdx * 46}
                          width={row.w * daasIn}
                          height={12}
                          rx={6}
                          fill={rIdx === 0 ? COLORS.layerCommerce : COLORS.layerMatrix}
                        />
                      </g>
                    ))}

                    {/* Bottom Strip: Live Brand Stream + Commercial API Keys */}
                    <rect x={98} y={874} width={716} height={118} rx={18} fill="rgba(255, 184, 0, 0.12)" stroke={COLORS.layerCommerce} strokeWidth={2.2} />
                    <text x={cx} y={918} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerCommerce}>
                      LIVE STREAM DE MARCAS + API KEYS POR ALCANCE
                    </text>
                    <text x={cx} y={958} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
                      scopes: [brands_stream · heatmap_insights · keys · alerts]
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
