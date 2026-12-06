import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  clamp01,
  easeOutBack,
  easeOutCubic,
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
const ACT_LABELS = ['ACTO 1 · PRÓLOGO', 'ACTO 2 · BOYAS', 'ACTO 3 · FAROS', 'ACTO 4 · PECES & PULSO', 'ACTO 5 · ECONOMÍA $DTK'];

export const Ep1Act5EconomyBridge: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[4];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bProbes = getBeatState(frame, 'ep1_s5_player_probes', TIMELINE.beats);
  const bEcon = getBeatState(frame, 'ep1_s5_real_economy_in', TIMELINE.beats);
  const bDtk = getBeatState(frame, 'ep1_s5_dtk_currency', TIMELINE.beats);
  const bBridge = getBeatState(frame, 'ep1_s5_ep2_bridge', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 01/04"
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
        {/* 5.1: Player Probes (Anonymous vs FaceCheck Verified) + Ed25519 Place Beacons */}
        {id === 'ep1_s5_player_probes' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bProbes.fadeIn }}>
            {(() => {
              const sweep = (frame * 5.0) % 360;
              return (
                <>
                  {/* Left: Two Identity Modes */}
                  <rect x={68} y={64} width={680} height={656} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                  <text x={408} y={120} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
                    MODOS DE JUGADOR SONDEADOR
                  </text>

                  <rect x={108} y={160} width={600} height={224} rx={20} fill="rgba(255,255,255,0.03)" stroke={COLORS.textSecondary} strokeWidth={2} />
                  <text x={140} y={210} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.textSecondary}>
                    1. ANONYMOUS_DIGITAL
                  </text>
                  <text x={140} y={258} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                    • Navega y sondea comercios sin cuenta FaceCheck
                  </text>
                  <text x={140} y={298} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
                    • Aporta entropía PlayerProbe · sin certeza biométrica única
                  </text>
                  <text x={140} y={346} fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerMatrix}>
                    ✓ 0 historial GPS privado guardado
                  </text>

                  <rect x={108} y={420} width={600} height={252} rx={20} fill="rgba(0, 255, 157, 0.10)" stroke={COLORS.layerMatrix} strokeWidth={2.8} />
                  <text x={140} y={470} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerMatrix}>
                    2. FACECHECK_KYC_VERIFIED
                  </text>
                  <text x={140} y={518} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                    • Resuelto vía fish_id pseudonimizado (cero PII)
                  </text>
                  <text x={140} y={558} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                    • Sondeos de alta confianza · Detecta nichos physical_only
                  </text>
                  <text x={140} y={612} fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.layerCommerce}>
                    ★ Elegible para recompensas en $DTK
                  </text>

                  {/* Right: Live Local Business Stamping Radar */}
                  <rect x={792} y={64} width={932} height={656} rx={26} fill="rgba(3, 18, 34, 0.92)" stroke={COLORS.layerMatrix} strokeWidth={2.8} />
                  <text x={1258} y={120} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
                    POST /v1/probe/scan → SIGNED PLACE BEACON
                  </text>

                  <g transform="translate(1258, 412)">
                    {[95, 185, 270].map((r) => (
                      <circle key={r} cx={0} cy={0} r={r} fill="none" stroke={`${COLORS.layerMatrix}38`} strokeWidth={2} />
                    ))}
                    <g transform={`rotate(${sweep})`}>
                      <path d="M 0 0 L 270 0 A 270 270 0 0 1 234 135 Z" fill="rgba(0, 255, 157, 0.18)" />
                      <line x1={0} y1={0} x2={270} y2={0} stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                    </g>
                    <circle cx={0} cy={0} r={14} fill={COLORS.layerPhysical} stroke="#FFF" strokeWidth={3} />

                    {[
                      { name: 'CAFÉ PUERTO', x: -190, y: -130, sig: 'Ed25519 #a4f9' },
                      { name: 'TALLER MARINO', x: 185, y: -120, sig: 'Ed25519 #7c2e' },
                      { name: 'MERCADO SOL', x: -175, y: 145, sig: 'Ed25519 #0d8b' },
                      { name: 'FONDITA MAR', x: 190, y: 135, sig: 'physical_only!' },
                    ].map((b, i) => (
                      <g key={b.name} transform={`translate(${b.x}, ${b.y})`}>
                        <circle cx={0} cy={0} r={10} fill={i === 3 ? COLORS.layerCommerce : COLORS.layerMatrix} />
                        <rect x={-110} y={-68} width={220} height={54} rx={12} fill="rgba(4, 20, 36, 0.95)" stroke={i === 3 ? COLORS.layerCommerce : COLORS.layerMatrix} strokeWidth={2} />
                        <text x={0} y={-44} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fontWeight={900} fill={COLORS.textPrimary}>
                          {b.name}
                        </text>
                        <text x={0} y={-23} textAnchor="middle" fontFamily={FONTS.mono} fontSize={14} fontWeight={800} fill={i === 3 ? COLORS.layerCommerce : COLORS.layerMatrix}>
                          {b.sig}
                        </text>
                      </g>
                    ))}
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 5.2: How the Real Economy Enters & Embeds Into the System */}
        {id === 'ep1_s5_real_economy_in' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bEcon.fadeIn }}>
            {(() => {
              const p = bEcon.progress;
              const inputs = [
                { icon: '🚢', title: 'PUERTOS Y ADUANAS', desc: 'Atraques AIS y manifiestos en Faros UN/LOCODE', c: COLORS.layerPhysical, y: 120 },
                { icon: '🏪', title: 'TIENDAS DE BARRIO', desc: 'Locales físicos mapeados + radar physical_only', c: COLORS.layerMatrix, y: 266 },
                { icon: '🛒', title: 'MERCADITOS DIGITALES', desc: 'Emprendedores saliendo de estados de WhatsApp', c: COLORS.layerCommerce, y: 412 },
                { icon: '🏷️', title: 'MARCAS Y ANUNCIOS', desc: 'Streams comerciales + ubicación virtual (lat, lon)', c: COLORS.layerBio, y: 558 },
              ];
              const coreIn = easeOutCubic(clamp01((p - 0.25) / 0.3));

              return (
                <>
                  <text x={W / 2} y={70} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2.2} fill={COLORS.layerCommerce}>
                    LA ECONOMÍA REAL ENTRA Y SE INCRUSTA EN DIGITALTERRAKEY
                  </text>

                  {/* Left Real Economy Pillars Flowing into Core */}
                  {inputs.map((inp, i) => {
                    const enter = easeOutCubic(clamp01((p - i * 0.1) / 0.22));
                    const flowT = ((frame * 0.025 + i * 0.22) % 1);
                    const dotX = 680 + flowT * 310;
                    const dotY = inp.y + 56 + (400 - (inp.y + 56)) * flowT;
                    return (
                      <g key={inp.title} opacity={enter}>
                        <rect x={68} y={inp.y} width={612} height={114} rx={20} fill="rgba(4, 18, 34, 0.94)" stroke={inp.c} strokeWidth={2.5} />
                        <text x={102} y={inp.y + 68} fontSize={40}>
                          {inp.icon}
                        </text>
                        <text x={166} y={inp.y + 48} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={inp.c}>
                          {inp.title}
                        </text>
                        <text x={166} y={inp.y + 84} fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
                          {inp.desc}
                        </text>

                        <path d={`M 680 ${inp.y + 57} Q 840 ${inp.y + 57} 990 400`} fill="none" stroke={inp.c} strokeWidth={3} opacity={0.55} />
                        <circle cx={dotX} cy={dotY} r={8} fill={inp.c} />
                      </g>
                    );
                  })}

                  {/* Right Embedded Economic Core */}
                  <g opacity={coreIn}>
                    <rect x={990} y={136} width={734} height={528} rx={28} fill="rgba(255, 184, 0, 0.12)" stroke={COLORS.layerCommerce} strokeWidth={3.5} />
                    <text x={1357} y={208} textAnchor="middle" fontFamily={FONTS.mono} fontSize={25} fontWeight={900} fill={COLORS.layerCommerce}>
                      MOTOR ECONÓMICO INCRUSTADO
                    </text>

                    {[
                      { k: 'NO ES UN AÑADIDO EXTERNO', d: 'Cada nodo del mapa y cada arrecife ya tiene actividad comercial real', c: COLORS.textPrimary },
                      { k: 'ANCLADO AL MUNDO FÍSICO', d: 'Las transacciones nacen en calles, puertos, comercios y mareas vivas', c: COLORS.layerPhysical },
                      { k: 'VERIFICABLE SIN INTERMEDIARIOS', d: 'Cada intercambio se sella sobre pulsos firmados a 1.0 Hz', c: COLORS.layerMatrix },
                    ].map((row, idx) => (
                      <g key={row.k}>
                        <rect x={1034} y={248 + idx * 124} width={646} height={102} rx={18} fill="rgba(4, 18, 34, 0.94)" stroke={`${COLORS.layerCommerce}66`} strokeWidth={2} />
                        <text x={1064} y={290 + idx * 124} fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.layerCommerce}>
                          ▸ {row.k}
                        </text>
                        <text x={1064} y={326 + idx * 124} fontFamily={FONTS.body} fontSize={20} fill={row.c}>
                          {row.d}
                        </text>
                      </g>
                    ))}
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 5.3: $DTK as the Native Currency of Exchange */}
        {id === 'ep1_s5_dtk_currency' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bDtk.fadeIn }}>
            {(() => {
              const p = bDtk.progress;
              const cx = W / 2;
              const cy = 386;
              const spokes = [
                { t: 'COMPRAS EN MERCADITOS', v: '12.5 $DTK', angle: -Math.PI * 0.80, c: COLORS.layerCommerce },
                { t: 'ANUNCIOS EN (LAT, LON)', v: '4.0 $DTK', angle: -Math.PI * 0.20, c: COLORS.layerPhysical },
                { t: 'STREAMS DE MARCAS & API', v: '250 $DTK', angle: Math.PI * 0.0, c: COLORS.layerMatrix },
                { t: 'RECOMPENSAS SONDEADOR', v: '+2.5 $DTK', angle: Math.PI * 0.22, c: COLORS.layerBioTeal },
                { t: 'CONSULTAS DAAS & CALOR', v: '95 $DTK', angle: Math.PI * 0.80, c: COLORS.layerPhysical },
                { t: 'HERENCIA PULSESTREAM', v: 'ON-CHAIN $DTK', angle: Math.PI * 1.0, c: COLORS.layerBio },
              ];

              return (
                <>
                  <text x={cx} y={70} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} letterSpacing={2.2} fill={COLORS.layerCommerce}>
                    MONEDA DE CAMBIO NATIVA DEL ECOSISTEMA · $DTK
                  </text>

                  {[220, 360].map((r) => (
                    <ellipse key={r} cx={cx} cy={cy} rx={r * 1.65} ry={r * 0.86} fill="none" stroke={`${COLORS.layerCommerce}24`} strokeWidth={2} strokeDasharray="8 10" />
                  ))}

                  {/* 6 Circular Settlement Spokes */}
                  {spokes.map((s, idx) => {
                    const enter = easeOutBack(clamp01((p - idx * 0.1) / 0.22));
                    const rx = 560;
                    const ry = 236;
                    const sx = cx + Math.cos(s.angle) * rx;
                    const sy = cy + Math.sin(s.angle) * ry;
                    const pulseT = ((frame * 0.03 + idx * 0.16) % 1);
                    const px = cx + (sx - cx) * pulseT;
                    const py = cy + (sy - cy) * pulseT;

                    return (
                      <g key={s.t} opacity={clamp01(enter)}>
                        <line x1={cx} y1={cy} x2={sx} y2={sy} stroke={s.c} strokeWidth={2.8} opacity={0.55} />
                        <circle cx={px} cy={py} r={7} fill={s.c} />
                        <rect x={sx - 188} y={sy - 54} width={376} height={108} rx={20} fill="rgba(4, 18, 34, 0.96)" stroke={s.c} strokeWidth={2.8} />
                        <text x={sx} y={sy - 10} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={s.c}>
                          {s.t}
                        </text>
                        <text x={sx} y={sy + 28} textAnchor="middle" fontFamily={FONTS.mono} fontSize={26} fontWeight={900} fill={COLORS.textPrimary}>
                          {s.v}
                        </text>
                      </g>
                    );
                  })}

                  {/* Central $DTK Sovereign Mint/Settlement Hub */}
                  <g transform={`translate(${cx}, ${cy}) scale(${0.95 + hb * 0.07})`}>
                    <circle cx={0} cy={0} r={136} fill="rgba(255, 184, 0, 0.16)" stroke={COLORS.layerCommerce} strokeWidth={5} />
                    <circle cx={0} cy={0} r={108} fill="rgba(4, 18, 34, 0.98)" stroke={COLORS.layerMatrix} strokeWidth={3} strokeDasharray="10 6" />
                    <text x={0} y={14} textAnchor="middle" fontFamily={FONTS.display} fontSize={62} fontWeight={900} fill={COLORS.layerCommerce}>
                      $DTK
                    </text>
                    <text x={0} y={54} textAnchor="middle" fontFamily={FONTS.mono} fontSize={16} fontWeight={800} fill={COLORS.layerMatrix}>
                      MERKLE · ED25519
                    </text>
                  </g>

                  <text x={cx} y={718} textAnchor="middle" fontFamily={FONTS.display} fontSize={26} fontWeight={800} fill={COLORS.textPrimary}>
                    Toda la economía real del sistema circula y se liquida en nuestra criptomoneda digital $DTK
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 5.4: Episode 1 Closing & Bridge to Episode 2 */}
        {id === 'ep1_s5_ep2_bridge' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bBridge.fadeIn }}>
            {(() => {
              const cx = W / 2;
              return (
                <>
                  {/* Left Summary: Episode 1 Complete */}
                  <rect x={68} y={96} width={788} height={580} rx={28} fill="rgba(0, 229, 255, 0.09)" stroke={COLORS.layerPhysical} strokeWidth={3} />
                  <text x={462} y={162} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
                    ✓ EPISODIO 1 COMPLETADO
                  </text>
                  <text x={462} y={222} textAnchor="middle" fontFamily={FONTS.display} fontSize={40} fontWeight={900} fill={COLORS.textPrimary}>
                    El Corazón de la Tierra
                  </text>
                  {[
                    '✓ Las Boyas físicas (NOAA · Open-Meteo · USGS)',
                    '✓ Faros portuarios UN/LOCODE · AIS · Aduanas 0 PII',
                    '✓ Peces FaceCheck · Absorción Master > Edad',
                    '✓ DigitalPulseStream · Vida y fin verificable',
                    '✓ Economía real incrustada con moneda $DTK',
                  ].map((item, idx) => (
                    <text key={item} x={116} y={308 + idx * 66} fontFamily={FONTS.body} fontSize={24} fontWeight={600} fill={COLORS.textPrimary}>
                      {item}
                    </text>
                  ))}

                  {/* Center Pulse Arrow */}
                  <circle cx={896} cy={386} r={34 + hb * 10} fill="rgba(0, 255, 157, 0.22)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                  <text x={896} y={396} textAnchor="middle" fontFamily={FONTS.mono} fontSize={30} fontWeight={900} fill={COLORS.layerMatrix}>
                    →
                  </text>

                  {/* Right Preview: Episode 2 */}
                  <rect x={936} y={96} width={788} height={580} rx={28} fill="rgba(0, 255, 157, 0.10)" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                  <text x={1330} y={162} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
                    PRÓXIMO · EPISODIO 2 / 4
                  </text>
                  <text x={1330} y={222} textAnchor="middle" fontFamily={FONTS.display} fontSize={40} fontWeight={900} fill={COLORS.textPrimary}>
                    La Marea y los Simbiontes
                  </text>
                  {[
                    '▸ Marea Digital viva (GDELT, Wikimedia SSE, RSS)',
                    '▸ Webhooks y GET/POST verificados auto-enlazados',
                    '▸ Especies y simbiontes (Uber · DiDi · Coca-Cola)',
                    '▸ Regla de 2 caracteres (96.87% irreversible)',
                    '▸ Sondas Ping + Honeypots y Simulador Kraken',
                  ].map((item, idx) => (
                    <text key={item} x={984} y={308 + idx * 66} fontFamily={FONTS.body} fontSize={24} fontWeight={600} fill={COLORS.layerBioTeal}>
                      {item}
                    </text>
                  ))}

                  <text x={cx} y={736} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} letterSpacing={3} fill={COLORS.layerCommerce}>
                    DIGITALTERRAKEY · EARTH ↔ HEART · 1.0 Hz · $DTK
                  </text>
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
