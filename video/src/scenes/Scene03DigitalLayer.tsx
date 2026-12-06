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
import { COLORS, FONTS, SAFE_ZONE } from '../tokens';

const STAGE_W = SAFE_ZONE.contentWidth;
const STAGE_H = SAFE_ZONE.stageHeight;

const SAMPLE_SHA3 =
  'b7f84c2e19a0d53e814c6a92f01b77d4e8c32a159f06e4d2c71a8b39e504f1a2';

export const Scene03DigitalLayer: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[2];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
  );
  const hb = pulse1Hz(frame);

  const bTide = getBeatState(frame, 's3_tide');
  const bBrands = getBeatState(frame, 's3_brands_api');
  const bSym = getBeatState(frame, 's3_symbionts');
  const bTwo = getBeatState(frame, 's3_two_char');
  const bPing = getBeatState(frame, 's3_ping');
  const bKraken = getBeatState(frame, 's3_kraken');

  const currentId = activeBeat.id;
  const activeAccent =
    currentId === 's3_brands_api'
      ? COLORS.layerCommerce
      : currentId === 's3_symbionts'
        ? COLORS.layerBioTeal
        : currentId === 's3_kraken'
          ? COLORS.layerAlert
          : currentId === 's3_ping'
            ? COLORS.layerPhysical
            : COLORS.layerMatrix;

  return (
    <AbsoluteFill>
      <AbyssBackground depth={scene.depth} accent={activeAccent} />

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
        {/* 3A: Live Digital Tide (GDELT, Wikimedia SSE, RSS, Geo Accounts) */}
        {currentId === 's3_tide' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bTide.fadeIn }}
          >
            {(() => {
              const sources = [
                { name: 'GDELT LIVE', sub: 'Noticias globales', color: COLORS.layerMatrix, x: 136 },
                { name: 'WIKIMEDIA', sub: 'EventStreams SSE', color: COLORS.layerPhysical, x: 350 },
                { name: 'RSS / ATOM', sub: 'Feeds regionales', color: COLORS.layerBioTeal, x: 564 },
                { name: 'GEO CUENTAS', sub: 'Medios en mapa', color: COLORS.layerCommerce, x: 776 },
              ];
              return (
                <>
                  <text
                    x={STAGE_W / 2}
                    y={72}
                    textAnchor="middle"
                    fontFamily={FONTS.mono}
                    fontSize={22}
                    fontWeight={800}
                    letterSpacing={2}
                    fill={COLORS.layerMatrix}
                  >
                    FLUJO CONTINUO DE INTERNET EN TIEMPO REAL
                  </text>

                  {/* 4 Parallel Data Lanes */}
                  {sources.map((src, idx) => (
                    <g key={src.name}>
                      <rect
                        x={src.x - 94}
                        y={114}
                        width={188}
                        height={110}
                        rx={18}
                        fill="rgba(4, 20, 36, 0.92)"
                        stroke={src.color}
                        strokeWidth={2.5}
                      />
                      <text x={src.x} y={160} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={src.color}>
                        {src.name}
                      </text>
                      <text x={src.x} y={194} textAnchor="middle" fontFamily={FONTS.body} fontSize={17} fill={COLORS.textSecondary}>
                        {src.sub}
                      </text>

                      {/* Flowing Conduit */}
                      <line
                        x1={src.x}
                        y1={224}
                        x2={src.x}
                        y2={690}
                        stroke={src.color}
                        strokeWidth={3}
                        strokeDasharray="10 10"
                        opacity={0.5}
                      />

                      {/* Animated Falling Data Packets */}
                      {[0, 1, 2, 3].map((k) => {
                        const py = 240 + ((frame * (7 + idx) + k * 115) % 445);
                        return (
                          <g key={k} transform={`translate(${src.x}, ${py})`}>
                            <rect x={-26} y={-14} width={52} height={28} rx={8} fill={`${src.color}30`} stroke={src.color} strokeWidth={2} />
                            <text x={0} y={6} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fontWeight={800} fill="#FFF">
                              {['7f', '0a', '9c', '4e'][(idx + k) % 4]}
                            </text>
                          </g>
                        );
                      })}
                    </g>
                  ))}

                  {/* Geo-Map Basin Receiving Tide */}
                  <rect x={68} y={696} width={776} height={310} rx={26} fill="rgba(2, 18, 30, 0.92)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                  {/* Stylized Lat/Lon Grid inside Basin */}
                  {[0, 1, 2, 3, 4].map((r) => (
                    <line key={`r-${r}`} x1={92} y1={744 + r * 54} x2={820} y2={744 + r * 54} stroke="rgba(0, 255, 157, 0.14)" strokeWidth={1.5} />
                  ))}
                  {[0, 1, 2, 3, 4, 5, 6].map((c) => (
                    <line key={`c-${c}`} x1={120 + c * 110} y1={724} x2={120 + c * 110} y2={984} stroke="rgba(0, 255, 157, 0.14)" strokeWidth={1.5} />
                  ))}
                  {/* Glowing Map Ripples */}
                  {[
                    { x: 210, y: 810, c: COLORS.layerMatrix },
                    { x: 430, y: 880, c: COLORS.layerPhysical },
                    { x: 640, y: 790, c: COLORS.layerCommerce },
                    { x: 720, y: 920, c: COLORS.layerBioTeal },
                  ].map((pt, i) => {
                    const r = 14 + ((frame * 2.2 + i * 28) % 68);
                    return (
                      <g key={i}>
                        <circle cx={pt.x} cy={pt.y} r={r} fill="none" stroke={pt.c} strokeWidth={2.5} opacity={1 - r / 84} />
                        <circle cx={pt.x} cy={pt.y} r={8} fill={pt.c} />
                      </g>
                    );
                  })}
                  <text x={STAGE_W / 2} y={744} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.layerMatrix}>
                    MAREA DIGITAL GEOLOCALIZADA · VENTANA MÓVIL 60 s
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 3B: Open Registration API + Verified Inter-System Webhooks & GET/POST Self-Generated Links */}
        {currentId === 's3_brands_api' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bBrands.fadeIn }}
          >
            {(() => {
              const p = bBrands.progress;
              const cx = STAGE_W / 2;
              const nodes = [
                { name: 'MARCAS', sub: 'Registro API', x: 184, y: 210, c: COLORS.layerCommerce },
                { name: 'APPS MÓVILES', sub: 'POST firmado ✓', x: 728, y: 210, c: COLORS.layerPhysical },
                { name: 'PÁGINAS WEB', sub: 'GET verificado ✓', x: 184, y: 506, c: COLORS.layerMatrix },
                { name: 'BASES DE DATOS', sub: 'Webhooks live ✓', x: 728, y: 506, c: COLORS.layerBio },
              ];
              // Self-generated verified mesh edges between nodes (each pair auto-generates its own link!)
              const meshEdges = [
                { from: 0, to: 1, lbl: 'WEBHOOK ✓', c: COLORS.layerCommerce },
                { from: 1, to: 3, lbl: 'POST ✓', c: COLORS.layerPhysical },
                { from: 3, to: 2, lbl: 'GET ✓', c: COLORS.layerMatrix },
                { from: 2, to: 0, lbl: 'AUTO-LINK ✓', c: COLORS.layerBioTeal },
                { from: 0, to: 3, lbl: 'HMAC', c: COLORS.layerCommerce },
                { from: 1, to: 2, lbl: 'Ed25519', c: COLORS.layerPhysical },
              ];
              const streamOut = easeOutCubic(clamp01((p - 0.34) / 0.28));

              return (
                <>
                  <text x={cx} y={72} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} letterSpacing={1.8} fill={COLORS.layerCommerce}>
                    MARCAS · APPS · WEBS · BASES DE DATOS
                  </text>
                  <text x={cx} y={108} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                    Webhooks y GET/POST verificados entre sí → generan sus propios enlaces
                  </text>

                  {/* Self-Generated Verified Inter-Node Mesh Links */}
                  {meshEdges.map((edge, i) => {
                    const a = nodes[edge.from];
                    const b = nodes[edge.to];
                    const t = (frame * 0.025 + i * 0.19) % 1;
                    const px = a.x + (b.x - a.x) * t;
                    const py = a.y + (b.y - a.y) * t;
                    const mx = (a.x + b.x) / 2;
                    const my = (a.y + b.y) / 2;
                    const show = easeOutCubic(clamp01((p - i * 0.07) / 0.2));
                    return (
                      <g key={edge.lbl + i} opacity={show}>
                        <line
                          x1={a.x}
                          y1={a.y}
                          x2={b.x}
                          y2={b.y}
                          stroke={edge.c}
                          strokeWidth={i < 4 ? 3 : 2}
                          strokeDasharray={i < 4 ? undefined : '7 7'}
                          opacity={0.62}
                        />
                        <circle cx={px} cy={py} r={7} fill={edge.c} />
                        {i < 4 && (
                          <g transform={`translate(${mx}, ${my})`}>
                            <rect x={-64} y={-16} width={128} height={32} rx={16} fill="rgba(2, 14, 26, 0.94)" stroke={edge.c} strokeWidth={1.6} />
                            <text x={0} y={6} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fontWeight={900} fill={edge.c}>
                              {edge.lbl}
                            </text>
                          </g>
                        )}
                      </g>
                    );
                  })}

                  {/* Central Verification Hub Badge */}
                  <g transform={`translate(${cx}, 358)`}>
                    <polygon
                      points="0,-64 56,-32 56,32 0,64 -56,32 -56,-32"
                      fill="#041828"
                      stroke={COLORS.layerMatrix}
                      strokeWidth={3}
                    />
                    <text x={0} y={-4} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fontWeight={900} fill={COLORS.layerMatrix}>
                      VERIFICADO
                    </text>
                    <text x={0} y={18} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fontWeight={800} fill={COLORS.layerCommerce}>
                      AUTO-LINKS
                    </text>
                  </g>

                  {/* 4 Connected Nodes */}
                  {nodes.map((n, i) => {
                    const enter = easeOutCubic(clamp01((p - i * 0.08) / 0.2));
                    return (
                      <g key={n.name} opacity={enter}>
                        <rect
                          x={n.x - 122}
                          y={n.y - 54}
                          width={244}
                          height={108}
                          rx={20}
                          fill="rgba(5, 22, 38, 0.96)"
                          stroke={n.c}
                          strokeWidth={3}
                        />
                        <text x={n.x} y={n.y - 8} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={n.c}>
                          {n.name}
                        </text>
                        <text x={n.x} y={n.y + 26} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fill={COLORS.textPrimary}>
                          {n.sub}
                        </text>
                      </g>
                    );
                  })}

                  {/* Output: Live Verified Digital Stream & Self-Generated Links */}
                  <g opacity={streamOut} transform={`translate(0, ${(1 - streamOut) * 28})`}>
                    <line x1={cx} y1={560} x2={cx} y2={668} stroke={COLORS.layerCommerce} strokeWidth={4} strokeDasharray="8 8" />
                    <polygon points={`${cx},684 ${cx - 14},660 ${cx + 14},660`} fill={COLORS.layerCommerce} />

                    <rect x={68} y={696} width={776} height={310} rx={26} fill="rgba(4, 20, 34, 0.95)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                    <text x={cx} y={748} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerMatrix}>
                      GRAFO AUTO-ENLAZADO + STREAM DE MARCAS EN VIVO
                    </text>

                    {[
                      { k: 'WEBHOOK / POST', v: 'Verificación mutua interna (HMAC / Ed25519)', c: COLORS.layerCommerce },
                      { k: 'GET VERIFICADO', v: 'Apps, Webs y DBs generan sus propios enlaces', c: COLORS.layerPhysical },
                      { k: 'WS /v1/stream/brands', v: 'Stream vivo 1.0 Hz · 2-char "8a"', c: COLORS.layerMatrix },
                    ].map((row, idx) => (
                      <g key={row.k}>
                        <rect x={98} y={778 + idx * 68} width={716} height={52} rx={12} fill="rgba(255,255,255,0.04)" stroke={`${row.c}44`} strokeWidth={1.6} />
                        <text x={120} y={811 + idx * 68} fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={row.c}>
                          {row.k}
                        </text>
                        <text x={792} y={811 + idx * 68} textAnchor="end" fontFamily={FONTS.body} fontSize={18} fill={COLORS.textPrimary}>
                          {row.v}
                        </text>
                      </g>
                    ))}
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 3C: COMPLEMENTARY MARINE SPECIES & SYMBIONTS (Uber + Uber Eats <-> DiDi + DiDi Food + Symbiont Remoras) */}
        {currentId === 's3_symbionts' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bSym.fadeIn }}
          >
            {(() => {
              const p = bSym.progress;
              const cx = STAGE_W / 2;
              const podBobA = Math.sin(frame * 0.09) * 10;
              const podBobB = Math.sin(frame * 0.09 + 2.2) * 10;
              const symIn = easeOutCubic(clamp01((p - 0.36) / 0.28));

              const renderSpeciesFish = (
                x: number,
                y: number,
                label: string,
                sub: string,
                color: string,
                scale: number,
                flip: boolean,
              ) => {
                const wag = Math.sin(frame * 0.24 + x * 0.01) * 8;
                return (
                  <g transform={`translate(${x}, ${y})`}>
                    <g transform={`scale(${flip ? -scale : scale}, ${scale})`}>
                      <path
                        d={`M -48 0 L -82 ${-24 + wag} L -70 0 L -82 ${24 + wag} Z`}
                        fill={color}
                        opacity={0.8}
                      />
                      <path
                        d="M -56 0 C -36 -36, 30 -38, 68 0 C 30 38, -36 36, -56 0 Z"
                        fill={`${color}26`}
                        stroke={color}
                        strokeWidth={3.2}
                      />
                      <circle cx={48} cy={-5} r={4.2} fill="#FFF" />
                    </g>
                    <text
                      x={0}
                      y={-4}
                      textAnchor="middle"
                      fontFamily={FONTS.mono}
                      fontSize={label.length > 5 ? 16 : 20}
                      fontWeight={900}
                      fill="#FFF"
                    >
                      {label}
                    </text>
                    <text
                      x={0}
                      y={18}
                      textAnchor="middle"
                      fontFamily={FONTS.mono}
                      fontSize={12.5}
                      fontWeight={700}
                      fill={color}
                    >
                      {sub}
                    </text>
                  </g>
                );
              };

              const symbionts = [
                { lbl: 'PAGOS', x: 168, c: COLORS.layerPhysical },
                { lbl: 'MAPAS', x: 360, c: COLORS.layerMatrix },
                { lbl: 'RESTAURANTES', x: 552, c: COLORS.layerCommerce },
                { lbl: 'REPARTIDORES', x: 744, c: COLORS.layerBio },
              ];

              return (
                <>
                  <text x={cx} y={68} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} letterSpacing={1.8} fill={COLORS.layerBioTeal}>
                    ESPECIES, SIMBIONTES Y ESTRUCTURA VITAL
                  </text>
                  <text x={cx} y={104} textAnchor="middle" fontFamily={FONTS.body} fontSize={20} fill={COLORS.textSecondary}>
                    Mismas especies en distintos arrecifes · Internet visible y autocontenido
                  </text>

                  {/* GROUP A: UBER <-> UBER EATS */}
                  <rect x={64} y={132} width={784} height={224} rx={24} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerMatrix} strokeWidth={2.8} />
                  <text x={96} y={172} fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerMatrix}>
                    ARRECIFE A · ESPECIES COMPLEMENTARIAS
                  </text>
                  <line x1={346} y1={256 + podBobA} x2={548} y2={256 - podBobA * 0.5} stroke={COLORS.layerMatrix} strokeWidth={3.5} strokeDasharray="8 6" />
                  <circle cx={346 + ((frame * 4) % 202)} cy={256 + podBobA * 0.3} r={7} fill={COLORS.layerMatrix} />
                  {renderSpeciesFish(244, 256 + podBobA, 'UBER', 'MOVILIDAD', COLORS.layerMatrix, 1.48, false)}
                  {renderSpeciesFish(652, 256 - podBobA * 0.5, 'UBER EATS', 'DELIVERY', COLORS.layerBioTeal, 1.42, false)}

                  {/* CENTRAL SYMBIONT BELT (Cleaner Fish / Remoras serving BOTH groups) */}
                  <g opacity={symIn}>
                    <rect x={64} y={380} width={784} height={186} rx={24} fill="rgba(168, 85, 247, 0.10)" stroke={COLORS.layerBio} strokeWidth={2.5} strokeDasharray="8 6" />
                    <text x={cx} y={420} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={COLORS.layerBio}>
                      ✦ SIMBIONTES DEL ARRECIFE (MUTUALISMO VIVO) ✦
                    </text>

                    {symbionts.map((s, idx) => {
                      const sx = s.x + Math.sin(frame * 0.1 + idx * 1.4) * 14;
                      const sy = 492 + Math.cos(frame * 0.12 + idx) * 10;
                      return (
                        <g key={s.lbl}>
                          <line x1={sx} y1={sy - 28} x2={idx < 2 ? 270 : 630} y2={356} stroke={s.c} strokeWidth={2} opacity={0.45} />
                          <line x1={sx} y1={sy + 28} x2={idx < 2 ? 270 : 630} y2={590} stroke={s.c} strokeWidth={2} opacity={0.45} />
                          <rect x={sx - 78} y={sy - 28} width={156} height={56} rx={28} fill="rgba(4, 18, 34, 0.96)" stroke={s.c} strokeWidth={2.4} />
                          <text x={sx} y={sy + 6} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fontWeight={900} fill={s.c}>
                            {s.lbl}
                          </text>
                        </g>
                      );
                    })}
                  </g>

                  {/* GROUP B: DiDi <-> DiDi FOOD */}
                  <g opacity={easeOutCubic(clamp01((p - 0.18) / 0.24))}>
                    <rect x={64} y={590} width={784} height={224} rx={24} fill="rgba(255, 184, 0, 0.08)" stroke={COLORS.layerCommerce} strokeWidth={2.8} />
                    <text x={96} y={630} fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerCommerce}>
                      ARRECIFE B · ESPECIES PARALELAS CONVIVIENDO
                    </text>
                    <line x1={346} y1={716 + podBobB} x2={548} y2={716 - podBobB * 0.5} stroke={COLORS.layerCommerce} strokeWidth={3.5} strokeDasharray="8 6" />
                    <circle cx={548 - ((frame * 4) % 202)} cy={716 + podBobB * 0.3} r={7} fill={COLORS.layerCommerce} />
                    {renderSpeciesFish(244, 716 + podBobB, 'DiDi', 'MOVILIDAD', COLORS.layerCommerce, 1.48, true)}
                    {renderSpeciesFish(652, 716 - podBobB * 0.5, 'DiDi FOOD', 'DELIVERY', COLORS.layerPhysical, 1.42, true)}
                  </g>

                  {/* Bottom Multi-Reef Same-Species & Self-Contained Vital Structure */}
                  <g opacity={easeOutCubic(clamp01((p - 0.48) / 0.24))}>
                    <rect x={64} y={838} width={784} height={192} rx={22} fill="rgba(45, 212, 191, 0.12)" stroke={COLORS.layerBioTeal} strokeWidth={2.5} />
                    <text x={cx} y={880} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.layerCommerce}>
                      MISMA ESPECIE EN MÚLTIPLES ARRECIFES · ORGANISMO VIVO
                    </text>

                    {/* 3 Multi-Reef Ecosystem Chips */}
                    {[
                      { r: 'ARRECIFE MOVILIDAD', s: 'DiDi · Uber', x: 196, c: COLORS.layerPhysical },
                      { r: 'ARRECIFE CONSUMO', s: 'Coca-Cola · Retail', x: 456, c: COLORS.layerAlert },
                      { r: 'ARRECIFE LOCAL', s: 'Coca-Cola · DiDi', x: 716, c: COLORS.layerMatrix },
                    ].map((reef) => (
                      <g key={reef.r}>
                        <rect x={reef.x - 116} y={898} width={232} height={68} rx={14} fill="rgba(3, 16, 30, 0.94)" stroke={reef.c} strokeWidth={2} />
                        <text x={reef.x} y={926} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fontWeight={800} fill={reef.c}>
                          {reef.r}
                        </text>
                        <text x={reef.x} y={952} textAnchor="middle" fontFamily={FONTS.body} fontSize={16} fontWeight={700} fill={COLORS.textPrimary}>
                          {reef.s}
                        </text>
                      </g>
                    ))}

                    <text x={cx} y={1006} textAnchor="middle" fontFamily={FONTS.display} fontSize={20} fontWeight={800} fill={COLORS.textPrimary}>
                      Internet se hace visible y se autocontiene en una estructura vital
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 3D: STAR DIDACTIC ANIMATION — 64-char SHA3-256 -> 2-Char Extractor (96.87% Discarded) */}
        {currentId === 's3_two_char' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bTwo.fadeIn }}
          >
            {(() => {
              const p = bTwo.progress;
              const cx = STAGE_W / 2;
              const scanP = clamp01((p - 0.08) / 0.32);
              const shatterP = easeInOutCubic(clamp01((p - 0.44) / 0.34));
              const extractedIn = easeOutBack(clamp01((p - 0.46) / 0.22));
              const rng = seededRand(3030);

              // First decimal digit is index 1 ('7'), first hex letter is index 0 ('b') — let's use exact rule!
              // SAMPLE_SHA3 = 'b7f84c...' -> index 0 = 'b' (first hex letter a-f), index 1 = '7' (first decimal digit 0-9)!
              const firstDigitIdx = 1; // '7'
              const firstAlphaIdx = 0; // 'b'
              const scanCol = scanP * 16;

              const chars = SAMPLE_SHA3.split('').map((ch, idx) => {
                const r = Math.floor(idx / 16);
                const c = idx % 16;
                const keep = idx === firstDigitIdx || idx === firstAlphaIdx;
                const vx = (rng() - 0.5) * 320;
                const vy = 40 + rng() * 260;
                const rot = (rng() - 0.5) * 140;
                const baseX = 76 + c * 48;
                const baseY = 196 + r * 74;
                const x = keep ? baseX : baseX + vx * shatterP;
                const y = keep ? baseY : baseY + vy * shatterP;
                const alpha = keep ? 1 : Math.max(0, 1 - shatterP * 1.25);
                const highlighted = keep && (r > 0 || scanCol >= c);

                return (
                  <g
                    key={idx}
                    opacity={alpha}
                    transform={`translate(${x + 20}, ${y + 26}) rotate(${keep ? 0 : rot * shatterP})`}
                  >
                    <rect
                      x={-20}
                      y={-26}
                      width={40}
                      height={52}
                      rx={8}
                      fill={
                        highlighted
                          ? idx === firstDigitIdx
                            ? 'rgba(0, 229, 255, 0.32)'
                            : 'rgba(0, 255, 157, 0.32)'
                          : 'rgba(6, 26, 44, 0.88)'
                      }
                      stroke={
                        highlighted
                          ? idx === firstDigitIdx
                            ? COLORS.layerPhysical
                            : COLORS.layerMatrix
                          : 'rgba(158, 197, 220, 0.25)'
                      }
                      strokeWidth={highlighted ? 3 : 1.2}
                    />
                    <text
                      x={0}
                      y={9}
                      textAnchor="middle"
                      fontFamily={FONTS.mono}
                      fontSize={26}
                      fontWeight={highlighted ? 900 : 600}
                      fill={
                        highlighted
                          ? '#FFFFFF'
                          : COLORS.textSecondary
                      }
                    >
                      {ch}
                    </text>
                  </g>
                );
              });

              return (
                <>
                  <text x={cx} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={800} letterSpacing={2} fill={COLORS.layerMatrix}>
                    SHA3-256 COMPLETO (64 CARACTERES HEX)
                  </text>
                  <text x={cx} y={122} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
                    Escáner extrae: 1er dígito [0–9] + 1ra letra [a–f]
                  </text>

                  {/* 4x16 SHA3-256 Grid */}
                  <rect x={54} y={152} width={804} height={352} rx={22} fill="rgba(3, 15, 28, 0.82)" stroke={`${COLORS.layerMatrix}44`} strokeWidth={2} />
                  {Array.from({ length: 64 }, (_, idx) => {
                    const r = Math.floor(idx / 16);
                    const c = idx % 16;
                    return (
                      <rect
                        key={`ghost-${idx}`}
                        x={76 + c * 48}
                        y={196 + r * 74}
                        width={40}
                        height={52}
                        rx={8}
                        fill="none"
                        stroke="rgba(158, 197, 220, 0.12)"
                        strokeWidth={1}
                        strokeDasharray="3 3"
                      />
                    );
                  })}
                  {chars}

                  {/* Vertical Scanning Green Laser */}
                  {scanP > 0 && scanP < 1 && (
                    <g>
                      <line
                        x1={76 + scanP * 768}
                        y1={164}
                        x2={76 + scanP * 768}
                        y2={492}
                        stroke={COLORS.layerMatrix}
                        strokeWidth={5}
                      />
                      <rect
                        x={76 + scanP * 768 - 28}
                        y={164}
                        width={28}
                        height={328}
                        fill="rgba(0, 255, 157, 0.22)"
                      />
                    </g>
                  )}

                  {/* Extracted Giant Two-Char Capsule ("7b") */}
                  <g
                    opacity={clamp01(extractedIn)}
                    transform={`translate(${cx}, 696) scale(${0.7 + clamp01(extractedIn) * 0.3})`}
                  >
                    <rect x={-230} y={-110} width={460} height={220} rx={34} fill="rgba(4, 24, 38, 0.96)" stroke={COLORS.layerMatrix} strokeWidth={4} />
                    <text x={0} y={-64} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.textSecondary}>
                      FRAGMENTO EXTRAÍDO (60 ESTADOS)
                    </text>

                    {/* Digit 7 */}
                    <rect x={-124} y={-40} width={104} height={116} rx={18} fill="rgba(0, 229, 255, 0.22)" stroke={COLORS.layerPhysical} strokeWidth={3.5} />
                    <text x={-72} y={40} textAnchor="middle" fontFamily={FONTS.mono} fontSize={72} fontWeight={900} fill={COLORS.layerPhysical}>
                      7
                    </text>

                    {/* Alpha b */}
                    <rect x={20} y={-40} width={104} height={116} rx={18} fill="rgba(0, 255, 157, 0.22)" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                    <text x={72} y={40} textAnchor="middle" fontFamily={FONTS.mono} fontSize={72} fontWeight={900} fill={COLORS.layerMatrix}>
                      b
                    </text>

                    <text x={-72} y={96} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={700} fill={COLORS.layerPhysical}>
                      [0–9]
                    </text>
                    <text x={72} y={96} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={700} fill={COLORS.layerMatrix}>
                      [a–f]
                    </text>
                  </g>

                  {/* Irreversibility Proof Banner */}
                  <g opacity={easeOutCubic(clamp01((p - 0.58) / 0.22))}>
                    <rect x={86} y={864} width={740} height={154} rx={22} fill="rgba(255, 59, 92, 0.12)" stroke={COLORS.layerAlert} strokeWidth={2.5} />
                    <text x={cx} y={914} textAnchor="middle" fontFamily={FONTS.mono} fontSize={28} fontWeight={900} fill={COLORS.layerAlert}>
                      96.87% DEL HASH DESCARTADO
                    </text>
                    <text x={cx} y={954} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textPrimary}>
                      Imposible reconstruir a la inversa la noticia, foto o fuente
                    </text>
                    <text x={cx} y={992} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={700} fill={COLORS.layerMatrix}>
                      EXTRACCIÓN SIN SESGO CON BLAKE3 + HKDF-SHA3
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 3D: Ping Probes -> Tide Height & Underwater Currents */}
        {currentId === 's3_ping' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bPing.fadeIn }}
          >
            {(() => {
              const p = bPing.progress;
              const cx = STAGE_W / 2;
              const rtt = Math.round(24 + easeInOutCubic(p) * 168); // 24 ms -> 192 ms
              const knots = (1.2 + easeInOutCubic(p) * 7.8).toFixed(1);
              const waveAmp = 14 + easeInOutCubic(p) * 44;
              const speedMult = 0.08 + easeInOutCubic(p) * 0.18;

              const targets = [
                { name: 'MICROSOFT', x: 168, ms: Math.round(rtt * 0.92), c: COLORS.layerPhysical },
                { name: 'DISNEY', x: 456, ms: Math.round(rtt * 1.12), c: COLORS.layerCommerce },
                { name: 'CLOUDFLARE', x: 744, ms: Math.round(rtt * 0.65), c: COLORS.layerMatrix },
              ];

              const pts: string[] = [];
              for (let x = 64; x <= STAGE_W - 64; x += 14) {
                const y = 650 - easeInOutCubic(p) * 60 + Math.sin(x * 0.015 + frame * speedMult) * waveAmp;
                pts.push(`${x},${y.toFixed(1)}`);
              }

              return (
                <>
                  <text x={cx} y={76} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={800} letterSpacing={2} fill={COLORS.layerPhysical}>
                    SONDAS PING HTTP/TCP → CORRIENTES MARINAS
                  </text>

                  {/* 3 Target Corporate Nodes */}
                  {targets.map((t, i) => {
                    const pingY = 230 + ((frame * 9 + i * 95) % 280);
                    return (
                      <g key={t.name}>
                        <rect x={t.x - 118} y={114} width={236} height={112} rx={18} fill="rgba(5, 22, 38, 0.94)" stroke={t.c} strokeWidth={2.5} />
                        <text x={t.x} y={156} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={t.c}>
                          {t.name}
                        </text>
                        <text x={t.x} y={196} textAnchor="middle" fontFamily={FONTS.mono} fontSize={25} fontWeight={900} fill={COLORS.textPrimary}>
                          {t.ms} ms
                        </text>
                        <line x1={t.x} y1={226} x2={t.x} y2={540} stroke={t.c} strokeWidth={2.5} strokeDasharray="7 8" opacity={0.55} />
                        <circle cx={t.x} cy={pingY} r={8} fill={t.c} />
                      </g>
                    );
                  })}

                  {/* Dynamic Rising Tide & Underwater Currents Tank */}
                  <rect x={64} y={480} width={784} height={410} rx={26} fill="rgba(3, 18, 34, 0.88)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                  <path
                    d={`M 64 890 L 64 650 L ${pts.join(' L ')} L ${STAGE_W - 64} 890 Z`}
                    fill="rgba(0, 229, 255, 0.22)"
                    stroke={COLORS.layerPhysical}
                    strokeWidth={4}
                  />

                  {/* Animated Current Arrows Accelerating with rtt_ms */}
                  {[0, 1, 2].map((row) =>
                    [0, 1, 2, 3].map((col) => {
                      const ax =
                        90 + ((col * 190 + frame * (3 + easeInOutCubic(p) * 9) + row * 70) % 720);
                      const ay = 710 + row * 56;
                      return (
                        <g key={`${row}-${col}`} transform={`translate(${ax}, ${ay})`} opacity={0.8}>
                          <line x1={0} y1={0} x2={46} y2={0} stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                          <polygon points="52,0 38,-8 38,8" fill={COLORS.layerMatrix} />
                        </g>
                      );
                    }),
                  )}

                  {/* Big Live Gauges */}
                  <rect x={86} y={922} width={356} height={106} rx={20} fill="rgba(5, 22, 38, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={2.5} />
                  <text x={264} y={962} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerCommerce}>
                    LATENCIA GLOBAL (rtt_ms)
                  </text>
                  <text x={264} y={1006} textAnchor="middle" fontFamily={FONTS.mono} fontSize={36} fontWeight={900} fill={COLORS.textPrimary}>
                    {rtt} ms ↑
                  </text>

                  <rect x={470} y={922} width={356} height={106} rx={20} fill="rgba(5, 22, 38, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
                  <text x={648} y={962} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerMatrix}>
                    CORRIENTE SUBMARINA
                  </text>
                  <text x={648} y={1006} textAnchor="middle" fontFamily={FONTS.mono} fontSize={36} fontWeight={900} fill={COLORS.layerMatrix}>
                    {knots} kt ↑
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 3E: Defensive Honeypots & Kraken Outage Alerts */}
        {currentId === 's3_kraken' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: bKraken.fadeIn }}
          >
            {(() => {
              const p = bKraken.progress;
              const cx = STAGE_W / 2;
              const cy = 495;
              const hit = p > 0.28;
              const pulseR = hit ? ((frame - bKraken.beat.startFrame) * 7.5) % 390 : 0;

              return (
                <>
                  {/* Stylized Kraken Tentacles Rising from Bottom-Sides */}
                  {[0, 1, 2, 3, 4, 5].map((i) => {
                    const side = i < 3 ? -1 : 1;
                    const idx = i % 3;
                    const startX = cx + side * (220 + idx * 110);
                    const sway = Math.sin(frame * 0.1 + i * 1.1) * 28;
                    const reach = easeOutCubic(clamp01(p * 1.8));
                    const tipX = startX - side * (160 * reach) + sway;
                    const tipY = 820 - (240 + idx * 55) * reach;
                    return (
                      <path
                        key={i}
                        d={`M ${startX} 860 Q ${startX - side * 40 + sway} 680 ${tipX} ${tipY}`}
                        fill="none"
                        stroke={COLORS.layerAlert}
                        strokeWidth={14 - idx * 2.5}
                        strokeLinecap="round"
                        opacity={0.72}
                      />
                    );
                  })}

                  {/* Alert Shockwaves */}
                  {hit &&
                    [0, 130, 260].map((off) => {
                      const r = (pulseR + off) % 390;
                      return (
                        <circle
                          key={off}
                          cx={cx}
                          cy={cy}
                          r={r}
                          fill="none"
                          stroke={COLORS.layerAlert}
                          strokeWidth={4}
                          opacity={Math.max(0, 1 - r / 390)}
                        />
                      );
                    })}

                  {/* Central Honeypot Decoy Sensor */}
                  <g transform={`translate(${cx}, ${cy})`}>
                    <polygon
                      points="0,-108 94,-54 94,54 0,108 -94,54 -94,-54"
                      fill="#0A1220"
                      stroke={hit ? COLORS.layerAlert : COLORS.layerPhysical}
                      strokeWidth={4}
                    />
                    <polygon
                      points="0,-102 88,-51 88,51 0,102 -88,51 -88,-51"
                      fill={hit ? 'rgba(255, 59, 92, 0.22)' : 'rgba(6, 26, 44, 0.94)'}
                    />
                    <text x={0} y={-14} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.textPrimary}>
                      HONEYPOT
                    </text>
                    <text x={0} y={20} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={700} fill={hit ? COLORS.layerAlert : COLORS.layerMatrix}>
                      {hit ? '⚠ KRAKEN_ALERT' : 'SENSOR SEÑUELO'}
                    </text>
                    <text x={0} y={50} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fill={COLORS.layerMatrix}>
                      2-CHAR: "9c"
                    </text>
                  </g>

                  {/* Explicit Simulation vs Real Transparency Badge */}
                  <rect x={116} y={108} width={680} height={116} rx={22} fill="rgba(5, 18, 34, 0.94)" stroke={COLORS.layerAlert} strokeWidth={2.5} />
                  <text x={cx} y={154} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={800} fill={COLORS.layerAlert}>
                    ALERTAS DIGITALES EN VIVO · WS /v1/stream
                  </text>
                  <text x={cx} y={194} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fill={COLORS.layerCommerce}>
                    SIMULACROS SIEMPRE ETIQUETADOS: is_simulation: true
                  </text>

                  {/* Bottom Outcome */}
                  <rect x={76} y={886} width={760} height={122} rx={22} fill="rgba(5, 22, 38, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
                  <text x={cx} y={934} textAnchor="middle" fontFamily={FONTS.display} fontSize={23} fontWeight={800} fill={COLORS.textPrimary}>
                    Cada ataque o caída fortalece el pool de entropía
                  </text>
                  <text x={cx} y={976} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.layerMatrix}>
                    0 PII DE VÍCTIMAS · ENTROPÍA DEFENSIVA EN TIEMPO REAL
                  </text>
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
