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
import { P4EspejoSvgGroup } from '../components/P4EspejoMark';
import { SafeFooterCard } from '../components/SafeFooterCard';
import { TIMELINE } from '../timeline.generated';
import { COLORS, FONTS, SAFE_ZONE } from '../tokens';

const STAGE_W = SAFE_ZONE.contentWidth; // 912
const STAGE_H = SAFE_ZONE.stageHeight; // 1136

const beatOpacity = (active: boolean, localFrame: number): number => {
  if (!active) return 0;
  return easeOutCubic(clamp01(localFrame / 14));
};

export const Scene01Context: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[0];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
  );
  const hb = pulse1Hz(frame);

  const bHook = getBeatState(frame, 's1_hook');
  const bEarth = getBeatState(frame, 's1_earth_heart');
  const bAgenda = getBeatState(frame, 's1_agenda');
  const bImp = getBeatState(frame, 's1_importance');

  // Show whichever beat is currently active (hold last beat cleanly during outro pad)
  const currentId = activeBeat.id;

  return (
    <AbsoluteFill>
      <AbyssBackground depth={scene.depth} accent={scene.accent} />

      <LayerChrome
        sceneIndex={scene.index}
        layerTag={scene.layerTag}
        title={scene.title}
        accent={scene.accent}
        sceneStartFrame={scene.startFrame}
        sceneDurationFrames={scene.durationFrames}
      />

      {/* Main Stage */}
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
        {/* 1A: Isolated PRNG Freezing into Predictable Pattern */}
        {currentId === 's1_hook' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: beatOpacity(true, bHook.localFrame) }}
          >
            {(() => {
              const p = bHook.progress;
              const scanP = clamp01((p - 0.36) / 0.36);
              const scanY = 175 + scanP * 670;
              const isLocked = p > 0.36;
              const rng = seededRand(101);
              const cells = [];
              const cols = 10;
              const rows = 10;
              const cellW = 68;
              const cellH = 62;
              const ox = (STAGE_W - cols * cellW) / 2;
              const oy = 185;

              for (let r = 0; r < rows; r++) {
                for (let c = 0; c < cols; c++) {
                  const cx = ox + c * cellW + cellW / 2;
                  const cy = oy + r * cellH + cellH / 2;
                  const frozen = isLocked && cy <= scanY;
                  const patternBit = (r + c) % 3 === 0 ? '1' : '0';
                  const chaoticVal = Math.floor(
                    (rng() * 100 + Math.floor(frame / 3) * (r * 7 + c * 13)) % 16,
                  )
                    .toString(16)
                    .toUpperCase();
                  const isStripe = (r + c) % 3 === 0;
                  cells.push(
                    <g key={`${r}-${c}`}>
                      <rect
                        x={ox + c * cellW + 4}
                        y={oy + r * cellH + 4}
                        width={cellW - 8}
                        height={cellH - 8}
                        rx={8}
                        fill={
                          frozen
                            ? isStripe
                              ? 'rgba(255, 59, 92, 0.28)'
                              : 'rgba(255, 59, 92, 0.06)'
                            : 'rgba(0, 255, 157, 0.08)'
                        }
                        stroke={
                          frozen
                            ? isStripe
                              ? COLORS.layerAlert
                              : 'rgba(255, 59, 92, 0.25)'
                            : 'rgba(0, 255, 157, 0.28)'
                        }
                        strokeWidth={frozen && isStripe ? 2 : 1}
                      />
                      <text
                        x={cx}
                        y={cy + 9}
                        textAnchor="middle"
                        fontFamily={FONTS.mono}
                        fontSize={24}
                        fontWeight={700}
                        fill={
                          frozen
                            ? isStripe
                              ? COLORS.layerAlert
                              : COLORS.textMuted
                            : COLORS.layerMatrix
                        }
                      >
                        {frozen ? patternBit : chaoticVal}
                      </text>
                    </g>,
                  );
                }
              }

              return (
                <>
                  {/* Silicon chip enclosure */}
                  <rect
                    x={76}
                    y={110}
                    width={760}
                    height={780}
                    rx={28}
                    fill="rgba(5, 18, 34, 0.85)"
                    stroke={isLocked ? COLORS.layerAlert : COLORS.layerMatrix}
                    strokeWidth={2.5}
                    opacity={0.95}
                  />
                  {/* Chip pins left/right */}
                  {Array.from({ length: 8 }, (_, k) => {
                    const py = 195 + k * 84;
                    return (
                      <g key={k}>
                        <rect x={44} y={py} width={32} height={14} rx={4} fill={isLocked ? COLORS.layerAlert : COLORS.layerPhysical} opacity={0.55} />
                        <rect x={836} y={py} width={32} height={14} rx={4} fill={isLocked ? COLORS.layerAlert : COLORS.layerPhysical} opacity={0.55} />
                      </g>
                    );
                  })}

                  <text
                    x={STAGE_W / 2}
                    y={158}
                    textAnchor="middle"
                    fontFamily={FONTS.mono}
                    fontSize={22}
                    fontWeight={700}
                    letterSpacing={2.5}
                    fill={isLocked ? COLORS.layerAlert : COLORS.layerMatrix}
                  >
                    {isLocked
                      ? '⚠ PATRÓN DETERMINISTA DETECTADO'
                      : 'SILICON PRNG // SIMULANDO AZAR...'}
                  </text>

                  {cells}

                  {/* Sweeping red analyzer bar */}
                  {isLocked && scanP < 1 && (
                    <g>
                      <rect
                        x={84}
                        y={scanY - 40}
                        width={744}
                        height={40}
                        fill="url(#redScanGrad)"
                      />
                      <line
                        x1={84}
                        y1={scanY}
                        x2={828}
                        y2={scanY}
                        stroke={COLORS.layerAlert}
                        strokeWidth={4}
                      />
                    </g>
                  )}

                  {/* Warning callout badge at bottom */}
                  <g
                    opacity={easeOutCubic(clamp01((p - 0.62) / 0.18))}
                    transform={`translate(0, ${(1 - easeOutCubic(clamp01((p - 0.62) / 0.18))) * 24})`}
                  >
                    <rect
                      x={136}
                      y={935}
                      width={640}
                      height={102}
                      rx={18}
                      fill="rgba(255, 59, 92, 0.16)"
                      stroke={COLORS.layerAlert}
                      strokeWidth={2}
                    />
                    <text
                      x={STAGE_W / 2}
                      y={978}
                      textAnchor="middle"
                      fontFamily={FONTS.mono}
                      fontSize={22}
                      fontWeight={800}
                      fill={COLORS.layerAlert}
                    >
                      ALGORITMO AISLADO = ENTROPÍA PREDECIBLE
                    </text>
                    <text
                      x={STAGE_W / 2}
                      y={1014}
                      textAnchor="middle"
                      fontFamily={FONTS.body}
                      fontSize={22}
                      fill={COLORS.textPrimary}
                    >
                      El azar real necesita anclarse al mundo físico vivo
                    </text>
                  </g>

                  <defs>
                    <linearGradient id="redScanGrad" x1="0" y1="0" x2="0" y2="1">
                      <stop offset="0%" stopColor={COLORS.layerAlert} stopOpacity="0" />
                      <stop offset="100%" stopColor={COLORS.layerAlert} stopOpacity="0.45" />
                    </linearGradient>
                  </defs>
                </>
              );
            })()}
          </svg>
        )}

        {/* 1B: EARTH <-> HEART Anagram + 1.0 Hz Heartbeat -> DigitalTerraKey */}
        {currentId === 's1_earth_heart' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: beatOpacity(true, bEarth.localFrame) }}
          >
            {(() => {
              const p = bEarth.progress;
              const morph = easeInOutCubic(clamp01((p - 0.18) / 0.34));
              const brandIn = easeOutCubic(clamp01((p - 0.54) / 0.22));
              const cx = STAGE_W / 2;
              const cy = 430;

              // EARTH (0:E, 1:A, 2:R, 3:T, 4:H) -> HEART (0:H, 1:E, 2:A, 3:R, 4:T)
              const slots = [196, 326, 456, 586, 716];
              const letters = [
                { ch: 'E', from: 0, to: 1, arcY: -90 },
                { ch: 'A', from: 1, to: 2, arcY: -70 },
                { ch: 'R', from: 2, to: 3, arcY: -70 },
                { ch: 'T', from: 3, to: 4, arcY: -90 },
                { ch: 'H', from: 4, to: 0, arcY: 130 },
              ];

              // Live 1 Hz ECG heartbeat polyline across the center
              const ecgPoints: string[] = [];
              for (let x = 60; x <= STAGE_W - 60; x += 6) {
                const normX = (x - 60) / (STAGE_W - 120);
                const phase = ((normX * 2.2 - (frame / 30) * 0.85) % 1 + 1) % 1;
                let dy = 0;
                if (phase > 0.44 && phase < 0.48) dy = -22;
                else if (phase >= 0.48 && phase < 0.51) dy = 34;
                else if (phase >= 0.51 && phase < 0.55) dy = -115 * (0.75 + 0.25 * hb);
                else if (phase >= 0.55 && phase < 0.59) dy = 48;
                else if (phase >= 0.62 && phase < 0.70) dy = -26 * Math.sin(((phase - 0.62) / 0.08) * Math.PI);
                ecgPoints.push(`${x},${cy + dy}`);
              }

              return (
                <>
                  {/* Wireframe planetary globe glowing in backdrop */}
                  <g opacity={0.45 + hb * 0.25}>
                    <circle
                      cx={cx}
                      cy={cy}
                      r={270 + hb * 12}
                      fill="rgba(0, 229, 255, 0.05)"
                      stroke={morph > 0.5 ? COLORS.layerMatrix : COLORS.layerPhysical}
                      strokeWidth={2.5}
                    />
                    {[100, 190].map((rx, idx) => (
                      <ellipse
                        key={idx}
                        cx={cx}
                        cy={cy}
                        rx={rx}
                        ry={270}
                        fill="none"
                        stroke={`${COLORS.layerPhysical}44`}
                        strokeWidth={1.5}
                      />
                    ))}
                    {[-140, -50, 50, 140].map((dy, idx) => (
                      <ellipse
                        key={`lat-${idx}`}
                        cx={cx}
                        cy={cy + dy}
                        rx={Math.sqrt(Math.max(100, 270 * 270 - dy * dy))}
                        ry={26}
                        fill="none"
                        stroke={`${COLORS.layerPhysical}33`}
                        strokeWidth={1.5}
                      />
                    ))}
                  </g>

                  {/* 1.0 Hz ECG Heartbeat wave */}
                  <polyline
                    points={ecgPoints.join(' ')}
                    fill="none"
                    stroke={morph > 0.5 ? COLORS.layerMatrix : COLORS.layerPhysical}
                    strokeWidth={3.5}
                    opacity={0.78}
                  />

                  {/* Anagram Letters E-A-R-T-H -> H-E-A-R-T */}
                  {letters.map((l) => {
                    const x = slots[l.from] + (slots[l.to] - slots[l.from]) * morph;
                    const y = cy + 28 + Math.sin(Math.PI * morph) * l.arcY;
                    const isH = l.ch === 'H';
                    return (
                      <g key={l.ch}>
                        <rect
                          x={x - 52}
                          y={y - 76}
                          width={104}
                          height={108}
                          rx={20}
                          fill="rgba(2, 14, 28, 0.9)"
                          stroke={isH && morph > 0.2 ? COLORS.layerMatrix : COLORS.layerPhysical}
                          strokeWidth={isH ? 3.5 : 2.5}
                        />
                        <text
                          x={x}
                          y={y}
                          textAnchor="middle"
                          fontFamily={FONTS.display}
                          fontSize={72}
                          fontWeight={900}
                          fill={isH && morph > 0.4 ? COLORS.layerMatrix : COLORS.textPrimary}
                        >
                          {l.ch}
                        </text>
                      </g>
                    );
                  })}

                  <text
                    x={cx}
                    y={128}
                    textAnchor="middle"
                    fontFamily={FONTS.mono}
                    fontSize={22}
                    fontWeight={700}
                    letterSpacing={3}
                    fill={morph > 0.5 ? COLORS.layerMatrix : COLORS.layerPhysical}
                  >
                    {morph < 0.5
                      ? 'EARTH · NUESTRO PLANETA FÍSICO'
                      : 'HEART · EL LATIDO VIVO DE LA TIERRA A 1.0 Hz'}
                  </text>

                  {/* Brand Reveal: DigitalTerraKey */}
                  <g
                    opacity={brandIn}
                    transform={`translate(0, ${(1 - brandIn) * 32})`}
                  >
                    <P4EspejoSvgGroup x={cx} y={718} size={94} eyeColor={COLORS.layerMatrix} />
                    <text
                      x={cx}
                      y={820}
                      textAnchor="middle"
                      fontFamily={FONTS.display}
                      fontSize={74}
                      fontWeight={900}
                      letterSpacing={-1.5}
                      fill={COLORS.textPrimary}
                    >
                      Digital
                      <tspan fill={COLORS.layerPhysical}>Terra</tspan>
                      <tspan fill={COLORS.layerMatrix}>Key</tspan>
                    </text>

                    <text
                      x={cx}
                      y={860}
                      textAnchor="middle"
                      fontFamily={FONTS.mono}
                      fontSize={23}
                      fontWeight={700}
                      letterSpacing={2.5}
                      fill={COLORS.layerCommerce}
                    >
                      DIGITALTERRAKEY.COM · $DTK
                    </text>

                    {/* 3 Core Roots */}
                    {[
                      { label: 'OCÉANO DESCONOCIDO', color: COLORS.layerPhysical, x: 162 },
                      { label: 'CRIPTOGRAFÍA', color: COLORS.layerMatrix, x: 456 },
                      { label: 'FÍSICO ↔ DIGITAL', color: COLORS.layerCommerce, x: 750 },
                    ].map((pill) => (
                      <g key={pill.label}>
                        <rect
                          x={pill.x - 134}
                          y={916}
                          width={268}
                          height={64}
                          rx={32}
                          fill={`${pill.color}18`}
                          stroke={pill.color}
                          strokeWidth={2}
                        />
                        <text
                          x={pill.x}
                          y={956}
                          textAnchor="middle"
                          fontFamily={FONTS.mono}
                          fontSize={17}
                          fontWeight={800}
                          fill={pill.color}
                        >
                          {pill.label}
                        </text>
                      </g>
                    ))}
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 1C: 4-Layer Linear Vertical Architecture Stack */}
        {currentId === 's1_agenda' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: beatOpacity(true, bAgenda.localFrame) }}
          >
            {(() => {
              const p = bAgenda.progress;
              const layers = [
                {
                  num: '01',
                  name: 'CAPA FÍSICA Y BIOLÓGICA',
                  desc: 'Boyas NOAA · Faros AIS · Peces & DigitalPulseStream',
                  color: COLORS.layerPhysical,
                  threshold: 0.05,
                },
                {
                  num: '02',
                  name: 'MAREA DIGITAL Y MARCAS',
                  desc: 'GDELT · API de Marcas · Regla 2-Char · Ping & Krakens',
                  color: COLORS.layerMatrix,
                  threshold: 0.28,
                },
                {
                  num: '03',
                  name: 'NÚCLEO RUST + WASM',
                  desc: 'Onda 1 Hz · Zoom Quadkey T1–T4 · Sigilo Local · Merkle',
                  color: COLORS.layerBioTeal,
                  threshold: 0.52,
                },
                {
                  num: '04',
                  name: 'MUNDOS, MERCADITOS Y $DTK',
                  desc: 'Profundidades Matrix · Pez · Lat/Lon · DaaS · Moneda',
                  color: COLORS.layerCommerce,
                  threshold: 0.74,
                },
              ];

              return (
                <>
                  <text
                    x={STAGE_W / 2}
                    y={76}
                    textAnchor="middle"
                    fontFamily={FONTS.mono}
                    fontSize={22}
                    fontWeight={700}
                    letterSpacing={2.5}
                    fill={COLORS.textSecondary}
                  >
                    HOJA DE RUTA LINEAL · 6 MINUTOS
                  </text>

                  {/* Vertical Spine Conduit */}
                  <line
                    x1={116}
                    y1={170}
                    x2={116}
                    y2={980}
                    stroke="rgba(0, 229, 255, 0.22)"
                    strokeWidth={6}
                  />
                  <line
                    x1={116}
                    y1={170}
                    x2={116}
                    y2={170 + easeOutCubic(p) * 810}
                    stroke={COLORS.layerMatrix}
                    strokeWidth={6}
                  />

                  {layers.map((layer, idx) => {
                    const localIn = easeOutBack(clamp01((p - layer.threshold) / 0.16));
                    const isLit = p >= layer.threshold;
                    const y = 136 + idx * 230;
                    return (
                      <g
                        key={layer.num}
                        opacity={0.22 + (isLit ? 0.78 * clamp01(localIn) : 0)}
                        transform={`translate(${(1 - clamp01(localIn)) * 45}, 0)`}
                      >
                        {/* Spine Node */}
                        <circle
                          cx={116}
                          cy={y + 84}
                          r={isLit ? 26 : 18}
                          fill={COLORS.bgAbyss}
                          stroke={layer.color}
                          strokeWidth={4}
                        />
                        <text
                          x={116}
                          y={y + 92}
                          textAnchor="middle"
                          fontFamily={FONTS.mono}
                          fontSize={20}
                          fontWeight={800}
                          fill={layer.color}
                        >
                          {layer.num}
                        </text>

                        {/* Layer Glass Card */}
                        <rect
                          x={168}
                          y={y}
                          width={700}
                          height={172}
                          rx={24}
                          fill="rgba(5, 22, 40, 0.9)"
                          stroke={isLit ? layer.color : 'rgba(158,197,220,0.2)'}
                          strokeWidth={isLit ? 3 : 1.5}
                        />
                        <rect
                          x={168}
                          y={y}
                          width={12}
                          height={172}
                          rx={6}
                          fill={layer.color}
                        />
                        <text
                          x={208}
                          y={y + 66}
                          fontFamily={FONTS.display}
                          fontSize={31}
                          fontWeight={800}
                          fill={COLORS.textPrimary}
                        >
                          {layer.name}
                        </text>
                        <text
                          x={208}
                          y={y + 114}
                          fontFamily={FONTS.body}
                          fontSize={23}
                          fill={COLORS.textSecondary}
                        >
                          {layer.desc}
                        </text>
                        <text
                          x={836}
                          y={y + 52}
                          textAnchor="end"
                          fontFamily={FONTS.mono}
                          fontSize={18}
                          fontWeight={700}
                          fill={layer.color}
                        >
                          {`CAPA ${idx + 1}/4`}
                        </text>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 1D: Convergence of 4 Disciplines */}
        {currentId === 's1_importance' && (
          <svg
            width={STAGE_W}
            height={STAGE_H}
            viewBox={`0 0 ${STAGE_W} ${STAGE_H}`}
            style={{ opacity: beatOpacity(true, bImp.localFrame) }}
          >
            {(() => {
              const p = bImp.progress;
              const cx = STAGE_W / 2;
              const cy = 530;
              const nodes = [
                {
                  label: 'OCEANOGRAFÍA',
                  sub: 'Física Planetaria',
                  color: COLORS.layerPhysical,
                  angle: -Math.PI * 0.75 + p * 0.5,
                },
                {
                  label: 'BIOLOGÍA · 0 PII',
                  sub: 'DigitalPulseStream',
                  color: COLORS.layerBio,
                  angle: -Math.PI * 0.25 + p * 0.5,
                },
                {
                  label: 'CRIPTOGRAFÍA',
                  sub: 'Rust · WASM · Merkle',
                  color: COLORS.layerMatrix,
                  angle: Math.PI * 0.25 + p * 0.5,
                },
                {
                  label: 'NEGOCIOS · DaaS',
                  sub: 'Marcas · Mercaditos',
                  color: COLORS.layerCommerce,
                  angle: Math.PI * 0.75 + p * 0.5,
                },
              ];
              const radius = 335 - easeInOutCubic(p) * 65;

              return (
                <>
                  <text
                    x={cx}
                    y={84}
                    textAnchor="middle"
                    fontFamily={FONTS.mono}
                    fontSize={23}
                    fontWeight={700}
                    letterSpacing={2.5}
                    fill={COLORS.layerCommerce}
                  >
                    ¿POR QUÉ IMPORTA DIGITALTERRAKEY?
                  </text>

                  {/* Concentric convergence rings */}
                  {[160, 260, 360].map((r, i) => (
                    <circle
                      key={i}
                      cx={cx}
                      cy={cy}
                      r={r}
                      fill="none"
                      stroke={`${COLORS.layerPhysical}28`}
                      strokeWidth={2}
                      strokeDasharray={i === 1 ? '8 10' : undefined}
                    />
                  ))}

                  {/* Energy beams & 4 Discipline Nodes */}
                  {nodes.map((n, idx) => {
                    const nx = cx + Math.cos(n.angle) * radius;
                    const ny = cy + Math.sin(n.angle) * radius;
                    const beamProgress = clamp01((p * 1.4) - idx * 0.12);
                    const bx = nx + (cx - nx) * beamProgress;
                    const by = ny + (cy - ny) * beamProgress;
                    return (
                      <g key={n.label}>
                        <line
                          x1={nx}
                          y1={ny}
                          x2={cx}
                          y2={cy}
                          stroke={n.color}
                          strokeWidth={3}
                          opacity={0.35}
                        />
                        <circle cx={bx} cy={by} r={8} fill={n.color} />
                        <rect
                          x={nx - 132}
                          y={ny - 52}
                          width={264}
                          height={104}
                          rx={20}
                          fill="rgba(4, 18, 34, 0.92)"
                          stroke={n.color}
                          strokeWidth={3}
                        />
                        <text
                          x={nx}
                          y={ny - 6}
                          textAnchor="middle"
                          fontFamily={FONTS.mono}
                          fontSize={20}
                          fontWeight={800}
                          fill={n.color}
                        >
                          {n.label}
                        </text>
                        <text
                          x={nx}
                          y={ny + 28}
                          textAnchor="middle"
                          fontFamily={FONTS.body}
                          fontSize={19}
                          fill={COLORS.textPrimary}
                        >
                          {n.sub}
                        </text>
                      </g>
                    );
                  })}

                  {/* Central Hex Core */}
                  <g transform={`translate(${cx}, ${cy}) scale(${0.92 + hb * 0.1})`}>
                    <polygon
                      points="0,-105 91,-52 91,52 0,105 -91,52 -91,-52"
                      fill="rgba(2, 16, 28, 0.95)"
                      stroke={COLORS.layerMatrix}
                      strokeWidth={4}
                    />
                    <text
                      x={0}
                      y={-8}
                      textAnchor="middle"
                      fontFamily={FONTS.display}
                      fontSize={34}
                      fontWeight={900}
                      fill={COLORS.textPrimary}
                    >
                      DTK
                    </text>
                    <text
                      x={0}
                      y={28}
                      textAnchor="middle"
                      fontFamily={FONTS.mono}
                      fontSize={17}
                      fontWeight={700}
                      fill={COLORS.layerMatrix}
                    >
                      v1.0.0
                    </text>
                  </g>

                  <text
                    x={cx}
                    y={1010}
                    textAnchor="middle"
                    fontFamily={FONTS.body}
                    fontSize={27}
                    fontWeight={600}
                    fill={COLORS.textSecondary}
                  >
                    Una sola infraestructura abierta para ciencia, seguridad y comercio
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
        accent={scene.accent}
        beatProgress={activeProgress}
        beatLocalFrame={frame - activeBeat.startFrame}
      />
    </AbsoluteFill>
  );
};
