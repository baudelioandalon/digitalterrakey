import React from 'react';
import { useCurrentFrame } from 'remotion';
import {
  clamp01,
  easeInOutCubic,
  easeOutCubic,
  pulse1Hz,
  seededRand,
} from '../components/BeatHelpers';
import { P4EspejoSvgGroup } from '../components/P4EspejoMark';
import type { BeatTiming } from '../timeline.generated';
import { COLORS, FONTS, SAFE_ZONE } from '../tokens';
import type { ShortVisualMeta } from './ShortTypes';

const W = SAFE_ZONE.contentWidth; // 912
const H = SAFE_ZONE.stageHeight; // 1136

interface Props {
  visual: ShortVisualMeta;
  beat: BeatTiming;
  beatIndex: number;
  beatProgress: number;
  beatLocalFrame: number;
}

export const ShortVisualStage: React.FC<Props> = ({
  visual,
  beat,
  beatIndex,
  beatProgress,
  beatLocalFrame,
}) => {
  const frame = useCurrentFrame();
  const hb = pulse1Hz(frame);
  const fade = easeOutCubic(clamp01(beatLocalFrame / 12));
  const cx = W / 2;
  const accent = visual.accent;
  const nodes = visual.keyNodes;

  // Shared top visual telemetry badge strip inside stage
  const renderTelemetryNodes = (yTop: number) => (
    <g>
      {nodes.slice(0, 3).map((lbl, idx) => {
        const bw = 276;
        const gap = 22;
        const startX = cx - (Math.min(3, nodes.length) * bw + (Math.min(3, nodes.length) - 1) * gap) / 2;
        const bx = startX + idx * (bw + gap);
        const active = idx === beatIndex % Math.max(1, nodes.length);
        return (
          <g key={`${lbl}-${idx}`}>
            <rect
              x={bx}
              y={yTop}
              width={bw}
              height={68}
              rx={18}
              fill={active ? `${accent}24` : 'rgba(4, 21, 36, 0.85)'}
              stroke={active ? accent : `${accent}44`}
              strokeWidth={active ? 2.8 : 1.5}
            />
            <text
              x={bx + bw / 2}
              y={yTop + 41}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={18}
              fontWeight={800}
              fill={active ? COLORS.textPrimary : COLORS.textSecondary}
            >
              {lbl}
            </text>
          </g>
        );
      })}
    </g>
  );

  const renderCoreDiagram = () => {
    switch (visual.visualKind) {
      case 'prng-trap': {
        const rng = seededRand(visual.number * 97 + 13);
        const scanY = 230 + clamp01(beatProgress) * 320;
        const cols = 10;
        const rows = 5;
        return (
          <g>
            {/* Deterministic Silicon Grid */}
            <rect
              x={76}
              y={170}
              width={760}
              height={370}
              rx={26}
              fill="rgba(6, 20, 36, 0.9)"
              stroke={beatIndex === 0 ? COLORS.layerAlert : accent}
              strokeWidth={2.5}
            />
            <text
              x={cx}
              y={212}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={20}
              fontWeight={800}
              fill={COLORS.layerAlert}
            >
              SILICIO AISLADO · SECUENCIA REPETIBLE
            </text>
            {Array.from({ length: rows }).map((_, r) =>
              Array.from({ length: cols }).map((__, c) => {
                const px = 112 + c * 70;
                const py = 236 + r * 56;
                const val = Math.floor((rng() * 16 + Math.floor(frame / 10) * (r + 1)) % 16)
                  .toString(16)
                  .toUpperCase();
                const hit = py < scanY;
                return (
                  <g key={`${r}-${c}`}>
                    <rect
                      x={px}
                      y={py}
                      width={58}
                      height={44}
                      rx={10}
                      fill={hit ? 'rgba(255, 59, 92, 0.22)' : 'rgba(0, 229, 255, 0.10)'}
                      stroke={hit ? COLORS.layerAlert : 'rgba(0, 229, 255, 0.35)'}
                      strokeWidth={1.6}
                    />
                    <text
                      x={px + 29}
                      y={py + 30}
                      textAnchor="middle"
                      fontFamily={FONTS.mono}
                      fontSize={22}
                      fontWeight={800}
                      fill={hit ? COLORS.layerAlert : COLORS.textPrimary}
                    >
                      {val}
                    </text>
                  </g>
                );
              }),
            )}
            <line
              x1={92}
              y1={scanY}
              x2={820}
              y2={scanY}
              stroke={COLORS.layerAlert}
              strokeWidth={3}
              strokeDasharray="10 6"
            />
            {/* Ocean Wave Contrast */}
            <path
              d={`M 76 680 Q 250 ${620 + Math.sin(frame * 0.1) * 35}, 456 680 T 836 680`}
              fill="none"
              stroke={COLORS.layerPhysical}
              strokeWidth={5}
            />
            <path
              d={`M 76 725 Q 290 ${675 + Math.cos(frame * 0.08) * 32}, 490 725 T 836 725`}
              fill="none"
              stroke={COLORS.layerMatrix}
              strokeWidth={3.5}
              opacity={0.75}
            />
            <P4EspejoSvgGroup x={cx} y={695 + hb * -8} size={135} eyeColor={COLORS.layerMatrix} />
          </g>
        );
      }

      case 'earth-heart': {
        const ringR = 148 + hb * 38;
        return (
          <g>
            <circle
              cx={cx}
              cy={470}
              r={ringR + 95}
              fill="none"
              stroke={`${accent}30`}
              strokeWidth={2}
              strokeDasharray="12 10"
            />
            <circle
              cx={cx}
              cy={470}
              r={ringR + 36}
              fill={`${accent}0D`}
              stroke={`${accent}66`}
              strokeWidth={2.5}
            />
            <circle
              cx={cx}
              cy={470}
              r={ringR}
              fill="rgba(4, 21, 36, 0.92)"
              stroke={COLORS.layerMatrix}
              strokeWidth={3.5}
            />
            <P4EspejoSvgGroup
              x={cx}
              y={470}
              size={220 + hb * 16}
              eyeColor={COLORS.layerMatrix}
            />
            <text
              x={cx}
              y={710}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={30}
              fontWeight={900}
              letterSpacing={5}
              fill={COLORS.layerMatrix}
            >
              EARTH ↔ HEART · 1.0 Hz
            </text>
            <text
              x={cx}
              y={758}
              textAnchor="middle"
              fontFamily={FONTS.display}
              fontSize={52}
              fontWeight={900}
              fill={COLORS.textPrimary}
            >
              Digital<tspan fill={COLORS.layerPhysical}>Terra</tspan>
              <tspan fill={COLORS.layerMatrix}>Key</tspan>
            </text>
          </g>
        );
      }

      case 'buoy-merkle': {
        const leafX = [176, 362, 550, 736];
        const midX = [269, 643];
        const stepP = easeInOutCubic(clamp01(beatProgress * 1.4));
        return (
          <g>
            {/* Buoy sensors at bottom */}
            {leafX.map((lx, i) => (
              <g key={lx}>
                <line
                  x1={lx}
                  y1={640}
                  x2={midX[Math.floor(i / 2)]}
                  y2={470}
                  stroke={`${accent}88`}
                  strokeWidth={2.8}
                />
                <circle
                  cx={lx + (midX[Math.floor(i / 2)] - lx) * stepP}
                  cy={640 + (470 - 640) * stepP}
                  r={7}
                  fill={COLORS.layerMatrix}
                />
                <rect
                  x={lx - 68}
                  y={640}
                  width={136}
                  height={92}
                  rx={18}
                  fill="rgba(4, 21, 36, 0.94)"
                  stroke={accent}
                  strokeWidth={2.4}
                />
                <text
                  x={lx}
                  y={680}
                  textAnchor="middle"
                  fontFamily={FONTS.mono}
                  fontSize={16}
                  fontWeight={800}
                  fill={accent}
                >
                  {['NOAA #41', 'CO-OPS', 'OPEN-MET', 'USGS M4+'][i]}
                </text>
                <text
                  x={lx}
                  y={712}
                  textAnchor="middle"
                  fontFamily={FONTS.mono}
                  fontSize={15}
                  fill={COLORS.textSecondary}
                >
                  BLAKE3 h{i}
                </text>
              </g>
            ))}
            {midX.map((mx, i) => (
              <g key={mx}>
                <line
                  x1={mx}
                  y1={430}
                  x2={cx}
                  y2={285}
                  stroke={COLORS.layerMatrix}
                  strokeWidth={3}
                />
                <rect
                  x={mx - 90}
                  y={412}
                  width={180}
                  height={68}
                  rx={16}
                  fill="rgba(4, 25, 42, 0.95)"
                  stroke={COLORS.layerBioTeal}
                  strokeWidth={2.5}
                />
                <text
                  x={mx}
                  y={454}
                  textAnchor="middle"
                  fontFamily={FONTS.mono}
                  fontSize={18}
                  fontWeight={800}
                  fill={COLORS.textPrimary}
                >
                  NODO BLAKE3 #{i + 1}
                </text>
              </g>
            ))}
            {/* BuoyRoot Crown */}
            <rect
              x={cx - 175}
              y={200}
              width={350}
              height={96}
              rx={24}
              fill="rgba(0, 255, 157, 0.14)"
              stroke={COLORS.layerMatrix}
              strokeWidth={3.2}
            />
            <text
              x={cx}
              y={242}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={22}
              fontWeight={900}
              fill={COLORS.layerMatrix}
            >
              MERKLE BUOY_ROOT
            </text>
            <text
              x={cx}
              y={274}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={16}
              fill={COLORS.textPrimary}
            >
              Tick UTC · Auditable 0-PII
            </text>
          </g>
        );
      }

      case 'maritime-drop': {
        const dropY = 470 + clamp01(beatProgress) * 230;
        return (
          <g>
            {/* Lighthouse + Ship sweep */}
            <rect
              x={100}
              y={195}
              width={712}
              height={230}
              rx={24}
              fill="rgba(4, 21, 36, 0.92)"
              stroke={COLORS.layerPhysical}
              strokeWidth={2.5}
            />
            <text
              x={136}
              y={245}
              fontFamily={FONTS.mono}
              fontSize={19}
              fontWeight={800}
              fill={COLORS.layerCommerce}
            >
              ADUANA / PUERTO UN/LOCODE (SIN PII)
            </text>
            <text
              x={136}
              y={292}
              fontFamily={FONTS.mono}
              fontSize={23}
              fontWeight={800}
              fill={COLORS.textPrimary}
            >
              MXZLO · RTM · SGSIN · AIS EN VIVO
            </text>
            <rect
              x={136}
              y={324}
              width={640}
              height={68}
              rx={14}
              fill="rgba(0, 229, 255, 0.1)"
              stroke={COLORS.layerPhysical}
              strokeWidth={1.6}
            />
            <text
              x={cx}
              y={366}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={19}
              fill={COLORS.layerMatrix}
            >
              SHA3-256 + &quot;:MARITIME_DROP&quot; → 2 CHARS IRREVERSIBLES
            </text>
            {/* Falling drop */}
            <line
              x1={cx}
              y1={425}
              x2={cx}
              y2={720}
              stroke={`${COLORS.layerPhysical}66`}
              strokeWidth={4}
              strokeDasharray="10 8"
            />
            <circle
              cx={cx}
              cy={dropY}
              r={36 + hb * 8}
              fill={COLORS.layerPhysical}
              opacity={0.28}
            />
            <circle cx={cx} cy={dropY} r={18} fill={COLORS.layerMatrix} />
            <ellipse
              cx={cx}
              cy={725}
              rx={160 + hb * 110}
              ry={44 + hb * 20}
              fill="none"
              stroke={COLORS.layerPhysical}
              strokeWidth={3}
              opacity={0.75}
            />
            <text
              x={cx}
              y={732}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={20}
              fontWeight={900}
              fill={COLORS.textPrimary}
            >
              ONDA HAVERSINE · 1,500 km/s
            </text>
          </g>
        );
      }

      case 'tide-twochar': {
        const chars = '9f4a8c1b7e02d5a3b94c1f087e3a21d0c8b4f6e290a1d3e7'.split('');
        return (
          <g>
            <rect
              x={84}
              y={195}
              width={744}
              height={175}
              rx={24}
              fill="rgba(4, 21, 36, 0.92)"
              stroke={COLORS.layerBioTeal}
              strokeWidth={2.4}
            />
            <text
              x={cx}
              y={238}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={19}
              fontWeight={800}
              fill={COLORS.layerBioTeal}
            >
              HASH COMPLETO (64 HEX) → SE DESCARTA EL 96.875%
            </text>
            <text
              x={cx}
              y={308}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={24}
              letterSpacing={2}
              fill={COLORS.textMuted}
            >
              {chars.slice(0, 26).join('')}
              <tspan fill={COLORS.layerMatrix} fontWeight={900} fontSize={36}>
                {' '}
                [k7]{' '}
              </tspan>
              {chars.slice(28, 40).join('')}
            </text>
            {/* Funnel */}
            <polygon
              points="180,410 732,410 536,595 376,595"
              fill="rgba(45, 212, 191, 0.10)"
              stroke={COLORS.layerBioTeal}
              strokeWidth={3}
            />
            <rect
              x={cx - 125}
              y={615}
              width={250}
              height={120}
              rx={24}
              fill="rgba(0, 255, 157, 0.16)"
              stroke={COLORS.layerMatrix}
              strokeWidth={3.5}
            />
            <text
              x={cx}
              y={678}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={44}
              fontWeight={900}
              fill={COLORS.layerMatrix}
            >
              &quot;k7&quot;
            </text>
            <text
              x={cx}
              y={714}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={16}
              fill={COLORS.textPrimary}
            >
              TWOCHARFRAGMENT · IRREVERSIBLE
            </text>
          </g>
        );
      }

      case 'reef-symbiont': {
        const reefs = [
          { t: 'AGUA SALADA', s: 'Web Abierta · DNS · HTTP Ping', y: 200, c: COLORS.layerPhysical },
          { t: 'AGUA DULCE', s: 'Intranets · Redes Privadas · Honeypots', y: 390, c: COLORS.layerBioTeal },
          { t: 'ESTUARIOS', s: 'Webhooks Marcas · Simbiontes · Krakens', y: 580, c: COLORS.layerCommerce },
        ];
        return (
          <g>
            {reefs.map((r, i) => (
              <g key={r.t}>
                <rect
                  x={92}
                  y={r.y}
                  width={728}
                  height={146}
                  rx={24}
                  fill={`${r.c}14`}
                  stroke={r.c}
                  strokeWidth={beatIndex === i ? 3.5 : 2}
                />
                <circle cx={152} cy={r.y + 73} r={20 + hb * 6} fill={r.c} opacity={0.85} />
                <text
                  x={198}
                  y={r.y + 62}
                  fontFamily={FONTS.mono}
                  fontSize={24}
                  fontWeight={900}
                  fill={r.c}
                >
                  {r.t}
                </text>
                <text
                  x={198}
                  y={r.y + 102}
                  fontFamily={FONTS.body}
                  fontSize={23}
                  fontWeight={600}
                  fill={COLORS.textPrimary}
                >
                  {r.s}
                </text>
              </g>
            ))}
          </g>
        );
      }

      case 'facecheck-barrier': {
        const pulseX = 330 + clamp01(beatProgress) * 250;
        return (
          <g>
            {/* Left: FaceCheck Local Enclave */}
            <rect
              x={68}
              y={210}
              width={326}
              height={480}
              rx={26}
              fill="rgba(168, 85, 247, 0.14)"
              stroke={COLORS.layerBio}
              strokeWidth={3}
            />
            <text
              x={231}
              y={260}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={21}
              fontWeight={900}
              fill={COLORS.layerBio}
            >
              FACECHECK LOCAL
            </text>
            <text
              x={231}
              y={340}
              textAnchor="middle"
              fontFamily={FONTS.body}
              fontSize={22}
              fontWeight={700}
              fill={COLORS.textPrimary}
            >
              Prueba de vida + Rostro
            </text>
            <text
              x={231}
              y={380}
              textAnchor="middle"
              fontFamily={FONTS.body}
              fontSize={20}
              fill={COLORS.textSecondary}
            >
              Nunca sale del enclave
            </text>
            <rect
              x={104}
              y={445}
              width={254}
              height={76}
              rx={16}
              fill="rgba(255, 59, 92, 0.16)"
              stroke={COLORS.layerAlert}
              strokeWidth={2}
            />
            <text
              x={231}
              y={491}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={18}
              fontWeight={800}
              fill={COLORS.layerAlert}
            >
              0 FOTOS · 0 INE · 0 GPS
            </text>
            {/* Center HMAC Firewall */}
            <rect
              x={418}
              y={195}
              width={76}
              height={510}
              rx={20}
              fill="rgba(0, 255, 157, 0.18)"
              stroke={COLORS.layerMatrix}
              strokeWidth={3}
            />
            <text
              x={456}
              y={455}
              textAnchor="middle"
              transform="rotate(-90 456 455)"
              fontFamily={FONTS.mono}
              fontSize={22}
              fontWeight={900}
              fill={COLORS.layerMatrix}
            >
              BARRERA HMAC-SHA256 · deny_unknown
            </text>
            {/* Right: DigitalTerraKey Ocean */}
            <rect
              x={518}
              y={210}
              width={326}
              height={480}
              rx={26}
              fill="rgba(0, 229, 255, 0.12)"
              stroke={COLORS.layerPhysical}
              strokeWidth={3}
            />
            <text
              x={681}
              y={260}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={21}
              fontWeight={900}
              fill={COLORS.layerPhysical}
            >
              DIGITALTERRAKEY
            </text>
            <P4EspejoSvgGroup x={681} y={405} size={150 + hb * 12} eyeColor={COLORS.layerMatrix} />
            <text
              x={681}
              y={535}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={18}
              fontWeight={800}
              fill={COLORS.textPrimary}
            >
              1 PEZ = 1 CUENTA
            </text>
            <text
              x={681}
              y={570}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={16}
              fill={COLORS.layerMatrix}
            >
              fish_id (64 hex pre-HMAC)
            </text>
            <circle cx={pulseX} cy={628} r={14} fill={COLORS.layerMatrix} />
          </g>
        );
      }

      case 'fish-consume': {
        const mergeP = easeInOutCubic(clamp01(beatProgress * 1.25));
        const xA = 230 + mergeP * 170;
        const xB = 682 - mergeP * 170;
        return (
          <g>
            <rect
              x={84}
              y={195}
              width={744}
              height={110}
              rx={20}
              fill="rgba(4, 21, 36, 0.9)"
              stroke={COLORS.layerBio}
              strokeWidth={2.5}
            />
            <text
              x={cx}
              y={244}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={21}
              fontWeight={900}
              fill={COLORS.layerBio}
            >
              REGLA CONSUME: MASTER &gt; EDAD (born_at_ms)
            </text>
            <text
              x={cx}
              y={282}
              textAnchor="middle"
              fontFamily={FONTS.body}
              fontSize={22}
              fill={COLORS.textPrimary}
            >
              Master siempre absorbe; en empate, prevalece el pez más antiguo
            </text>
            {/* Fish A (Master / Older) */}
            <g opacity={1}>
              <circle
                cx={xA}
                cy={490}
                r={105 + mergeP * 28}
                fill="rgba(0, 255, 157, 0.16)"
                stroke={COLORS.layerMatrix}
                strokeWidth={3.5}
              />
              <P4EspejoSvgGroup x={xA} y={482} size={135 + mergeP * 30} eyeColor={COLORS.layerMatrix} />
              <text
                x={xA}
                y={635}
                textAnchor="middle"
                fontFamily={FONTS.mono}
                fontSize={18}
                fontWeight={900}
                fill={COLORS.layerMatrix}
              >
                GANADOR (is_master)
              </text>
            </g>
            {/* Fish B (Consumed peer) */}
            <g opacity={1 - mergeP * 0.78}>
              <circle
                cx={xB}
                cy={490}
                r={76 * (1 - mergeP * 0.4)}
                fill="rgba(255, 184, 0, 0.16)"
                stroke={COLORS.layerCommerce}
                strokeWidth={2.5}
                strokeDasharray="8 6"
              />
              <P4EspejoSvgGroup
                x={xB}
                y={490}
                size={90 * (1 - mergeP * 0.45)}
                eyeColor={COLORS.layerCommerce}
                bodyColor="#FDE68A"
              />
              <text
                x={xB}
                y={635}
                textAnchor="middle"
                fontFamily={FONTS.mono}
                fontSize={17}
                fontWeight={800}
                fill={COLORS.layerCommerce}
              >
                ABSORBIDO → consumed_fish
              </text>
            </g>
            <text
              x={cx}
              y={735}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={20}
              fontWeight={800}
              fill={COLORS.textPrimary}
            >
              DEFENSA ANTI-SYBIL · LINAJE HISTÓRICO SIN PII
            </text>
          </g>
        );
      }

      case 'pulse-ecg': {
        const scanX = 110 + ((frame * 8) % 690);
        return (
          <g>
            <rect
              x={78}
              y={205}
              width={756}
              height={320}
              rx={26}
              fill="rgba(3, 14, 28, 0.95)"
              stroke={accent}
              strokeWidth={3}
            />
            <text
              x={116}
              y={252}
              fontFamily={FONTS.mono}
              fontSize={20}
              fontWeight={900}
              fill={COLORS.layerMatrix}
            >
              DIGITALPULSESTREAM · ELECTROCARDIOGRAMA HUMANO 1.0 Hz
            </text>
            {/* ECG waveform: Active -> Fading -> Flatline */}
            <polyline
              points="112,390 190,390 212,350 228,440 250,285 272,465 292,390 365,390 385,368 402,415 418,342 436,422 454,390 540,390 610,390 795,390"
              fill="none"
              stroke={COLORS.layerMatrix}
              strokeWidth={4.5}
              strokeLinejoin="round"
            />
            <line x1={scanX} y1={270} x2={scanX} y2={495} stroke={accent} strokeWidth={2.5} opacity={0.75} />
            {/* 3 state badges */}
            {[
              { lbl: 'ACTIVE', sub: '1.0 amp', x: 112, c: COLORS.layerMatrix },
              { lbl: 'FADING', sub: '0.95 → 0.05', x: 356, c: COLORS.layerCommerce },
              { lbl: 'FLATLINE', sub: '0.0 PulseEnd', x: 600, c: COLORS.layerAlert },
            ].map((st) => (
              <g key={st.lbl}>
                <rect
                  x={st.x}
                  y={565}
                  width={210}
                  height={118}
                  rx={20}
                  fill={`${st.c}16`}
                  stroke={st.c}
                  strokeWidth={2.5}
                />
                <text
                  x={st.x + 105}
                  y={614}
                  textAnchor="middle"
                  fontFamily={FONTS.mono}
                  fontSize={22}
                  fontWeight={900}
                  fill={st.c}
                >
                  {st.lbl}
                </text>
                <text
                  x={st.x + 105}
                  y={652}
                  textAnchor="middle"
                  fontFamily={FONTS.mono}
                  fontSize={18}
                  fill={COLORS.textPrimary}
                >
                  {st.sub}
                </text>
              </g>
            ))}
            <text
              x={cx}
              y={742}
              textAnchor="middle"
              fontFamily={FONTS.body}
              fontSize={23}
              fontWeight={700}
              fill={COLORS.textSecondary}
            >
              Continuidad de vida verificable sin revelar identidades
            </text>
          </g>
        );
      }

      case 'quadkey-ladder': {
        const tiers = [
          { t: 'T1 · 128b', d: 'Entropía Física 1 Hz', w: 420, y: 205, c: COLORS.layerPhysical },
          { t: 'T2 · 256b', d: '+ Marea Viva (2 chars)', w: 520, y: 325, c: COLORS.layerBioTeal },
          { t: 'T3 · 384b', d: '+ Pulso FaceCheck', w: 620, y: 445, c: COLORS.layerBio },
          { t: 'T4 · 512b MASTER', d: '+ Sal Cliente WASM + Quadkey z=30', w: 728, y: 565, c: COLORS.layerMatrix },
        ];
        return (
          <g>
            {tiers.map((row, idx) => (
              <g key={row.t}>
                <rect
                  x={cx - row.w / 2}
                  y={row.y}
                  width={row.w}
                  height={94}
                  rx={20}
                  fill={`${row.c}18`}
                  stroke={row.c}
                  strokeWidth={idx === beatIndex ? 3.5 : 2.2}
                />
                <text
                  x={cx}
                  y={row.y + 42}
                  textAnchor="middle"
                  fontFamily={FONTS.mono}
                  fontSize={22}
                  fontWeight={900}
                  fill={row.c}
                >
                  {row.t}
                </text>
                <text
                  x={cx}
                  y={row.y + 74}
                  textAnchor="middle"
                  fontFamily={FONTS.body}
                  fontSize={20}
                  fontWeight={600}
                  fill={COLORS.textPrimary}
                >
                  {row.d}
                </text>
              </g>
            ))}
            <text
              x={cx}
              y={725}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={20}
              fontWeight={800}
              fill={COLORS.layerCommerce}
            >
              BIP-39 · Ed25519 · secp256k1 · X25519 · AES-256-GCM
            </text>
          </g>
        );
      }

      case 'mcp-relay': {
        return (
          <g>
            <rect
              x={92}
              y={200}
              width={728}
              height={160}
              rx={24}
              fill="rgba(0, 229, 255, 0.12)"
              stroke={COLORS.layerPhysical}
              strokeWidth={2.8}
            />
            <text
              x={cx}
              y={254}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={23}
              fontWeight={900}
              fill={COLORS.layerPhysical}
            >
              NODO PRIMARIO (1 Hz) ── Ed25519 ──▶ RELAYS
            </text>
            <text
              x={cx}
              y={308}
              textAnchor="middle"
              fontFamily={FONTS.body}
              fontSize={22}
              fill={COLORS.textPrimary}
            >
              Buffers circulares en RAM (60 s) · 0-DB en el stream vivo
            </text>
            {/* 3 isolated lanes */}
            {[
              { lbl: 'COLA FÍSICA', s: 'Boyas NOAA · USGS · AIS', y: 405, c: COLORS.layerMatrix },
              { lbl: 'COLA FACECHECK', s: 'HMAC Tiempo Constante', y: 515, c: COLORS.layerBio },
              { lbl: 'COLA MCP / PÚBLICA', s: 'Ríos & Lagos · MMDB sin IP', y: 625, c: COLORS.layerCommerce },
            ].map((q) => (
              <g key={q.lbl}>
                <rect
                  x={112}
                  y={q.y}
                  width={688}
                  height={86}
                  rx={18}
                  fill={`${q.c}16`}
                  stroke={q.c}
                  strokeWidth={2.4}
                />
                <text
                  x={146}
                  y={q.y + 37}
                  fontFamily={FONTS.mono}
                  fontSize={20}
                  fontWeight={900}
                  fill={q.c}
                >
                  {q.lbl}
                </text>
                <text
                  x={146}
                  y={q.y + 68}
                  fontFamily={FONTS.body}
                  fontSize={20}
                  fill={COLORS.textPrimary}
                >
                  {q.s}
                </text>
              </g>
            ))}
          </g>
        );
      }

      case 'worlds-dtk':
      default: {
        return (
          <g>
            <circle
              cx={cx}
              cy={420}
              r={185 + hb * 14}
              fill="rgba(255, 184, 0, 0.08)"
              stroke={COLORS.layerCommerce}
              strokeWidth={3}
            />
            <circle
              cx={cx}
              cy={420}
              r={138}
              fill="rgba(0, 229, 255, 0.08)"
              stroke={COLORS.layerPhysical}
              strokeWidth={2}
              strokeDasharray="8 6"
            />
            <P4EspejoSvgGroup x={cx} y={405} size={175} eyeColor={COLORS.layerMatrix} />
            <text
              x={cx}
              y={530}
              textAnchor="middle"
              fontFamily={FONTS.mono}
              fontSize={36}
              fontWeight={900}
              fill={COLORS.layerCommerce}
            >
              $DTK ECOSISTEMA
            </text>
            {[
              { t: 'PEZ · CARDUMEN', x: 112 },
              { t: 'MERCADITOS', x: 362 },
              { t: 'ENCUESTAS · DaaS', x: 612 },
            ].map((p) => (
              <g key={p.t}>
                <rect
                  x={p.x}
                  y={640}
                  width={220}
                  height={82}
                  rx={18}
                  fill="rgba(4, 21, 36, 0.94)"
                  stroke={accent}
                  strokeWidth={2.2}
                />
                <text
                  x={p.x + 110}
                  y={689}
                  textAnchor="middle"
                  fontFamily={FONTS.mono}
                  fontSize={17}
                  fontWeight={800}
                  fill={COLORS.textPrimary}
                >
                  {p.t}
                </text>
              </g>
            ))}
          </g>
        );
      }
    }
  };

  return (
    <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: fade }}>
      {renderTelemetryNodes(48)}
      {renderCoreDiagram()}

      {/* Spoken beat kinetic caption box in lower safe region of stage */}
      <rect
        x={44}
        y={792}
        width={W - 88}
        height={292}
        rx={26}
        fill="rgba(3, 15, 28, 0.90)"
        stroke={`${accent}55`}
        strokeWidth={2}
      />
      <text
        x={76}
        y={836}
        fontFamily={FONTS.mono}
        fontSize={17}
        fontWeight={800}
        letterSpacing={1.4}
        fill={accent}
      >
        {visual.metricLabel} · {visual.metricValue}
      </text>
      <foreignObject x={74} y={856} width={W - 148} height={206}>
        <div
          style={{
            fontFamily: FONTS.display,
            fontSize: 31,
            fontWeight: 700,
            lineHeight: 1.32,
            color: COLORS.textPrimary,
            letterSpacing: -0.3,
          }}
        >
          {beat.text}
        </div>
      </foreignObject>
    </svg>
  );
};
