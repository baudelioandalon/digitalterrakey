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

export const Ep3Act5DualOutputBridge: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[4];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bPulse = getBeatState(frame, 'ep3_s5_canonical_pulse', TIMELINE.beats);
  const bMerkle = getBeatState(frame, 'ep3_s5_merkle_proof', TIMELINE.beats);
  const bWallets = getBeatState(frame, 'ep3_s5_wallets_out', TIMELINE.beats);
  const bAudit = getBeatState(frame, 'ep3_s5_zero_retention_tests', TIMELINE.beats);
  const bBridge = getBeatState(frame, 'ep3_s5_ep4_bridge', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 03/04"
        architectVersion={TIMELINE.architectVersion}
        totalLabel="09:00"
        actLabels={ACT_LABELS}
        sceneIndex={4}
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
        {/* 5.1: Canonical PublicPulse + Ed25519 */}
        {id === 'ep3_s5_canonical_pulse' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bPulse.fadeIn }}>
            <rect x={90} y={84} width={1612} height={580} rx={30} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerBio} strokeWidth={3} />
            <text x={W / 2} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerBio}>
              SALIDA A · FARO PÚBLICO VERIFICABLE (PUBLICPULSE A 1.0 Hz)
            </text>

            {[
              { f: 'u16 version + architect_version + spec_sha256', x: 160, y: 204 },
              { f: 'i64 tick_unix_sec + prev_pulse_hash (32 B)', x: 160, y: 314 },
              { f: 'buoys_merkle_root (32 B BLAKE3) + tide_batch_hash (32 B)', x: 160, y: 424 },
            ].map((row) => (
              <g key={row.f}>
                <rect x={row.x} y={row.y} width={960} height={84} rx={16} fill="rgba(0, 229, 255, 0.08)" stroke={COLORS.layerPhysical} strokeWidth={2} />
                <text x={row.x + 28} y={row.y + 50} fontFamily={FONTS.mono} fontSize={21} fontWeight={800} fill={COLORS.textPrimary}>
                  {row.f}
                </text>
              </g>
            ))}

            <line x1={1130} y1={356} x2={1224} y2={356} stroke={COLORS.layerBio} strokeWidth={5} />
            <rect x={1232} y={204} width={400} height={304} rx={24} fill="rgba(168, 85, 247, 0.14)" stroke={COLORS.layerBio} strokeWidth={3} />
            <text x={1432} y={280} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerBio}>
              FIRMA ED25519
            </text>
            <text x={1432} y={356} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.textPrimary}>
              pulse_hash
            </text>
            <text x={1432} y={428} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.layerMatrix}>
              Encadenado · Auditable on-chain
            </text>
          </svg>
        )}

        {/* 5.2: BuoyMerkleTree BLAKE3 Proof */}
        {id === 'ep3_s5_merkle_proof' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bMerkle.fadeIn }}>
            <rect x={80} y={64} width={1632} height={636} rx={30} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.8} />
            <text x={W / 2} y={120} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
              BUOY_MERKLE_TREE · GET /v1/beacon/&#123;tick&#125;/proof/&#123;buoy_id&#125;
            </text>

            {/* Tree levels */}
            <rect x={686} y={162} width={420} height={74} rx={16} fill="rgba(255, 184, 0, 0.16)" stroke={COLORS.layerCommerce} strokeWidth={3} />
            <text x={W / 2} y={208} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
              buoys_merkle_root (BLAKE3)
            </text>

            <line x1={896} y1={236} x2={540} y2={316} stroke={COLORS.layerMatrix} strokeWidth={3} />
            <line x1={896} y1={236} x2={1252} y2={316} stroke={COLORS.textMuted} strokeWidth={2.5} strokeDasharray="6 6" />

            <rect x={360} y={316} width={360} height={66} rx={14} fill="rgba(0, 255, 157, 0.14)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
            <text x={540} y={356} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={COLORS.layerMatrix}>
              MERKLE_NODE Left
            </text>

            <rect x={1072} y={316} width={360} height={66} rx={14} fill="rgba(255,255,255,0.04)" stroke={COLORS.textMuted} strokeWidth={2} />
            <text x={1252} y={356} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.textSecondary}>
              sibling_hex (Right)
            </text>

            {[
              { id: 'NDBC-41009', x: 180, hl: true },
              { id: 'NDBC-42001', x: 540, hl: false },
              { id: 'NDBC-46026', x: 960, hl: false },
              { id: 'USGS-GLOBAL', x: 1320, hl: false },
            ].map((leaf) => (
              <g key={leaf.id} transform={`translate(${leaf.x}, 484)`}>
                <rect x={0} y={0} width={280} height={84} rx={16} fill={leaf.hl ? 'rgba(0, 255, 157, 0.18)' : 'rgba(255,255,255,0.04)'} stroke={leaf.hl ? COLORS.layerMatrix : COLORS.layerPhysical} strokeWidth={leaf.hl ? 3 : 1.8} />
                <text x={140} y={36} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={leaf.hl ? COLORS.layerMatrix : COLORS.textPrimary}>
                  {leaf.id}
                </text>
                <text x={140} y={66} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fill={COLORS.textSecondary}>
                  BUOY_LEAF (ordenada)
                </text>
              </g>
            ))}
            <line x1={540} y1={382} x2={320} y2={484} stroke={COLORS.layerMatrix} strokeWidth={3} />
            <line x1={540} y1={382} x2={680} y2={484} stroke={COLORS.textMuted} strokeWidth={2} strokeDasharray="6 6" />
          </svg>
        )}

        {/* 5.3: 6 Isolated KeyFormats */}
        {id === 'ep3_s5_wallets_out' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bWallets.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              SALIDA B · 6 FORMATOS CRIPTOGRÁFICOS CON ETIQUETAS HKDF AISLADAS
            </text>
            {[
              { name: 'raw_seed', d1: 'Semilla 128..512 bits', d2: 'Hex / Base64url', c: COLORS.layerPhysical, x: 96, y: 150 },
              { name: 'bip39', d1: 'Frase mnemónica BIP-39', d2: '12 o 24 palabras', c: COLORS.layerCommerce, x: 636, y: 150 },
              { name: 'ed25519 (SLIP-0010)', d1: "Rutas m/44'/501'/0'", d2: 'Firmas nativas $DTK', c: COLORS.layerMatrix, x: 1176, y: 150 },
              { name: 'secp256k1 (BIP-32)', d1: 'Curva elíptica Bitcoin / EVM', d2: "m/44'/60'/0'", c: COLORS.layerCommerce, x: 96, y: 416 },
              { name: 'x25519', d1: 'Intercambio de llaves', d2: 'Diffie-Hellman', c: COLORS.layerBio, x: 636, y: 416 },
              { name: 'symmetric_aead', d1: 'Clave simétrica 256 bits', d2: 'AES-256-GCM / ChaCha20', c: COLORS.layerBioTeal, x: 1176, y: 416 },
            ].map((kf) => (
              <g key={kf.name} transform={`translate(${kf.x}, ${kf.y})`}>
                <rect x={0} y={0} width={520} height={224} rx={24} fill="rgba(4, 20, 36, 0.94)" stroke={kf.c} strokeWidth={2.6} />
                <text x={260} y={66} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={kf.c}>
                  {kf.name}
                </text>
                <text x={260} y={128} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textPrimary}>
                  {kf.d1}
                </text>
                <text x={260} y={166} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.textSecondary}>
                  {kf.d2}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 5.4: Automated Tests & Zero-Retention Audit */}
        {id === 'ep3_s5_zero_retention_tests' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bAudit.fadeIn }}>
            <rect x={110} y={84} width={1572} height={580} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={W / 2} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
              AUDITORÍA AUTOMÁTICA EN CARGO TEST &amp; CI WORKFLOW
            </text>
            {[
              { file: 'statistical.rs', title: 'Uniformidad & Equidistribución', desc: 'Verifica distribución uniforme sin sesgo de fragmentos 2-char y BLAKE3', c: COLORS.layerPhysical },
              { file: 'api_integration.rs', title: 'Integración Completa REST + WS + FaceCheck', desc: 'Valida pulsos 1 Hz, faros AIS, probes Ed25519 y tiers kyc_id_verified', c: COLORS.layerCommerce },
              { file: 'zero_retention_audit.rs', title: 'Auditoría Estricta de Retención Cero', desc: 'Inspecciona SQLite y memoria tras forja comprobando 0 semillas guardadas', c: COLORS.layerMatrix },
            ].map((t, i) => (
              <g key={t.file} transform={`translate(170, ${204 + i * 144})`}>
                <rect x={0} y={0} width={1452} height={116} rx={20} fill={`${t.c}12`} stroke={t.c} strokeWidth={2.4} />
                <text x={34} y={48} fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={t.c}>
                  ✓ PASS · {t.file} — {t.title}
                </text>
                <text x={34} y={88} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                  {t.desc}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 5.5: Bridge to Episode 4 */}
        {id === 'ep3_s5_ep4_bridge' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bBridge.fadeIn }}>
            <rect x={140} y={96} width={1512} height={560} rx={36} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={3.5} />
            <text x={W / 2} y={190} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} letterSpacing={3} fill={COLORS.layerCommerce}>
              GRAN FINAL · EPISODIO 4 DE 4
            </text>
            <text x={W / 2} y={290} textAnchor="middle" fontFamily={FONTS.display} fontSize={62} fontWeight={900} fill={COLORS.textPrimary}>
              Los Mundos Vivos y $DTK
            </text>
            <text x={W / 2} y={372} textAnchor="middle" fontFamily={FONTS.body} fontSize={27} fill={COLORS.textSecondary}>
              La Superficie v2.0 · Profundidades Matrix 3D · Primera Persona (🐟 🚶 🦅) · Mercaditos &amp; Encuestas
            </text>

            <rect x={346} y={448} width={1100} height={116} rx={24} fill="rgba(255, 184, 0, 0.12)" stroke={COLORS.layerCommerce} strokeWidth={3} />
            <text x={W / 2} y={502} textAnchor="middle" fontFamily={FONTS.mono} fontSize={25} fontWeight={900} fill={COLORS.layerCommerce}>
              digitalterrakey.com · ECONOMÍA CIRCULAR $DTK
            </text>
            <text x={W / 2} y={540} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerPhysical}>
              Apache-2.0 Open Source · 6 Distribuciones Estadísticas · Herencia DigitalPulseStream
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
