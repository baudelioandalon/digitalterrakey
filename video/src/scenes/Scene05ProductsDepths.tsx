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
  const bDaas = getBeatState(frame, 's5_radar_daas');

  const currentId = activeBeat.id;
  const activeAccent =
    currentId === 's5_depths_ecosystem' || currentId === 's5_fish_serendipity'
      ? COLORS.layerMatrix
      : currentId === 's5_surface'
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

        {/* 5B: Las Profundidades 3D Vision Matrix — Biological Marine Internet Ecosystems */}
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

              // Deterministic Matrix Rain columns forming 3D submarine perspective
              const rainCols = Array.from({ length: 22 }, (_, i) => ({
                x: 56 + i * 39,
                speed: 4 + (i % 5) * 1.8,
                offset: rng() * 900,
                len: 6 + (i % 4),
              }));

              const ecosystems = [
                {
                  title: 'AGUA SALADA · ARRECIFES',
                  desc: 'Internet público abierto e indexado (sitios + enlaces)',
                  color: COLORS.layerMatrix,
                  y: 170,
                  depthLbl: '-40 m',
                },
                {
                  title: 'AGUA DULCE · LAGUNAS',
                  desc: 'Redes curadas, institucionales y académicas',
                  color: COLORS.layerPhysical,
                  y: 380,
                  depthLbl: '-180 m',
                },
                {
                  title: 'ESTUARIOS · PUENTES API',
                  desc: 'Zonas mixtas conectando redes privadas con la web',
                  color: COLORS.layerBioTeal,
                  y: 590,
                  depthLbl: '-450 m',
                },
                {
                  title: 'FOSAS ABISALES · BASES PROFUNDAS',
                  desc: 'Grandes bases de datos y archivos masivos de internet',
                  color: COLORS.layerBio,
                  y: 800,
                  depthLbl: '-3,800 m',
                },
              ];

              return (
                <>
                  {/* 3D Perspective Tunnel Grids */}
                  <g opacity={0.42}>
                    {[0, 1, 2, 3, 4].map((k) => {
                      const s = 0.25 + ((k * 0.2 + ((frame * 0.015) % 0.2)));
                      const w = STAGE_W * s;
                      const h = STAGE_H * s * 0.85;
                      return (
                        <rect
                          key={k}
                          x={(STAGE_W - w) / 2}
                          y={(STAGE_H - h) / 2}
                          width={w}
                          height={h}
                          rx={18}
                          fill="none"
                          stroke={COLORS.layerMatrix}
                          strokeWidth={1.6}
                        />
                      );
                    })}
                  </g>

                  {/* Cascading Matrix Rain Backdrop */}
                  {rainCols.map((col, idx) => (
                    <g key={idx} opacity={0.28}>
                      {Array.from({ length: col.len }, (_, k) => {
                        const gy =
                          ((col.offset + frame * col.speed - k * 34) % 1060 + 1060) % 1060 + 30;
                        const ch = MATRIX_GLYPHS[(idx * 7 + k * 3 + Math.floor(frame / 4)) % MATRIX_GLYPHS.length];
                        return (
                          <text
                            key={k}
                            x={col.x}
                            y={gy}
                            fontFamily={FONTS.mono}
                            fontSize={22}
                            fontWeight={700}
                            fill={k === 0 ? '#E8FFF6' : COLORS.layerMatrix}
                          >
                            {ch}
                          </text>
                        );
                      })}
                    </g>
                  ))}

                  <text x={cx} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2.2} fill={COLORS.layerMatrix}>
                    SUBMARINO 3D · VISIÓN MATRIX (ARCHITECT:v3.0.0)
                  </text>
                  <text x={cx} y={122} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
                    Internet mapeado como ecosistemas biológicos marinos reales
                  </text>

                  {/* 4 Marine Depth Ecosystem Strata */}
                  {ecosystems.map((eco, i) => {
                    const enter = easeOutCubic(clamp01((p - i * 0.16) / 0.22));
                    return (
                      <g
                        key={eco.title}
                        opacity={enter}
                        transform={`translate(0, ${(1 - enter) * 28})`}
                      >
                        <rect
                          x={76}
                          y={eco.y}
                          width={760}
                          height={166}
                          rx={24}
                          fill="rgba(2, 16, 26, 0.90)"
                          stroke={eco.color}
                          strokeWidth={3}
                        />
                        <rect x={76} y={eco.y} width={14} height={166} rx={7} fill={eco.color} />
                        <text x={118} y={eco.y + 58} fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={eco.color}>
                          {eco.title}
                        </text>
                        <text x={118} y={eco.y + 104} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                          {eco.desc}
                        </text>
                        <rect x={684} y={eco.y + 24} width={124} height={42} rx={21} fill={`${eco.color}22`} stroke={eco.color} strokeWidth={1.8} />
                        <text x={746} y={eco.y + 52} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={eco.color}>
                          {eco.depthLbl}
                        </text>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 5C: STAR EXPERIENTIAL ANIMATION — Swim Like a Fish Guided by the Tide Across URLs */}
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
              const fishX = 160 + easeInOutCubic(p) * 580;
              const fishY = 580 + Math.sin(p * Math.PI * 3.5) * 65;

              const mediaCards = [
                {
                  kind: '▶ VIDEO',
                  url: 'https://reef.ocean/doc-4k',
                  color: COLORS.layerPhysical,
                  x: 214,
                  y: 344,
                  at: 0.14,
                },
                {
                  kind: '🖼 IMAGEN',
                  url: 'https://coast.art/mural-live',
                  color: COLORS.layerBioTeal,
                  x: 682,
                  y: 376,
                  at: 0.34,
                },
                {
                  kind: '⚡ REEL',
                  url: 'https://tide.live/reel-99',
                  color: COLORS.layerCommerce,
                  x: 234,
                  y: 800,
                  at: 0.54,
                },
                {
                  kind: '🔗 ENLACE',
                  url: 'https://atlas.bio/estuario',
                  color: COLORS.layerBio,
                  x: 676,
                  y: 818,
                  at: 0.72,
                },
              ];

              return (
                <>
                  {/* Upper Mirror Horizon: Physical World Reflected into Digital Ocean */}
                  <rect x={64} y={64} width={784} height={154} rx={22} fill="rgba(0, 229, 255, 0.10)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                  <text x={cx} y={108} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.layerPhysical}>
                    MUNDO FÍSICO EN SUPERFICIE (CIUDADES · COSTAS · NEGOCIOS)
                  </text>
                  {/* City + Coastline Silhouette */}
                  <path
                    d="M 110 198 L 110 162 L 154 162 L 154 140 L 194 140 L 194 198 L 240 198 L 240 150 L 294 150 L 294 198 L 360 198 L 390 132 L 420 198 L 520 198 L 548 152 L 600 152 L 600 198 L 650 198 L 680 136 L 736 136 L 736 198 L 800 198"
                    fill="rgba(0, 229, 255, 0.25)"
                    stroke={COLORS.layerPhysical}
                    strokeWidth={2.2}
                  />
                  {/* Mirror Divider Line */}
                  <line x1={54} y1={236} x2={STAGE_W - 54} y2={236} stroke={COLORS.layerMatrix} strokeWidth={3.5} strokeDasharray="10 6" />
                  <text x={cx} y={268} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.layerMatrix}>
                    ⇅ ESPEJO VIVO: MUNDO FÍSICO REFLEJADO EN LO DIGITAL ⇅
                  </text>

                  {/* Flowing Matrix Tide Ribbons Carrying URLs */}
                  {[0, 1, 2].map((r) => {
                    const yBase = 520 + r * 62;
                    const pts: string[] = [];
                    for (let x = 54; x <= STAGE_W - 54; x += 24) {
                      const y = yBase + Math.sin(x * 0.012 - frame * 0.09 + r * 1.4) * 32;
                      pts.push(`${x},${y.toFixed(1)}`);
                    }
                    return (
                      <polyline
                        key={r}
                        points={pts.join(' ')}
                        fill="none"
                        stroke={r === 1 ? COLORS.layerMatrix : COLORS.layerBioTeal}
                        strokeWidth={3}
                        opacity={0.48}
                      />
                    );
                  })}

                  {/* Bioluminescent Explorer Fish Guided by the Tide */}
                  <g transform={`translate(${fishX}, ${fishY})`}>
                    {/* Glowing wake */}
                    <circle cx={-30} cy={0} r={62} fill="rgba(0, 255, 157, 0.14)" />
                    <path
                      d={`M -48 0 L -86 ${-26 + Math.sin(frame * 0.3) * 10} L -74 0 L -86 ${26 + Math.sin(frame * 0.3) * 10} Z`}
                      fill={COLORS.layerMatrix}
                    />
                    <path
                      d="M -50 0 C -32 -34, 28 -36, 64 0 C 28 36, -32 34, -50 0 Z"
                      fill="rgba(0, 255, 157, 0.30)"
                      stroke={COLORS.layerMatrix}
                      strokeWidth={4}
                    />
                    <circle cx={38} cy={-6} r={6} fill="#FFF" />
                    <text x={0} y={64} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.layerMatrix}>
                      TÚ NAVEGANDO LA MAREA
                    </text>
                  </g>

                  {/* 4 Serendipitous Media Cards Blooming Open as Fish Swims Past */}
                  {mediaCards.map((card) => {
                    const pop = easeOutBack(clamp01((p - card.at) / 0.18));
                    return (
                      <g
                        key={card.kind}
                        opacity={clamp01(pop)}
                        transform={`translate(${card.x}, ${card.y}) scale(${0.65 + clamp01(pop) * 0.35})`}
                      >
                        <rect x={-168} y={-62} width={336} height={124} rx={20} fill="rgba(4, 20, 36, 0.95)" stroke={card.color} strokeWidth={3} />
                        <text x={-144} y={-20} fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={card.color}>
                          {card.kind}
                        </text>
                        <text x={-144} y={14} fontFamily={FONTS.mono} fontSize={17} fill={COLORS.textPrimary}>
                          {card.url}
                        </text>
                        <text x={-144} y={44} fontFamily={FONTS.body} fontSize={17} fill={COLORS.textSecondary}>
                          Abierto por serendipia de la marea
                        </text>
                      </g>
                    );
                  })}

                  <rect x={64} y={946} width={784} height={82} rx={20} fill="rgba(0, 255, 157, 0.12)" stroke={COLORS.layerMatrix} strokeWidth={2.2} />
                  <text x={cx} y={995} textAnchor="middle" fontFamily={FONTS.display} fontSize={21} fontWeight={800} fill={COLORS.textPrimary}>
                    Descubrimiento orgánico guiado por la marea de todo internet
                  </text>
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

        {/* 5F: B2B Niche Radar (physical_only) + Brands Stream + DaaS (Heatmap, Top 5, Scoped API Keys) */}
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
