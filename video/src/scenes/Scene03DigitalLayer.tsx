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
  const bTwo = getBeatState(frame, 's3_two_char');
  const bPing = getBeatState(frame, 's3_ping');
  const bKraken = getBeatState(frame, 's3_kraken');

  const currentId = activeBeat.id;
  const activeAccent =
    currentId === 's3_brands_api'
      ? COLORS.layerCommerce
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

        {/* 3B: Open Registration API for Brands -> Live Brand Digital Stream */}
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
              const brands = [
                { name: 'MARCA RETAIL', tag: 'Inventario + Ofertas', y: 180, color: COLORS.layerCommerce },
                { name: 'MARCA LOGÍSTICA', tag: 'Rutas + Telemetría', y: 340, color: COLORS.layerPhysical },
                { name: 'MARCA MEDIA', tag: 'Eventos + Drops', y: 500, color: COLORS.layerBioTeal },
              ];
              const streamOut = easeOutCubic(clamp01((p - 0.35) / 0.3));

              return (
                <>
                  <text x={cx} y={84} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={800} letterSpacing={2} fill={COLORS.layerCommerce}>
                    API ABIERTA DE REGISTRO PARA MARCAS
                  </text>

                  {/* Left Brand Nodes Connecting into Golden API Gateway */}
                  {brands.map((br, i) => {
                    const enter = easeOutCubic(clamp01((p - i * 0.1) / 0.22));
                    const dotT = ((frame * 0.03 + i * 0.33) % 1);
                    const dx = 370 + dotT * 170;
                    const dy = br.y + 44 + (380 - (br.y + 44)) * dotT;
                    return (
                      <g key={br.name} opacity={enter}>
                        <rect x={68} y={br.y} width={302} height={114} rx={20} fill="rgba(5, 22, 38, 0.92)" stroke={br.color} strokeWidth={2.5} />
                        <text x={96} y={br.y + 48} fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={br.color}>
                          {br.name}
                        </text>
                        <text x={96} y={br.y + 84} fontFamily={FONTS.body} fontSize={20} fill={COLORS.textPrimary}>
                          {br.tag}
                        </text>

                        <path
                          d={`M 370 ${br.y + 57} Q 455 ${br.y + 57} 540 380`}
                          fill="none"
                          stroke={br.color}
                          strokeWidth={3}
                          opacity={0.55}
                        />
                        <circle cx={dx} cy={dy} r={8} fill={br.color} />
                      </g>
                    );
                  })}

                  {/* Golden Brands API Gateway Box */}
                  <rect x={540} y={248} width={304} height={264} rx={26} fill="rgba(255, 184, 0, 0.14)" stroke={COLORS.layerCommerce} strokeWidth={3.5} />
                  <text x={692} y={310} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
                    BRANDS API
                  </text>
                  <text x={692} y={352} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
                    POST /v1/brands/register
                  </text>
                  <text x={692} y={392} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerMatrix}>
                    ✓ API Key Scoped
                  </text>
                  <text x={692} y={430} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerPhysical}>
                    ✓ Firma + Esquema
                  </text>
                  <text x={692} y={468} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textSecondary}>
                    ✓ Cero secretos en claro
                  </text>

                  {/* Output: Live Digital Information Stream */}
                  <g opacity={streamOut} transform={`translate(0, ${(1 - streamOut) * 28})`}>
                    <line x1={692} y1={512} x2={692} y2={676} stroke={COLORS.layerCommerce} strokeWidth={4} strokeDasharray="8 8" />
                    <polygon points="692,692 678,668 706,668" fill={COLORS.layerCommerce} />

                    <rect x={76} y={704} width={760} height={292} rx={26} fill="rgba(4, 20, 34, 0.95)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                    <text x={cx} y={756} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
                      STREAM EN VIVO DE INFORMACIÓN DIGITAL DE MARCAS
                    </text>

                    {/* Live streaming JSON/event rows */}
                    {[
                      { k: 'WS /v1/stream/brands', v: 'LIVE · 1.0 Hz', c: COLORS.layerCommerce },
                      { k: 'brand_event_hash', v: 'SHA3 → 2-char "8a"', c: COLORS.layerMatrix },
                      { k: 'geo_channel', v: 'lat/lon + Quadkey público', c: COLORS.layerPhysical },
                    ].map((row, idx) => (
                      <g key={row.k}>
                        <rect x={116} y={784 + idx * 62} width={680} height={48} rx={12} fill="rgba(255,255,255,0.04)" stroke={`${row.c}44`} strokeWidth={1.5} />
                        <text x={140} y={815 + idx * 62} fontFamily={FONTS.mono} fontSize={19} fontWeight={700} fill={row.c}>
                          {row.k}
                        </text>
                        <text x={772} y={815 + idx * 62} textAnchor="end" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.textPrimary}>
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

        {/* 3C: STAR DIDACTIC ANIMATION — 64-char SHA3-256 -> 2-Char Extractor (96.87% Discarded) */}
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
