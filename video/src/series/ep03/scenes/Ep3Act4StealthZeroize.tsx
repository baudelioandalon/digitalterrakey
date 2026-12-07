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
const ACT_LABELS = ['ACTO 1 · CRATES RUST', 'ACTO 2 · ONDA 1 Hz', 'ACTO 3 · QUADKEY T1-T4', 'ACTO 4 · SIGILO WASM', 'ACTO 5 · MERKLE & WALLETS'];

export const Ep3Act4StealthZeroize: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[3];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bStealth = getBeatState(frame, 'ep3_s4_stealth_wasm', TIMELINE.beats);
  const bBlind = getBeatState(frame, 'ep3_s4_api_blind', TIMELINE.beats);
  const bZero = getBeatState(frame, 'ep3_s4_zeroize', TIMELINE.beats);
  const bFail = getBeatState(frame, 'ep3_s4_fail_closed', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 03/04"
        architectVersion={TIMELINE.architectVersion}
        totalLabel="09:00"
        actLabels={ACT_LABELS}
        sceneIndex={3}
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
        {/* 4.1: Local WASM Stealth Mode */}
        {id === 'ep3_s4_stealth_wasm' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bStealth.fadeIn }}>
            <rect x={80} y={76} width={920} height={600} rx={28} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={540} y={134} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
              TU NAVEGADOR (MODO SIGILO WASM)
            </text>
            {[
              '• Trayectoria sub-píxel de cursor (dx, dy)',
              '• Deltas de rueda y gestos de zoom',
              '• Bits LSB IEEE-754 de (lat, lon, zoom)',
              '• Jitter temporal performance.now()',
              '• 32 bytes frescos crypto.getRandomValues()',
            ].map((line, i) => (
              <g key={line} transform={`translate(132, ${184 + i * 74})`}>
                <rect x={0} y={0} width={816} height={58} rx={12} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={1.8} />
                <text x={24} y={37} fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.textPrimary}>
                  {line}
                </text>
              </g>
            ))}
            <text x={540} y={616} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              ✓ LLAVE DERIVADA 100% EN RAM DEL CLIENTE
            </text>

            {/* Barrier & Server */}
            <rect x={1060} y={76} width={652} height={600} rx={28} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
            <text x={1386} y={134} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
              SERVIDOR DIGITALTERRAKEY
            </text>
            <text x={1386} y={248} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
              WS /v1/stream → solo envía pulsos públicos
            </text>
            <rect x={1120} y={316} width={532} height={240} rx={22} fill="rgba(255, 59, 92, 0.12)" stroke={COLORS.layerAlert} strokeWidth={2.5} />
            <text x={1386} y={396} textAnchor="middle" fontFamily={FONTS.mono} fontSize={36} fontWeight={900} fill={COLORS.layerAlert}>
              0 BYTES SECRETOS
            </text>
            <text x={1386} y={452} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fontWeight={700} fill={COLORS.textPrimary}>
              Ni latitud, ni zoom, ni semilla
            </text>
            <text x={1386} y={494} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fontWeight={700} fill={COLORS.textPrimary}>
              viajan por la red jamás
            </text>
          </svg>
        )}

        {/* 4.2: Blind Commitment API */}
        {id === 'ep3_s4_api_blind' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bBlind.fadeIn }}>
            <rect x={110} y={84} width={1572} height={580} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
              MODO API PROGRAMÁTICA CON COMPROMISO CIEGO
            </text>
            <rect x={170} y={210} width={660} height={376} rx={22} fill="rgba(0, 229, 255, 0.08)" stroke={COLORS.layerPhysical} strokeWidth={2.2} />
            <text x={500} y={272} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
              POST /v1/keys/derive
            </text>
            <text x={210} y={342} fontFamily={FONTS.mono} fontSize={20} fill={COLORS.textPrimary}>
              client_commitment_hex: &quot;64 chars...&quot;
            </text>
            <text x={210} y={398} fontFamily={FONTS.body} fontSize={23} fill={COLORS.textSecondary}>
              Hash ciego de 32 bytes calculado en cliente
            </text>
            <text x={210} y={454} fontFamily={FONTS.body} fontSize={23} fill={COLORS.textSecondary}>
              + POST /v1/forge/&#123;id&#125;/pick (máx. 64 capturas)
            </text>
            <text x={210} y={518} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerMatrix}>
              ✓ Oculta cursor real al operador TLS
            </text>

            <rect x={930} y={210} width={692} height={376} rx={22} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerMatrix} strokeWidth={2.2} />
            <text x={1276} y={272} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              SERVIDOR SIN ESTADO SECRETO
            </text>
            <text x={1276} y={356} textAnchor="middle" fontFamily={FONTS.body} fontSize={25} fontWeight={700} fill={COLORS.textPrimary}>
              Mezcla campo de onda + OsRng + compromiso ciego
            </text>
            <text x={1276} y={422} textAnchor="middle" fontFamily={FONTS.body} fontSize={25} fontWeight={700} fill={COLORS.layerCommerce}>
              Responde por TLS y borra buffers en microsegundos
            </text>
            <text x={1276} y={504} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fill={COLORS.layerPhysical}>
              0 escritura en SQLite WAL · 0 logs privados
            </text>
          </svg>
        )}

        {/* 4.3: ZeroizeOnDrop RAM clearing */}
        {id === 'ep3_s4_zeroize' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bZero.fadeIn }}>
            <rect x={110} y={84} width={1572} height={580} rx={30} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={W / 2} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
              BORRADO DETERMINISTA EN RAM · #[derive(Zeroize, ZeroizeOnDrop)]
            </text>
            {[
              { lbl: 'SecretBytes (xof_buf / master_seed)', state: '00 00 00 00 ... 00 00', c: COLORS.layerMatrix },
              { lbl: 'Scalar secp256k1 & chain_code (BIP-32 / SLIP-0010)', state: 'child_digest.zeroize()', c: COLORS.layerPhysical },
              { lbl: 'SQLite WAL Público (Buoy, Pulse, Reef, Kraken)', state: '0 llaves · 0 semillas · 0 GPS', c: COLORS.layerCommerce },
            ].map((row, i) => (
              <g key={row.lbl} transform={`translate(170, ${204 + i * 144})`}>
                <rect x={0} y={0} width={1452} height={116} rx={20} fill={`${row.c}12`} stroke={row.c} strokeWidth={2.2} />
                <text x={36} y={48} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={row.c}>
                  {row.lbl}
                </text>
                <text x={36} y={90} fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.textPrimary}>
                  {row.state}
                </text>
                <circle cx={1380} cy={58} r={18 + hb * 4} fill={row.c} opacity={0.25} />
                <text x={1380} y={66} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={row.c}>
                  ✓
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 4.4: Fail-Closed 503 ENTROPY_HALTED */}
        {id === 'ep3_s4_fail_closed' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bFail.fadeIn }}>
            <rect x={80} y={76} width={1632} height={600} rx={30} fill="rgba(18, 6, 12, 0.94)" stroke={COLORS.layerAlert} strokeWidth={3.5} />
            <text x={W / 2} y={136} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerAlert}>
              MÁQUINA DE SALUD FAIL-CLOSED · CERO DEGRADACIÓN SILENCIOSA
            </text>
            {[
              { s: 'Healthy', d1: 'Boyas frescas + OsRng OK', d2: 'Derivación normal activa', c: COLORS.layerMatrix, x: 140 },
              { s: 'Degraded', d1: 'Faltan sensores parciales', d2: 'Bloquea si require_healthy', c: COLORS.layerCommerce, x: 676 },
              { s: 'Halted (503)', d1: 'Timeout 120s o falla OsRng', d2: 'HTTP 503 ENTROPY_HALTED', c: COLORS.layerAlert, x: 1212 },
            ].map((st) => (
              <g key={st.s} transform={`translate(${st.x}, 200)`}>
                <rect x={0} y={0} width={440} height={360} rx={24} fill={`${st.c}14`} stroke={st.c} strokeWidth={3} />
                <text x={220} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={28} fontWeight={900} fill={st.c}>
                  {st.s}
                </text>
                <text x={220} y={204} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                  {st.d1}
                </text>
                <text x={220} y={248} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={st.c}>
                  {st.d2}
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
