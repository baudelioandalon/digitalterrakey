import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  clamp01,
  easeInOutCubic,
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

export const Ep1Act3Lighthouses: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[2];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bUn = getBeatState(frame, 'ep1_s3_unlocode', TIMELINE.beats);
  const bAis = getBeatState(frame, 'ep1_s3_ais_live', TIMELINE.beats);
  const bCus = getBeatState(frame, 'ep1_s3_customs_hash', TIMELINE.beats);
  const bWave = getBeatState(frame, 'ep1_s3_lighthouse_wave', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 01/04"
        architectVersion={TIMELINE.architectVersion}
        totalLabel="09:00"
        actLabels={ACT_LABELS}
        sceneIndex={2}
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
        {/* 3.1: 6 Real UN/LOCODE Lighthouses Map */}
        {id === 'ep1_s3_unlocode' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bUn.fadeIn }}>
            {(() => {
              const ports = [
                { code: 'USLAX', city: 'Los Ángeles', auth: 'CBP', x: 240, y: 240 },
                { code: 'MXZLO', city: 'Manzanillo', auth: 'ANAM / VUCEM', x: 280, y: 495 },
                { code: 'MXVER', city: 'Veracruz', auth: 'ANAM / VUCEM', x: 650, y: 495 },
                { code: 'NLRTM', city: 'Róterdam', auth: 'EU-Customs', x: 960, y: 290 },
                { code: 'FIHEL', city: 'Helsinki', auth: 'Tulli + AIS', x: 1320, y: 210 },
                { code: 'SGSIN', city: 'Singapur', auth: 'SG Customs', x: 1470, y: 510 },
              ];
              return (
                <>
                  <rect x={68} y={56} width={1656} height={664} rx={28} fill="rgba(3, 18, 34, 0.9)" stroke={COLORS.layerCommerce} strokeWidth={2.5} />
                  <text x={W / 2} y={110} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2.2} fill={COLORS.layerCommerce}>
                    PUERTOS REALES UN/LOCODE · PUERTAS DEL COMERCIO MARÍTIMO
                  </text>

                  {/* Trade Arcs Connecting Ports */}
                  <path d="M 240 240 Q 600 130 960 290" fill="none" stroke="rgba(255, 184, 0, 0.25)" strokeWidth={2.5} strokeDasharray="8 8" />
                  <path d="M 280 495 Q 900 640 1470 510" fill="none" stroke="rgba(0, 229, 255, 0.25)" strokeWidth={2.5} strokeDasharray="8 8" />
                  <path d="M 650 495 Q 810 360 960 290" fill="none" stroke="rgba(255, 184, 0, 0.25)" strokeWidth={2.5} strokeDasharray="8 8" />
                  <path d="M 960 290 L 1320 210 L 1470 510" fill="none" stroke="rgba(0, 255, 157, 0.22)" strokeWidth={2.5} strokeDasharray="8 8" />

                  {ports.map((port, idx) => {
                    const sweep = ((frame * 2.4 + idx * 60) % 360);
                    return (
                      <g key={port.code} transform={`translate(${port.x}, ${port.y})`}>
                        {/* Rotating Lighthouse Beam */}
                        <g transform={`rotate(${sweep})`}>
                          <polygon points="0,0 130,-32 130,32" fill="rgba(255, 184, 0, 0.24)" />
                        </g>
                        <circle cx={0} cy={0} r={14 + hb * 5} fill={COLORS.layerCommerce} stroke="#FFF" strokeWidth={2.5} />
                        <rect x={-132} y={24} width={264} height={82} rx={14} fill="rgba(4, 18, 34, 0.96)" stroke={COLORS.layerCommerce} strokeWidth={2} />
                        <text x={0} y={55} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.layerCommerce}>
                          {port.code} · {port.city}
                        </text>
                        <text x={0} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fill={COLORS.textSecondary}>
                          {port.auth}
                        </text>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 3.2: Digitraffic Marine AIS Live Vessels */}
        {id === 'ep1_s3_ais_live' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bAis.fadeIn }}>
            {(() => {
              const vessels = [
                { name: 'MV NORDIC STAR', mmsi: '230992100', sog: '14.8 kt', hdg: '218°', port: 'FIHEL', x: 420, y: 260 },
                { name: 'MV PACIFIC SPIRIT', mmsi: '345001482', sog: '18.2 kt', hdg: '112°', port: 'MXZLO', x: 340, y: 490 },
                { name: 'MV EUROPA CARGO', mmsi: '244710390', sog: '12.4 kt', hdg: '064°', port: 'NLRTM', x: 760, y: 375 },
              ];

              return (
                <>
                  {/* Left: Live Sea Lanes Radar */}
                  <rect x={68} y={62} width={960} height={664} rx={26} fill="rgba(3, 18, 34, 0.92)" stroke={COLORS.layerPhysical} strokeWidth={2.8} />
                  <text x={548} y={114} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
                    TRÁFICO MARÍTIMO VIVO · DIGITRAFFIC AIS
                  </text>

                  {/* Target Lighthouse on right edge of radar */}
                  <circle cx={910} cy={385} r={54 + hb * 14} fill="rgba(255, 184, 0, 0.14)" stroke={COLORS.layerCommerce} strokeWidth={3} />
                  <text x={910} y={392} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerCommerce}>
                    FARO
                  </text>

                  {vessels.map((v, i) => {
                    const moveX = v.x + Math.sin(frame * 0.03 + i) * 44;
                    const moveY = v.y + Math.cos(frame * 0.025 + i) * 20;
                    return (
                      <g key={v.mmsi}>
                        <line x1={moveX} y1={moveY} x2={910} y2={385} stroke="rgba(0, 229, 255, 0.35)" strokeWidth={2} strokeDasharray="6 6" />
                        <g transform={`translate(${moveX}, ${moveY})`}>
                          <path d="M -42 0 L -26 16 L 34 16 L 52 -4 L -34 -4 Z" fill="#0D3554" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                          <rect x={-22} y={-20} width={28} height={16} fill={COLORS.layerCommerce} />
                          <rect x={10} y={-20} width={22} height={16} fill={COLORS.layerMatrix} />
                          <text x={0} y={40} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fontWeight={800} fill={COLORS.textPrimary}>
                            {v.name} ({v.sog})
                          </text>
                        </g>
                      </g>
                    );
                  })}

                  {/* Right: Live Telemetry Feed Table */}
                  <rect x={1064} y={62} width={660} height={664} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={2.5} />
                  <text x={1394} y={116} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerCommerce}>
                    POSICIONES AIS ENRUTADAS AL FARO
                  </text>
                  {vessels.map((v, i) => (
                    <g key={v.mmsi}>
                      <rect x={1102} y={156 + i * 176} width={584} height={148} rx={18} fill="rgba(255,255,255,0.03)" stroke={`${COLORS.layerPhysical}55`} strokeWidth={2} />
                      <text x={1128} y={196 + i * 176} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerPhysical}>
                        {v.name} → {v.port}
                      </text>
                      <text x={1128} y={232 + i * 176} fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
                        MMSI {v.mmsi} · Rumbo {v.hdg} · Vel {v.sog}
                      </text>
                      <text x={1128} y={272 + i * 176} fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerMatrix}>
                        MARITIME_DROP → Fragmento 2-char: "{['8a', '4e', '1c'][i]}"
                      </text>
                    </g>
                  ))}
                </>
              );
            })()}
          </svg>
        )}

        {/* 3.3: Hashed Customs Drop (0 Commercial Secrets / 0 PII) */}
        {id === 'ep1_s3_customs_hash' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bCus.fadeIn }}>
            {(() => {
              const p = bCus.progress;
              const hashStep = easeOutCubic(clamp01((p - 0.15) / 0.35));
              return (
                <>
                  {/* Left: Private Port / Customs Document */}
                  <rect x={68} y={110} width={470} height={540} rx={24} fill="rgba(255, 59, 92, 0.08)" stroke={COLORS.layerAlert} strokeWidth={2.5} strokeDasharray="10 8" />
                  <text x={303} y={168} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerAlert}>
                    ADUANA / NAVIERA (PRIVADO)
                  </text>
                  {['Pedimento VUCEM / SAT', 'Factura Comercial ✕', 'Datos Importador ✕', 'Manifiesto de Carga ✕'].map((row, idx) => (
                    <g key={row}>
                      <rect x={106} y={214 + idx * 96} width={394} height={72} rx={14} fill="rgba(8, 20, 34, 0.9)" stroke="rgba(255,59,92,0.4)" strokeWidth={1.8} />
                      <text x={303} y={258 + idx * 96} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={700} fill={COLORS.textPrimary}>
                        {row}
                      </text>
                    </g>
                  ))}

                  {/* Center: SHA3-256 + 2-Char Filter Gate */}
                  <line x1={538} y1={380} x2={724} y2={380} stroke={COLORS.layerCommerce} strokeWidth={5} />
                  <rect x={724} y={210} width={360} height={340} rx={26} fill="rgba(255, 184, 0, 0.14)" stroke={COLORS.layerCommerce} strokeWidth={3.5} />
                  <text x={904} y={276} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerCommerce}>
                    SHA3-256 + 2-CHAR
                  </text>
                  <text x={904} y={332} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
                    Se descartan datos crudos
                  </text>
                  <text x={904} y={372} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
                    y secretos comerciales
                  </text>
                  <rect x={788} y={414} width={232} height={86} rx={18} fill="rgba(0, 255, 157, 0.18)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                  <text x={904} y={470} textAnchor="middle" fontFamily={FONTS.mono} fontSize={42} fontWeight={900} fill={COLORS.layerMatrix}>
                    4e
                  </text>

                  {/* Right: Public Lighthouse Receipt */}
                  <g opacity={hashStep}>
                    <line x1={1084} y1={380} x2={1204} y2={380} stroke={COLORS.layerMatrix} strokeWidth={5} />
                    <rect x={1204} y={136} width={520} height={488} rx={26} fill="rgba(4, 20, 36, 0.95)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                    <text x={1464} y={196} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerMatrix}>
                      FARO DIGITALTERRAKEY
                    </text>
                    {[
                      'port_unlocode: "MXZLO"',
                      'drop_kind: "customs_clearance"',
                      'customs_authority: "ANAM"',
                      'payload_digest: 0x71f9...0c4a',
                      'extracted_fragment: "4e"',
                      'PII / Secretos: 0 BYTES',
                    ].map((line, i) => (
                      <text key={line} x={1242} y={262 + i * 54} fontFamily={FONTS.mono} fontSize={19} fontWeight={i === 5 ? 900 : 600} fill={i === 5 ? COLORS.layerMatrix : COLORS.textPrimary}>
                        {line}
                      </text>
                    ))}
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 3.4: Expanding Wavefront from Port Docking */}
        {id === 'ep1_s3_lighthouse_wave' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bWave.fadeIn }}>
            {(() => {
              const p = bWave.progress;
              const dockT = easeInOutCubic(clamp01(p * 1.4));
              const shipX = 1280 - dockT * 740;
              const docked = p > 0.35;
              const rBase = docked ? ((frame - bWave.beat.startFrame) * 8) % 880 : 0;

              return (
                <>
                  <rect x={68} y={56} width={1656} height={664} rx={28} fill="rgba(3, 18, 34, 0.92)" stroke={COLORS.layerCommerce} strokeWidth={2.5} />

                  {/* Port Wavefront Rings */}
                  {docked &&
                    [0, 290, 580].map((off) => {
                      const r = (rBase + off) % 880;
                      return (
                        <circle
                          key={off}
                          cx={410}
                          cy={420}
                          r={r}
                          fill="none"
                          stroke={COLORS.layerCommerce}
                          strokeWidth={4}
                          opacity={Math.max(0, 1 - r / 880)}
                        />
                      );
                    })}

                  {/* Lighthouse Monument */}
                  <g transform="translate(410, 520)">
                    <path d="M -32 0 L -18 -260 L 18 -260 L 32 0 Z" fill="#0B2A42" stroke={COLORS.layerCommerce} strokeWidth={3} />
                    <circle cx={0} cy={-284} r={18 + hb * 7} fill="#FFF2B2" />
                    <text x={0} y={42} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerCommerce}>
                      FARO MXZLO
                    </text>
                  </g>

                  {/* Arriving Vessel */}
                  <g transform={`translate(${shipX}, 510)`}>
                    <path d="M -90 0 L -70 28 L 88 28 L 112 -8 L -80 -8 Z" fill="#0D3554" stroke={COLORS.layerPhysical} strokeWidth={3} />
                    <rect x={-52} y={-36} width={44} height={28} fill={COLORS.layerCommerce} />
                    <rect x={0} y={-36} width={44} height={28} fill={COLORS.layerMatrix} />
                  </g>

                  {/* Right Status Box */}
                  <rect x={1080} y={136} width={580} height={230} rx={22} fill="rgba(4, 20, 36, 0.95)" stroke={COLORS.layerMatrix} strokeWidth={2.8} />
                  <text x={1370} y={198} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerMatrix}>
                    FRENTE DE ONDA PORTUARIO
                  </text>
                  <text x={1370} y={248} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fill={COLORS.textPrimary}>
                    Comercio marítimo real sacude
                  </text>
                  <text x={1370} y={288} textAnchor="middle" fontFamily={FONTS.body} fontSize={24} fill={COLORS.textPrimary}>
                    el campo criptográfico del segundo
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
