import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  getActiveBeatForScene,
  getBeatState,
  pulse1Hz,
} from '../../../components/BeatHelpers';
import { COLORS, FONTS, WIDE_ZONE } from '../../shared/Tokens16x9';
import { P4EspejoSvgGroup } from '../../../components/P4EspejoMark';
import { WidescreenAbyssBackground } from '../../shared/WidescreenAbyssBackground';
import { WidescreenChrome } from '../../shared/WidescreenChrome';
import { WidescreenFooterCard } from '../../shared/WidescreenFooterCard';
import { TIMELINE } from '../timeline.generated';

const W = WIDE_ZONE.contentWidth;
const H = WIDE_ZONE.stageHeight;
const ACT_LABELS = ['ACTO 1 · MATRIX 3D', 'ACTO 2 · 1RA PERSONA', 'ACTO 3 · MERCADITOS', 'ACTO 4 · DAAS & $DTK', 'ACTO 5 · APACHE & CIERRE'];

export const Ep4Act5OpenSourceFinale: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[4];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bOss = getBeatState(frame, 'ep4_s5_opensource', TIMELINE.beats);
  const bStack = getBeatState(frame, 'ep4_s5_four_layers_stack', TIMELINE.beats);
  const bExplore = getBeatState(frame, 'ep4_s5_call_to_explore', TIMELINE.beats);
  const bFinale = getBeatState(frame, 'ep4_s5_grand_finale', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 04/04"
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
        {/* 5.1: Apache-2.0 Open Source & Exclusive CODEOWNERS Control */}
        {id === 'ep4_s5_opensource' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bOss.fadeIn }}>
            <rect x={90} y={84} width={1612} height={580} rx={30} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={146} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
              OPEN SOURCE EN GITHUB · APACHE-2.0 + SOBERANÍA DEL CREADOR
            </text>
            {[
              { k: 'LICENCIA APACHE-2.0', v1: 'Concesión de patentes y', v2: 'protección de marca', c: COLORS.layerPhysical, x: 150 },
              { k: 'CI EN CADA PULL REQUEST', v1: 'cargo test · clippy', v2: 'compilación wasm32', c: COLORS.layerMatrix, x: 676 },
              { k: 'CONTROL CODEOWNERS', v1: 'Rama main protegida', v2: 'aprobación del creador', c: COLORS.layerCommerce, x: 1202 },
            ].map((p) => (
              <g key={p.k} transform={`translate(${p.x}, 212)`}>
                <rect x={0} y={0} width={440} height={360} rx={24} fill={`${p.c}12`} stroke={p.c} strokeWidth={2.5} />
                <text x={220} y={68} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={p.c}>
                  {p.k}
                </text>
                <text x={220} y={180} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fontWeight={700} fill={COLORS.textPrimary}>
                  {p.v1}
                </text>
                <text x={220} y={222} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fontWeight={700} fill={COLORS.textSecondary}>
                  {p.v2}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 5.2: All 4 Synchronized Layers Stack */}
        {id === 'ep4_s5_four_layers_stack' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bStack.fadeIn }}>
            <text x={W / 2} y={80} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
              ARQUITECTURA MAESTRA COMPLETA SINCRONIZADA A 1.0 Hz
            </text>
            {[
              { tag: 'CAPA 4 · MUNDOS Y ECONOMÍA $DTK', desc: 'La Superficie v2 · Matrix 3D v3 · POV Pez/Humano/Ave · Mercaditos · 6 Encuestas · DaaS', c: COLORS.layerCommerce, y: 124 },
              { tag: 'CAPA 3 · EL ARQUITECTO (RUST + WASM)', desc: '5 Crates · Onda Haversine 1,500 km/s · Quadkey z=30 · ZeroizeOnDrop · Merkle BLAKE3', c: COLORS.layerMatrix, y: 268 },
              { tag: 'CAPA 2 · MAREA VIVA Y SIMBIONTES', desc: 'GDELT · Wikimedia SSE · Webhooks Auto-Enlazados · Uber/DiDi · 2-Char · Ping & Krakens', c: COLORS.layerBioTeal, y: 412 },
              { tag: 'CAPA 1 · RAÍCES FÍSICAS Y PULSO HUMANO', desc: 'Boyas NOAA/USGS · Faros UN/LOCODE · Peces FaceCheck 0 PII · DigitalPulseStream', c: COLORS.layerPhysical, y: 556 },
            ].map((layer) => (
              <g key={layer.tag} transform={`translate(110, ${layer.y})`}>
                <rect x={0} y={0} width={1572} height={116} rx={20} fill={`${layer.c}14`} stroke={layer.c} strokeWidth={2.8} />
                <text x={36} y={46} fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={layer.c}>
                  {layer.tag}
                </text>
                <text x={36} y={88} fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.textPrimary}>
                  {layer.desc}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 5.3: Call to Explore digitalterrakey.com */}
        {id === 'ep4_s5_call_to_explore' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bExplore.fadeIn }}>
            <rect x={140} y={96} width={1512} height={560} rx={36} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={3} />
            <text x={W / 2} y={190} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} letterSpacing={3} fill={COLORS.layerMatrix}>
              ECOSISTEMA LISTO PARA CONSTRUIR Y EXPLORAR
            </text>
            <text x={W / 2} y={292} textAnchor="middle" fontFamily={FONTS.display} fontSize={72} fontWeight={900} fill={COLORS.textPrimary}>
              digitalterrakey.com
            </text>
            {[
              { lbl: 'Científicos & Biólogos', v1: 'Telemetría NOAA/AIS', v2: '+ PulseStream 0 PII', x: 200, c: COLORS.layerPhysical },
              { lbl: 'Criptógrafos & Devs', v1: 'Crates Rust Apache-2.0', v2: '+ OpenAPI + WASM', x: 700, c: COLORS.layerMatrix },
              { lbl: 'Comercios & Marcas', v1: 'Mercaditos + Webhooks', v2: '+ Economía $DTK', x: 1200, c: COLORS.layerCommerce },
            ].map((c) => (
              <g key={c.lbl} transform={`translate(${c.x}, 380)`}>
                <rect x={0} y={0} width={392} height={180} rx={22} fill={`${c.c}12`} stroke={c.c} strokeWidth={2.5} />
                <text x={196} y={60} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={c.c}>
                  {c.lbl}
                </text>
                <text x={196} y={108} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fontWeight={700} fill={COLORS.textPrimary}>
                  {c.v1}
                </text>
                <text x={196} y={144} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                  {c.v2}
                </text>
              </g>
            ))}
          </svg>
        )}

        {/* 5.4: Grand Series Finale — EARTH <-> HEART */}
        {id === 'ep4_s5_grand_finale' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bFinale.fadeIn }}>
            <circle cx={W / 2} cy={320} r={296 + hb * 16} fill="rgba(0, 229, 255, 0.05)" stroke="rgba(0, 229, 255, 0.35)" strokeWidth={2.5} />
            <circle cx={W / 2} cy={320} r={246 + hb * 10} fill="rgba(0, 255, 157, 0.05)" stroke="rgba(0, 255, 157, 0.35)" strokeWidth={2.5} />
            <P4EspejoSvgGroup x={W / 2} y={138} size={140 + hb * 12} eyeColor={COLORS.layerMatrix} />
            <text x={W / 2} y={248} textAnchor="middle" fontFamily={FONTS.mono} fontSize={28} fontWeight={900} letterSpacing={4} fill={COLORS.layerMatrix}>
              EARTH ↔ HEART · 1.0 Hz
            </text>
            <text x={W / 2} y={356} textAnchor="middle" fontFamily={FONTS.display} fontSize={92} fontWeight={900} fill={COLORS.textPrimary}>
              Digital<tspan fill={COLORS.layerPhysical}>Terra</tspan><tspan fill={COLORS.layerMatrix}>Key</tspan>
            </text>
            <text x={W / 2} y={432} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.layerCommerce}>
              $DTK · digitalterrakey.com · ARCHITECT:v1.0.0–v4.0.0
            </text>
            <text x={W / 2} y={616} textAnchor="middle" fontFamily={FONTS.body} fontSize={26} fontWeight={700} fill={COLORS.textSecondary}>
              Miniserie Documental Completa · 4 Episodios × 9:00 = 36 Minutos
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
