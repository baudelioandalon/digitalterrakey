import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  clamp01,
  easeInOutCubic,
  easeOutBack,
  easeOutCubic,
  getActiveBeatForScene,
  getBeatState,
  pulse1Hz,
  seededRand,
} from '../../../components/BeatHelpers';
import { COLORS, FONTS, WIDE_ZONE } from '../../shared/Tokens16x9';
import { P4EspejoSvgGroup } from '../../../components/P4EspejoMark';
import { WidescreenAbyssBackground } from '../../shared/WidescreenAbyssBackground';
import { WidescreenChrome } from '../../shared/WidescreenChrome';
import { WidescreenFooterCard } from '../../shared/WidescreenFooterCard';
import { TIMELINE } from '../timeline.generated';

const W = WIDE_ZONE.contentWidth; // 1792
const H = WIDE_ZONE.stageHeight; // 784
const ACT_LABELS = ['ACTO 1 · PRÓLOGO', 'ACTO 2 · BOYAS', 'ACTO 3 · FAROS', 'ACTO 4 · PECES & PULSO', 'ACTO 5 · ECONOMÍA $DTK'];

export const Ep1Act1Prologue: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[0];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bParadox = getBeatState(frame, 'ep1_s1_paradox', TIMELINE.beats);
  const bThermo = getBeatState(frame, 'ep1_s1_thermodynamics', TIMELINE.beats);
  const bHeart = getBeatState(frame, 'ep1_s1_earth_heart', TIMELINE.beats);
  const bMini = getBeatState(frame, 'ep1_s1_miniseries', TIMELINE.beats);
  const bAud = getBeatState(frame, 'ep1_s1_audiences', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 01/04"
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
        {/* 1.1: The Deterministic Silicon PRNG Paradox */}
        {id === 'ep1_s1_paradox' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bParadox.fadeIn }}>
            {(() => {
              const p = bParadox.progress;
              const scanP = clamp01((p - 0.34) / 0.36);
              const scanX = 110 + scanP * 820;
              const locked = p > 0.34;
              const rng = seededRand(1001);

              const cols = 14;
              const rows = 8;
              const cw = 54;
              const ch = 56;
              const ox = 114;
              const oy = 136;

              const cells = [];
              for (let r = 0; r < rows; r++) {
                for (let c = 0; c < cols; c++) {
                  const x = ox + c * cw;
                  const y = oy + r * ch;
                  const frozen = locked && x <= scanX;
                  const isDiag = (r + c) % 4 === 0;
                  const randHex = Math.floor((rng() * 100 + Math.floor(frame / 4) * (r * 5 + c * 9)) % 16)
                    .toString(16)
                    .toUpperCase();
                  cells.push(
                    <g key={`${r}-${c}`}>
                      <rect
                        x={x + 4}
                        y={y + 4}
                        width={cw - 8}
                        height={ch - 8}
                        rx={8}
                        fill={
                          frozen
                            ? isDiag
                              ? 'rgba(255, 59, 92, 0.30)'
                              : 'rgba(255, 59, 92, 0.06)'
                            : 'rgba(0, 255, 157, 0.08)'
                        }
                        stroke={
                          frozen
                            ? isDiag
                              ? COLORS.layerAlert
                              : 'rgba(255, 59, 92, 0.25)'
                            : 'rgba(0, 255, 157, 0.28)'
                        }
                        strokeWidth={frozen && isDiag ? 2.2 : 1}
                      />
                      <text
                        x={x + cw / 2}
                        y={y + ch / 2 + 7}
                        textAnchor="middle"
                        fontFamily={FONTS.mono}
                        fontSize={22}
                        fontWeight={800}
                        fill={frozen ? (isDiag ? COLORS.layerAlert : COLORS.textMuted) : COLORS.layerMatrix}
                      >
                        {frozen ? (isDiag ? '1' : '0') : randHex}
                      </text>
                    </g>,
                  );
                }
              }

              return (
                <>
                  {/* Left Panel: Silicon Chip Matrix */}
                  <rect x={60} y={44} width={880} height={676} rx={28} fill="rgba(4, 18, 34, 0.90)" stroke={locked ? COLORS.layerAlert : COLORS.layerMatrix} strokeWidth={3} />
                  <text x={500} y={96} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={locked ? COLORS.layerAlert : COLORS.layerMatrix}>
                    {locked ? '⚠ PATRÓN DETERMINISTA EXPUESTO' : 'GENERADOR PRNG AISLADO EN SILICIO'}
                  </text>
                  {cells}
                  {locked && scanP < 1 && (
                    <line x1={scanX} y1={124} x2={scanX} y2={608} stroke={COLORS.layerAlert} strokeWidth={5} />
                  )}
                  <text x={500} y={672} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fill={COLORS.textSecondary}>
                    Misma semilla S₀ → Mismo estado interno → Secuencia repetible
                  </text>

                  {/* Right Panel: Mathematical Proof & Explanation */}
                  <rect x={980} y={44} width={752} height={676} rx={28} fill="rgba(4, 18, 34, 0.92)" stroke="rgba(158,197,220,0.28)" strokeWidth={2.5} />
                  <text x={1028} y={114} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerAlert}>
                    LA PARADOJA DE LA SEGURIDAD ACTUAL
                  </text>
                  <text x={1028} y={178} fontFamily={FONTS.display} fontSize={40} fontWeight={900} fill={COLORS.textPrimary}>
                    Ninguna fórmula cerrada
                  </text>
                  <text x={1028} y={228} fontFamily={FONTS.display} fontSize={40} fontWeight={900} fill={COLORS.layerAlert}>
                    crea entropía verdadera
                  </text>

                  {[
                    {
                      t: '1. Criptografía y Blockchains',
                      d: 'Llaves privadas, nonces y sorteos nacen de cajas cerradas.',
                      c: COLORS.layerPhysical,
                    },
                    {
                      t: '2. Determinismo de Silicio',
                      d: 'Todo estado futuro queda fijado por una ecuación Xₙ₊₁ = f(Xₙ).',
                      c: COLORS.layerCommerce,
                    },
                    {
                      t: '3. Vulnerabilidad Estructural',
                      d: 'Con tiempo y cómputo suficiente, todo patrón oculto emerge.',
                      c: COLORS.layerAlert,
                    },
                  ].map((pt, i) => (
                    <g key={pt.t} opacity={easeOutCubic(clamp01((p - i * 0.16) / 0.24))}>
                      <rect x={1024} y={280 + i * 134} width={664} height={112} rx={18} fill="rgba(255,255,255,0.03)" stroke={`${pt.c}66`} strokeWidth={2} />
                      <text x={1052} y={322 + i * 134} fontFamily={FONTS.mono} fontSize={21} fontWeight={800} fill={pt.c}>
                        {pt.t}
                      </text>
                      <text x={1052} y={362 + i * 134} fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
                        {pt.d}
                      </text>
                    </g>
                  ))}
                </>
              );
            })()}
          </svg>
        )}

        {/* 1.2: Split Screen — Predictable Silicon vs Planetary Thermodynamics */}
        {id === 'ep1_s1_thermodynamics' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bThermo.fadeIn }}>
            {(() => {
              const p = bThermo.progress;
              const wavePts: string[] = [];
              for (let x = 972; x <= 1692; x += 14) {
                const y =
                  340 +
                  Math.sin(x * 0.015 + frame * 0.1) * 38 +
                  Math.cos(x * 0.032 - frame * 0.07) * 18;
                wavePts.push(`${x},${y.toFixed(1)}`);
              }
              return (
                <>
                  {/* Left: Closed Rigid Box */}
                  <rect x={60} y={48} width={780} height={684} rx={28} fill="rgba(255, 59, 92, 0.06)" stroke={COLORS.layerAlert} strokeWidth={2.5} />
                  <text x={450} y={108} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerAlert}>
                    SISTEMA CERRADO (SILICIO)
                  </text>
                  <rect x={250} y={210} width={400} height={270} rx={20} fill="rgba(8, 20, 34, 0.9)" stroke={COLORS.layerAlert} strokeWidth={3} />
                  {[0, 1, 2, 3].map((k) => (
                    <line
                      key={k}
                      x1={285}
                      y1={270 + k * 52}
                      x2={615}
                      y2={270 + k * 52}
                      stroke="rgba(255, 59, 92, 0.45)"
                      strokeWidth={4}
                      strokeDasharray="16 12"
                    />
                  ))}
                  <text x={450} y={554} textAnchor="middle" fontFamily={FONTS.display} fontSize={30} fontWeight={800} fill={COLORS.textPrimary}>
                    Predecible · Reproducible · Aislado
                  </text>
                  <text x={450} y={604} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textSecondary}>
                    Desconectado de la realidad física del mundo
                  </text>

                  {/* Center VS */}
                  <circle cx={896} cy={390} r={44} fill="#041828" stroke={COLORS.layerPhysical} strokeWidth={3} />
                  <text x={896} y={400} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerPhysical}>
                    VS
                  </text>

                  {/* Right: Living Planetary Thermodynamics */}
                  <rect x={952} y={48} width={780} height={684} rx={28} fill="rgba(0, 229, 255, 0.08)" stroke={COLORS.layerPhysical} strokeWidth={3} />
                  <text x={1342} y={108} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
                    FÍSICA VIVA DEL PLANETA TIERRA
                  </text>

                  <path
                    d={`M 972 480 L 972 340 L ${wavePts.join(' L ')} L 1692 480 Z`}
                    fill="rgba(0, 229, 255, 0.22)"
                    stroke={COLORS.layerPhysical}
                    strokeWidth={4}
                  />

                  {[
                    { l: 'OLAS DEL PACÍFICO', x: 1085, y: 190, c: COLORS.layerPhysical },
                    { l: 'PRESIÓN DE CICLONES', x: 1342, y: 190, c: COLORS.layerBioTeal },
                    { l: 'MICROSISMOS · AIS', x: 1598, y: 190, c: COLORS.layerCommerce },
                  ].map((tag, idx) => (
                    <g key={tag.l} opacity={easeOutCubic(clamp01((p - idx * 0.18) / 0.25))}>
                      <rect x={tag.x - 115} y={tag.y - 34} width={230} height={64} rx={16} fill="rgba(3, 18, 32, 0.94)" stroke={tag.c} strokeWidth={2.2} />
                      <text x={tag.x} y={tag.y + 6} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={800} fill={tag.c}>
                        {tag.l}
                      </text>
                    </g>
                  ))}

                  <text x={1342} y={554} textAnchor="middle" fontFamily={FONTS.display} fontSize={30} fontWeight={800} fill={COLORS.textPrimary}>
                    Caos Físico Real · Imposible de Simular
                  </text>
                  <text x={1342} y={604} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fill={COLORS.textSecondary}>
                    Miles de millones de variables físicas cambiando cada instante
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 1.3: Widescreen EARTH <-> HEART Anagram & DigitalTerraKey Reveal */}
        {id === 'ep1_s1_earth_heart' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bHeart.fadeIn }}>
            {(() => {
              const p = bHeart.progress;
              const morph = easeInOutCubic(clamp01((p - 0.20) / 0.32));
              const brandIn = easeOutCubic(clamp01((p - 0.50) / 0.24));
              const cx = W / 2;
              const cy = 286;

              const slots = [620, 758, 896, 1034, 1172];
              const letters = [
                { ch: 'E', from: 0, to: 1, arcY: -86 },
                { ch: 'A', from: 1, to: 2, arcY: -66 },
                { ch: 'R', from: 2, to: 3, arcY: -66 },
                { ch: 'T', from: 3, to: 4, arcY: -86 },
                { ch: 'H', from: 4, to: 0, arcY: 118 },
              ];

              const ecg: string[] = [];
              for (let x = 100; x <= W - 100; x += 8) {
                const normX = (x - 100) / (W - 200);
                const phase = ((normX * 3.0 - (frame / 30) * 0.9) % 1 + 1) % 1;
                let dy = 0;
                if (phase > 0.44 && phase < 0.48) dy = -20;
                else if (phase >= 0.48 && phase < 0.51) dy = 32;
                else if (phase >= 0.51 && phase < 0.55) dy = -110 * (0.75 + 0.25 * hb);
                else if (phase >= 0.55 && phase < 0.59) dy = 44;
                else if (phase >= 0.62 && phase < 0.70) dy = -24 * Math.sin(((phase - 0.62) / 0.08) * Math.PI);
                ecg.push(`${x},${cy + dy}`);
              }

              return (
                <>
                  <g opacity={0.42 + hb * 0.28}>
                    <circle cx={cx} cy={cy} r={240 + hb * 12} fill="rgba(0, 229, 255, 0.05)" stroke={morph > 0.5 ? COLORS.layerMatrix : COLORS.layerPhysical} strokeWidth={2.5} />
                    {[90, 175].map((rx) => (
                      <ellipse key={rx} cx={cx} cy={cy} rx={rx} ry={240} fill="none" stroke={`${COLORS.layerPhysical}44`} strokeWidth={1.5} />
                    ))}
                    {[-120, -40, 40, 120].map((dy) => (
                      <ellipse key={dy} cx={cx} cy={cy + dy} rx={Math.sqrt(Math.max(100, 240 * 240 - dy * dy))} ry={22} fill="none" stroke={`${COLORS.layerPhysical}33`} strokeWidth={1.5} />
                    ))}
                  </g>

                  <polyline points={ecg.join(' ')} fill="none" stroke={morph > 0.5 ? COLORS.layerMatrix : COLORS.layerPhysical} strokeWidth={3.5} opacity={0.8} />

                  {letters.map((l) => {
                    const x = slots[l.from] + (slots[l.to] - slots[l.from]) * morph;
                    const y = cy + 28 + Math.sin(Math.PI * morph) * l.arcY;
                    const isH = l.ch === 'H';
                    return (
                      <g key={l.ch}>
                        <rect x={x - 52} y={y - 76} width={104} height={108} rx={20} fill="rgba(2, 14, 28, 0.92)" stroke={isH && morph > 0.2 ? COLORS.layerMatrix : COLORS.layerPhysical} strokeWidth={isH ? 3.5 : 2.5} />
                        <text x={x} y={y} textAnchor="middle" fontFamily={FONTS.display} fontSize={72} fontWeight={900} fill={isH && morph > 0.4 ? COLORS.layerMatrix : COLORS.textPrimary}>
                          {l.ch}
                        </text>
                      </g>
                    );
                  })}

                  <text x={cx} y={64} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={800} letterSpacing={3} fill={morph > 0.5 ? COLORS.layerMatrix : COLORS.layerPhysical}>
                    {morph < 0.5 ? 'EARTH · LA TIERRA FÍSICA' : 'HEART · EL CORAZÓN VIVO DEL PLANETA A 1.0 Hz'}
                  </text>

                  <g opacity={brandIn} transform={`translate(0, ${(1 - brandIn) * 26})`}>
                    <P4EspejoSvgGroup x={cx - 405} y={582} size={102} eyeColor={COLORS.layerMatrix} />
                    <text x={cx + 38} y={610} textAnchor="middle" fontFamily={FONTS.display} fontSize={86} fontWeight={900} letterSpacing={-2} fill={COLORS.textPrimary}>
                      Digital<tspan fill={COLORS.layerPhysical}>Terra</tspan><tspan fill={COLORS.layerMatrix}>Key</tspan>
                    </text>

                    {[
                      { label: 'OCÉANO Y LO DESCONOCIDO', x: 460, c: COLORS.layerPhysical },
                      { label: 'CRIPTOGRAFÍA RIGUROSA', x: 896, c: COLORS.layerMatrix },
                      { label: 'PUENTE FÍSICO ↔ DIGITAL · $DTK', x: 1332, c: COLORS.layerCommerce },
                    ].map((pill) => (
                      <g key={pill.label}>
                        <rect x={pill.x - 196} y={656} width={392} height={64} rx={32} fill={`${pill.c}16`} stroke={pill.c} strokeWidth={2.2} />
                        <text x={pill.x} y={696} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={pill.c}>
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

        {/* 1.4: 4-Episode Horizontal Miniseries Architecture Map */}
        {id === 'ep1_s1_miniseries' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bMini.fadeIn }}>
            {(() => {
              const p = bMini.progress;
              const episodes = [
                {
                  ep: 'EPISODIO 1 · HOY',
                  name: 'El Corazón de la Tierra',
                  sub: 'Boyas · Faros AIS · Peces · DigitalPulseStream · Economía en $DTK',
                  color: COLORS.layerPhysical,
                  active: true,
                },
                {
                  ep: 'EPISODIO 2',
                  name: 'La Marea y los Simbiontes',
                  sub: 'Webhooks GET/POST · Uber/DiDi/Coca-Cola · Regla 2-Char · Krakens',
                  color: COLORS.layerMatrix,
                  active: false,
                },
                {
                  ep: 'EPISODIO 3',
                  name: 'El Arquitecto (Rust + WASM)',
                  sub: 'Onda 1 Hz · Zoom Quadkey T1–T4 · Sigilo Local · Merkle Ed25519',
                  color: COLORS.layerBioTeal,
                  active: false,
                },
                {
                  ep: 'EPISODIO 4',
                  name: 'Mundos Vivos y $DTK',
                  sub: 'Matrix 3D · 1ra Persona Ave/Humano/Pez · Mercaditos · Encuestas · DaaS',
                  color: COLORS.layerCommerce,
                  active: false,
                },
              ];

              return (
                <>
                  <text x={W / 2} y={76} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} letterSpacing={2.5} fill={COLORS.textSecondary}>
                    ESTRUCTURA LINEAL DE LA MINISERIE (4 × 9 MINUTOS = 36 MIN)
                  </text>

                  <line x1={180} y1={374} x2={1612} y2={374} stroke="rgba(0, 229, 255, 0.22)" strokeWidth={6} />
                  <line x1={180} y1={374} x2={180 + easeOutCubic(p) * 1432} y2={374} stroke={COLORS.layerPhysical} strokeWidth={6} />

                  {episodes.map((e, idx) => {
                    const enter = easeOutBack(clamp01((p - idx * 0.16) / 0.2));
                    const x = 68 + idx * 428;
                    return (
                      <g key={e.ep} opacity={clamp01(enter)} transform={`translate(0, ${(1 - clamp01(enter)) * 30})`}>
                        <rect
                          x={x}
                          y={144}
                          width={392}
                          height={464}
                          rx={26}
                          fill={e.active ? 'rgba(0, 229, 255, 0.14)' : 'rgba(4, 18, 34, 0.90)'}
                          stroke={e.color}
                          strokeWidth={e.active ? 4 : 2}
                        />
                        <rect x={x + 28} y={176} width={220} height={40} rx={20} fill={`${e.color}22`} stroke={e.color} strokeWidth={1.8} />
                        <text x={x + 138} y={202} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={900} fill={e.color}>
                          {e.ep}
                        </text>
                        <text x={x + 28} y={280} fontFamily={FONTS.display} fontSize={32} fontWeight={900} fill={COLORS.textPrimary}>
                          {e.name.split(' ').slice(0, 3).join(' ')}
                        </text>
                        <text x={x + 28} y={322} fontFamily={FONTS.display} fontSize={32} fontWeight={900} fill={e.color}>
                          {e.name.split(' ').slice(3).join(' ')}
                        </text>
                        <line x1={x + 28} y1={360} x2={x + 364} y2={360} stroke={`${e.color}44`} strokeWidth={2} />
                        <foreignObject x={x + 28} y={386} width={336} height={190}>
                          <div
                            style={{
                              fontFamily: FONTS.body,
                              fontSize: 23,
                              lineHeight: 1.4,
                              color: COLORS.textSecondary,
                            }}
                          >
                            {e.sub}
                          </div>
                        </foreignObject>
                      </g>
                    );
                  })}

                  <text x={W / 2} y={692} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={800} fill={COLORS.layerMatrix}>
                    HOY COMENZAMOS POR LA BASE: CAPA 1 FÍSICA, BIOLÓGICA Y ECONOMÍA EN $DTK
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 1.5: Why It Matters Across 4 Disciplines */}
        {id === 'ep1_s1_audiences' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bAud.fadeIn }}>
            {(() => {
              const p = bAud.progress;
              const cards = [
                {
                  who: 'OCEANÓGRAFOS Y CIENTÍFICOS',
                  what: 'Telemetría real de NOAA, Open-Meteo, AIS y USGS verificable segundo a segundo.',
                  x: 80,
                  y: 110,
                  c: COLORS.layerPhysical,
                },
                {
                  who: 'BIÓLOGOS Y PRIVACIDAD',
                  what: 'Ecosistema vivo con absorción, simbiontes y DigitalPulseStream sin fotos ni PII.',
                  x: 924,
                  y: 110,
                  c: COLORS.layerBio,
                },
                {
                  who: 'CRIPTÓGRAFOS E INGENIERÍA',
                  what: 'BLAKE3, SHA3-256 truncado al 96.87%, Argon2id, Ed25519, Rust + WASM local.',
                  x: 80,
                  y: 416,
                  c: COLORS.layerMatrix,
                },
                {
                  who: 'INVERSIONISTAS Y COMERCIO',
                  what: 'Economía real circular incrustada desde tiendas y puertos operando en $DTK.',
                  x: 924,
                  y: 416,
                  c: COLORS.layerCommerce,
                },
              ];

              return (
                <>
                  <text x={W / 2} y={64} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2.2} fill={COLORS.layerCommerce}>
                    ¿POR QUÉ IMPORTA DIGITALTERRAKEY?
                  </text>

                  {cards.map((card, i) => {
                    const enter = easeOutCubic(clamp01((p - i * 0.14) / 0.24));
                    return (
                      <g key={card.who} opacity={enter} transform={`translate(0, ${(1 - enter) * 24})`}>
                        <rect x={card.x} y={card.y} width={788} height={268} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={card.c} strokeWidth={3} />
                        <rect x={card.x} y={card.y} width={14} height={268} rx={7} fill={card.c} />
                        <text x={card.x + 42} y={card.y + 66} fontFamily={FONTS.mono} fontSize={25} fontWeight={900} fill={card.c}>
                          {card.who}
                        </text>
                        <foreignObject x={card.x + 42} y={card.y + 96} width={712} height={150}>
                          <div
                            style={{
                              fontFamily: FONTS.body,
                              fontSize: 27,
                              lineHeight: 1.38,
                              color: COLORS.textPrimary,
                            }}
                          >
                            {card.what}
                          </div>
                        </foreignObject>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}
      </div>

      <WidescreenFooterCard
        label={activeBeat.footerLabel}
        value={activeBeat.footerValue}
        accent={scene.accent}
        beatProgress={activeProgress}
        beatLocalFrame={frame - activeBeat.startFrame}
      />
    </AbsoluteFill>
  );
};
