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

export const Ep3Act1RustCrates: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[0];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bIntro = getBeatState(frame, 'ep3_s1_intro', TIMELINE.beats);
  const bCrates = getBeatState(frame, 'ep3_s1_five_crates', TIMELINE.beats);
  const bWasm = getBeatState(frame, 'ep3_s1_wasm_boundary', TIMELINE.beats);
  const bArch = getBeatState(frame, 'ep3_s1_architect_versions', TIMELINE.beats);
  const bEvo = getBeatState(frame, 'ep3_s1_version_evolution', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 03/04"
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
        {/* 1.1: Episode 3 Intro - Rust Core */}
        {id === 'ep3_s1_intro' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bIntro.fadeIn }}>
            <rect x={110} y={84} width={1572} height={592} rx={34} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <circle cx={W / 2} cy={320} r={148 + hb * 10} fill="rgba(0, 255, 157, 0.1)" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
            <text x={W / 2} y={310} textAnchor="middle" fontFamily={FONTS.display} fontSize={54} fontWeight={900} fill={COLORS.textPrimary}>
              RUST + WEBASSEMBLY
            </text>
            <text x={W / 2} y={366} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerMatrix}>
              NÚCLEO DETERMINISTA · CAPA 3
            </text>
            {[
              { k: 'ZERO GC', v: 'Latencia predecible a 1.0 Hz', x: 220, c: COLORS.layerPhysical },
              { k: 'MEMORY SAFE', v: 'Propiedad estricta + ZeroizeOnDrop', x: 676, c: COLORS.layerMatrix },
              { k: 'WASM READY', v: 'Ejecución idéntica en navegador', x: 1132, c: COLORS.layerCommerce },
            ].map((p) => (
              <g key={p.k} transform={`translate(${p.x}, 500)`}>
                <rect x={0} y={0} width={440} height={118} rx={18} fill={`${p.c}12`} stroke={p.c} strokeWidth={2.2} />
                <text x={220} y={46} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={p.c}>
                  {p.k}
                </text>
                <text x={220} y={88} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
                  {p.v}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 1.2: 5 Modular Rust Crates */}
        {id === 'ep3_s1_five_crates' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bCrates.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerMatrix}>
              ARQUITECTURA DEL WORKSPACE · 5 CRATES AISLADOS EN RUST
            </text>
            {[
              { name: 'digitalterrakey-domain', role: 'Tipos puros, Taxonomía, ArchitectVersion', env: 'Native + WASM', c: COLORS.layerPhysical, y: 140 },
              { name: 'digitalterrakey-crypto', role: 'TwoCharFragment, BLAKE3, SHA3, HKDF, Argon2id, Ed25519', env: 'Native + WASM', c: COLORS.layerMatrix, y: 254 },
              { name: 'digitalterrakey-wave', role: 'Reloj 1 Hz UTC, WaveFront Haversine, Quadkey u64', env: 'Native + WASM', c: COLORS.layerBioTeal, y: 368 },
              { name: 'digitalterrakey-ingestors', role: 'NOAA, Open-Meteo, USGS, AIS, GDELT, SSE, FaceCheck HMAC', env: 'Native Tokio + CB', c: COLORS.layerCommerce, y: 482 },
              { name: 'digitalterrakey-server', role: 'Axum REST + OpenAPI 3.1 + WS /v1/stream + SQLite WAL', env: 'Native Axum', c: COLORS.layerBio, y: 596 },
            ].map((cr) => (
              <g key={cr.name} transform={`translate(90, ${cr.y})`}>
                <rect x={0} y={0} width={1612} height={92} rx={18} fill="rgba(4, 18, 34, 0.94)" stroke={cr.c} strokeWidth={2.4} />
                <text x={30} y={55} fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={cr.c}>
                  {cr.name}
                </text>
                <text x={470} y={55} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                  {cr.role}
                </text>
                <rect x={1340} y={22} width={242} height={48} rx={12} fill={`${cr.c}16`} stroke={cr.c} strokeWidth={1.8} />
                <text x={1461} y={53} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fontWeight={900} fill={cr.c}>
                  {cr.env}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 1.3: Clean No-I/O -> WASM Boundary */}
        {id === 'ep3_s1_wasm_boundary' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bWasm.fadeIn }}>
            <rect x={80} y={84} width={760} height={580} rx={28} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerMatrix} strokeWidth={3} />
            <text x={460} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              NÚCLEO PURO (NO I/O · DETERMINISTA)
            </text>
            {['domain', 'crypto', 'wave'].map((c, i) => (
              <g key={c} transform={`translate(140, ${200 + i * 116})`}>
                <rect x={0} y={0} width={640} height={92} rx={18} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.2} />
                <text x={320} y={55} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.textPrimary}>
                  digitalterrakey-{c}
                </text>
              </g>
            ))}
            <text x={460} y={604} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.layerPhysical}>
              ✓ Cero red · Cero disco · CryptoRng inyectado
            </text>

            <line x1={848} y1={280} x2={960} y2={220} stroke={COLORS.layerPhysical} strokeWidth={4} />
            <line x1={848} y1={460} x2={960} y2={520} stroke={COLORS.layerCommerce} strokeWidth={4} />

            <rect x={966} y={116} width={746} height={240} rx={26} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.8} />
            <text x={1339} y={182} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerPhysical}>
              SERVIDOR NATIVO (x86_64 / ARM64)
            </text>
            <text x={1339} y={248} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fill={COLORS.textPrimary}>
              Faro Público 1.0 Hz + Tokio async + SQLite WAL
            </text>
            <text x={1339} y={302} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.layerMatrix}>
              cargo test --workspace (CI verde obligatorio)
            </text>

            <rect x={966} y={396} width={746} height={240} rx={26} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={2.8} />
            <text x={1339} y={462} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerCommerce}>
              NAVEGADOR WEB (wasm32-unknown-unknown)
            </text>
            <text x={1339} y={528} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fill={COLORS.textPrimary}>
              Forja local en Modo Sigilo con WebCrypto 32B
            </text>
            <text x={1339} y={582} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.layerMatrix}>
              cargo check --target wasm32-unknown-unknown
            </text>
          </svg>
        )}

        {/* 1.4: ArchitectVersionManifest & spec_sha256 */}
        {id === 'ep3_s1_architect_versions' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bArch.fadeIn }}>
            <rect x={110} y={80} width={1572} height={600} rx={30} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={142} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
              CONTRATO BINARIO INMUTABLE · ARCHITECT:V1.0.0
            </text>

            <rect x={170} y={196} width={1452} height={106} rx={18} fill="rgba(0, 229, 255, 0.1)" stroke={COLORS.layerPhysical} strokeWidth={2.2} />
            <text x={W / 2} y={240} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
              GET /.well-known/digitalterrakey.json
            </text>
            <text x={W / 2} y={280} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fill={COLORS.textPrimary}>
              spec_sha256 = sha256(ARCHITECT_V1_MANIFEST_BYTES)
            </text>

            {[
              { k: 'PREFIX', v: 'DIGITALTERRAKEY:ARCH:v1', x: 170 },
              { k: 'TWO-CHAR', v: '[0-9] + [a-f] determinista', x: 540 },
              { k: 'QUADKEY', v: 'Morton u64 (zoom 0..=30)', x: 910 },
              { k: 'CADENCE', v: '1.0 Hz UTC · 1,500 km/s', x: 1280 },
            ].map((item) => (
              <g key={item.k} transform={`translate(${item.x}, 356)`}>
                <rect x={0} y={0} width={342} height={176} rx={20} fill="rgba(255,255,255,0.03)" stroke={COLORS.layerMatrix} strokeWidth={2.2} />
                <text x={171} y={54} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerMatrix}>
                  {item.k}
                </text>
                <text x={171} y={114} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textPrimary}>
                  {item.v}
                </text>
              </g>
            ))}
            <text x={W / 2} y={610} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fill={COLORS.textSecondary}>
              Cada pulso y llave enlaza su spec_sha256 para auditoría criptográfica reproducible
            </text>
          </svg>
        )}

        {/* 1.5: 4 Architect Versions Coexisting */}
        {id === 'ep3_s1_version_evolution' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bEvo.fadeIn }}>
            <text x={W / 2} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              CUATRO GENERACIONES DEL ARQUITECTO SIN ROMPER HISTORIA
            </text>
            {[
              { ver: 'ARCHITECT:v1.0.0', name: 'Núcleo Ciberfísico', d1: 'Boyas · Faros · FaceCheck', d2: 'Onda 1 Hz + WASM', c: COLORS.layerPhysical, x: 86 },
              { ver: 'ARCHITECT:v2.0.0', name: 'La Superficie', d1: 'Mapa Mundial Vivo', d2: 'Forja 1 dígito/segundo', c: COLORS.layerMatrix, x: 516 },
              { ver: 'ARCHITECT:v3.0.0', name: 'Profundidades 3D', d1: 'Cables × Galaxias Web', d2: 'Raycaster Primera Persona', c: COLORS.layerBio, x: 946 },
              { ver: 'ARCHITECT:v4.0.0', name: 'Criptomoneda $DTK', d1: 'Consenso Merkle BLAKE3', d2: 'Anti-Sybil 0 PII · Pulse', c: COLORS.layerCommerce, x: 1376 },
            ].map((v) => (
              <g key={v.ver} transform={`translate(${v.x}, 146)`}>
                <rect x={0} y={0} width={348} height={512} rx={26} fill="rgba(4, 20, 36, 0.94)" stroke={v.c} strokeWidth={3} />
                <text x={174} y={64} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={v.c}>
                  {v.ver}
                </text>
                <text x={174} y={136} textAnchor="middle" fontFamily={FONTS.display} fontSize={28} fontWeight={900} fill={COLORS.textPrimary}>
                  {v.name}
                </text>
                <rect x={28} y={200} width={292} height={200} rx={18} fill={`${v.c}12`} stroke={`${v.c}55`} strokeWidth={1.8} />
                <text x={174} y={276} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fontWeight={700} fill={COLORS.textPrimary}>
                  {v.d1}
                </text>
                <text x={174} y={320} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fontWeight={700} fill={COLORS.textSecondary}>
                  {v.d2}
                </text>
                <text x={174} y={462} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fill={COLORS.layerMatrix}>
                  ✓ Compatible en SQLite &amp; API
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
