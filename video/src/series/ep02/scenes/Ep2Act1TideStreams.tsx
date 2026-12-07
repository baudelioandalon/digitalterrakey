import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  clamp01,
  easeOutCubic,
  getActiveBeatForScene,
  getBeatState,
  pulse1Hz,
  seededRand,
} from '../../../components/BeatHelpers';
import { COLORS, FONTS, WIDE_ZONE } from '../../shared/Tokens16x9';
import { WidescreenAbyssBackground } from '../../shared/WidescreenAbyssBackground';
import { WidescreenChrome } from '../../shared/WidescreenChrome';
import { WidescreenFooterCard } from '../../shared/WidescreenFooterCard';
import { TIMELINE } from '../timeline.generated';

const W = WIDE_ZONE.contentWidth;
const H = WIDE_ZONE.stageHeight;
const ACT_LABELS = ['ACTO 1 · MAREA', 'ACTO 2 · WEBHOOKS', 'ACTO 3 · SIMBIONTES', 'ACTO 4 · REGLA 2-CHAR', 'ACTO 5 · PING & KRAKEN'];

export const Ep2Act1TideStreams: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[0];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bRecap = getBeatState(frame, 'ep2_s1_recap', TIMELINE.beats);
  const bGdelt = getBeatState(frame, 'ep2_s1_gdelt', TIMELINE.beats);
  const bWiki = getBeatState(frame, 'ep2_s1_wikimedia', TIMELINE.beats);
  const bRss = getBeatState(frame, 'ep2_s1_rss_geo', TIMELINE.beats);
  const bTwoIntro = getBeatState(frame, 'ep2_s1_twochar_intro', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground depth={scene.depth} accent={scene.accent} />

      <WidescreenChrome
        episodeLabel="EP. 02/04"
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
        {/* 1.1: Bridge from Layer 1 physical roots -> Layer 2 living internet tide */}
        {id === 'ep2_s1_recap' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bRecap.fadeIn }}>
            {(() => {
              const p = bRecap.progress;
              return (
                <>
                  <rect x={68} y={64} width={660} height={640} rx={28} fill="rgba(3, 18, 34, 0.92)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                  <text x={398} y={120} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
                    CAPA 1 · RAÍCES COMPLETADAS (EP. 1)
                  </text>
                  {[
                    { tag: 'LAS BOYAS', sub: 'NOAA NDBC · CO-OPS · Open-Meteo · USGS', c: COLORS.layerPhysical, y: 184 },
                    { tag: 'LOS FAROS UN/LOCODE', sub: '6 Puertos + Digitraffic AIS + Aduanas 0 PII', c: COLORS.layerCommerce, y: 334 },
                    { tag: 'PECES FACECHECK', sub: 'HMAC 64-hex · Master > Edad · DigitalPulseStream', c: COLORS.layerBio, y: 484 },
                  ].map((item) => (
                    <g key={item.tag}>
                      <rect x={108} y={item.y} width={580} height={116} rx={18} fill={`${item.c}12`} stroke={item.c} strokeWidth={2.2} />
                      <text x={140} y={item.y + 46} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={item.c}>
                        {item.tag}
                      </text>
                      <text x={140} y={item.y + 84} fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
                        {item.sub}
                      </text>
                    </g>
                  ))}

                  {/* Bridge arrows */}
                  <line x1={740} y1={384} x2={870} y2={384} stroke={COLORS.layerPhysical} strokeWidth={5} strokeDasharray="10 8" strokeDashoffset={-frame * 2.5} />
                  <circle cx={805} cy={384} r={22 + hb * 8} fill="rgba(0, 229, 255, 0.25)" stroke={COLORS.layerPhysical} strokeWidth={3} />
                  <text x={805} y={392} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={900} fill={COLORS.textPrimary}>
                    1Hz
                  </text>

                  <rect x={882} y={64} width={842} height={640} rx={28} fill="rgba(3, 20, 38, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={3} />
                  <text x={1303} y={120} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
                    CAPA 2 · LA MAREA DIGITAL VIVA (EP. 2)
                  </text>
                  {[
                    { title: '1. Flujo Global GDELT + Wikimedia SSE + RSS', desc: 'Noticias y ediciones en vivo sin retener textos brutos', c: COLORS.layerPhysical, y: 170 },
                    { title: '2. Webhooks + GET/POST Auto-Enlazados', desc: 'Apps y marcas generan sus propios vínculos verificados', c: COLORS.layerCommerce, y: 294 },
                    { title: '3. Simbiontes por Arrecife (Uber / DiDi / Coca-Cola)', desc: 'Especies complementarias conviviendo en aguas vivas', c: COLORS.layerBioTeal, y: 418 },
                    { title: '4. Corte 2-Char (>96.8% borrado) + Ping + Krakens', desc: 'Entropía pura sin sesgo + corrientes y radar DDoS', c: COLORS.layerAlert, y: 542 },
                  ].map((step, i) => {
                    const reveal = clamp01((p * 1.4 - i * 0.2));
                    return (
                      <g key={step.title} opacity={0.3 + reveal * 0.7}>
                        <rect x={922} y={step.y} width={762} height={102} rx={18} fill={`${step.c}14`} stroke={step.c} strokeWidth={2.2} />
                        <text x={954} y={step.y + 42} fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={step.c}>
                          {step.title}
                        </text>
                        <text x={954} y={step.y + 78} fontFamily={FONTS.body} fontSize={21} fill={COLORS.textPrimary}>
                          {step.desc}
                        </text>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 1.2: GDELT Global News Stream */}
        {id === 'ep2_s1_gdelt' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bGdelt.fadeIn }}>
            {(() => {
              const rng = seededRand(2102);
              const items = [
                { city: 'CDMX', topic: 'Puerto & Logística', frag: '4c', x: 250, y: 390 },
                { city: 'TOKYO', topic: 'Mercado Energía', frag: '8a', x: 1000, y: 290 },
                { city: 'LONDON', topic: 'Banca & Clima', frag: '2f', x: 650, y: 215 },
                { city: 'SAO PAULO', topic: 'Agroexportación', frag: '9d', x: 430, y: 545 },
                { city: 'NAIROBI', topic: 'Telefonía Móvil', frag: '1b', x: 750, y: 420 },
                { city: 'SINGAPORE', topic: 'Tráfico Marítimo', frag: '6e', x: 960, y: 530 },
              ];
              return (
                <>
                  <rect x={68} y={56} width={1120} height={664} rx={28} fill="rgba(2, 16, 30, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                  <text x={628} y={110} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
                    GDELT PROJECT · PULSOS GLOBALES EN +100 IDIOMAS
                  </text>

                  {/* Stylized latitude/longitude grid */}
                  {Array.from({ length: 7 }, (_, i) => (
                    <line key={`g-v-${i}`} x1={120 + i * 165} y1={145} x2={120 + i * 165} y2={670} stroke="rgba(0, 229, 255, 0.09)" strokeWidth={1.5} />
                  ))}
                  {Array.from({ length: 5 }, (_, i) => (
                    <line key={`g-h-${i}`} x1={110} y1={180 + i * 115} x2={1140} y2={180 + i * 115} stroke="rgba(0, 229, 255, 0.09)" strokeWidth={1.5} />
                  ))}

                  {items.map((it, idx) => {
                    const waveR = 14 + ((frame * 2.1 + idx * 17) % 66);
                    return (
                      <g key={it.city}>
                        <circle cx={it.x} cy={it.y} r={waveR} fill="none" stroke={COLORS.layerPhysical} strokeWidth={2} opacity={1 - waveR / 80} />
                        <circle cx={it.x} cy={it.y} r={10} fill={COLORS.layerMatrix} />
                        <rect x={it.x - 105} y={it.y - 68} width={210} height={52} rx={12} fill="rgba(4, 20, 36, 0.95)" stroke={COLORS.layerPhysical} strokeWidth={1.8} />
                        <text x={it.x} y={it.y - 44} textAnchor="middle" fontFamily={FONTS.mono} fontSize={15} fontWeight={900} fill={COLORS.textPrimary}>
                          {it.city} · "{it.frag}"
                        </text>
                        <text x={it.x} y={it.y - 24} textAnchor="middle" fontFamily={FONTS.body} fontSize={15} fill={COLORS.layerPhysical}>
                          {it.topic}
                        </text>
                      </g>
                    );
                  })}

                  {/* Right ingestion spec box */}
                  <rect x={1224} y={56} width={500} height={664} rx={28} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
                  <text x={1474} y={114} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerMatrix}>
                    FETCH_GDELT_TIDE
                  </text>
                  {[
                    { k: 'FUENTE', v: 'TideSourceKind::Gdelt', c: COLORS.layerPhysical },
                    { k: 'FRECUENCIA', v: 'Streaming / Polling 2–15 s', c: COLORS.layerMatrix },
                    { k: 'PRIVACIDAD', v: '0 textos ni autores guardados', c: COLORS.layerBioTeal },
                    { k: 'SALIDA', v: '2-Char Fragment ("4c", "8a")', c: COLORS.layerCommerce },
                  ].map((row, idx) => (
                    <g key={row.k} transform={`translate(1258, ${168 + idx * 126})`}>
                      <rect x={0} y={0} width={432} height={102} rx={16} fill="rgba(255,255,255,0.03)" stroke={row.c} strokeWidth={2} />
                      <text x={22} y={36} fontFamily={FONTS.mono} fontSize={15} fontWeight={800} fill={row.c}>
                        {row.k}
                      </text>
                      <text x={22} y={76} fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                        {row.v}
                      </text>
                    </g>
                  ))}
                  {Array.from({ length: 4 }, (_, k) => {
                    const v = Math.floor(rng() * 100);
                    return (
                      <circle key={k} cx={1280 + k * 110} cy={684} r={4 + (v % 3)} fill={COLORS.layerPhysical} opacity={0.45} />
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 1.3: Wikimedia EventStreams SSE */}
        {id === 'ep2_s1_wikimedia' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bWiki.fadeIn }}>
            {(() => {
              const step = Math.floor(frame / 18);
              const rows = [
                { lang: 'es.wikipedia', page: 'Arrecife_de_coral', frag: '3e', color: COLORS.layerPhysical },
                { lang: 'en.wikipedia', page: 'BLAKE3_Hash_Tree', frag: '7a', color: COLORS.layerMatrix },
                { lang: 'ja.wikipedia', page: 'Puerto_Maritimo_AIS', frag: '0c', color: COLORS.layerBioTeal },
                { lang: 'de.wikipedia', page: 'Ed25519_Signatur', frag: '9b', color: COLORS.layerCommerce },
                { lang: 'fr.wikipedia', page: 'Biologie_Marine', frag: '5f', color: COLORS.layerBio },
              ];
              return (
                <>
                  <rect x={68} y={64} width={1656} height={640} rx={28} fill="rgba(3, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
                  <text x={W / 2} y={120} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerPhysical}>
                    WIKIMEDIA EVENTSTREAMS (SSE) · EDICIÓN HUMANA MULTILINGÜE EN VIVO
                  </text>

                  {rows.map((r, i) => {
                    const y = 166 + i * 96;
                    const pulse = ((step + i) % 5) === 0 ? 1 : 0;
                    const moveX = ((frame * 9 + i * 160) % 440);
                    return (
                      <g key={r.lang}>
                        <rect x={110} y={y} width={1572} height={76} rx={16} fill={pulse ? `${r.color}18` : 'rgba(255,255,255,0.03)'} stroke={pulse ? r.color : `${r.color}55`} strokeWidth={pulse ? 3 : 1.8} />
                        <text x={144} y={y + 46} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={r.color}>
                          data: {r.lang}
                        </text>
                        <text x={450} y={y + 46} fontFamily={FONTS.body} fontSize={23} fill={COLORS.textPrimary}>
                          {r.page}
                        </text>
                        <line x1={760} y1={y + 38} x2={1220} y2={y + 38} stroke={`${r.color}55`} strokeWidth={3} strokeDasharray="8 6" />
                        <circle cx={760 + moveX} cy={y + 38} r={8} fill={r.color} />
                        <text x={1350} y={y + 46} fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.textSecondary}>
                          SHA3 →
                        </text>
                        <rect x={1460} y={y + 16} width={188} height={44} rx={10} fill="rgba(2, 12, 22, 0.95)" stroke={r.color} strokeWidth={2} />
                        <text x={1554} y={y + 45} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={r.color}>
                          &quot;{r.frag}&quot;
                        </text>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 1.4: RSS/Atom + GeographicAccounts POST /v1/accounts/events */}
        {id === 'ep2_s1_rss_geo' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bRss.fadeIn }}>
            <rect x={68} y={76} width={780} height={610} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerPhysical} strokeWidth={2.5} />
            <text x={458} y={134} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerPhysical}>
              1. FEEDS RSS / ATOM DISTRIBUIDOS
            </text>
            {[
              { name: 'Observatorios Costeros', sub: 'parse_rss_items("<item>...")', frag: '2d' },
              { name: 'Cámaras y Clima Abierto', sub: 'TideSourceKind::RssAtom', frag: '8f' },
              { name: 'Boletines Portuarios', sub: 'Sin cookies ni perfiles de lector', frag: '6a' },
            ].map((item, idx) => (
              <g key={item.name} transform={`translate(110, ${184 + idx * 150})`}>
                <rect x={0} y={0} width={696} height={120} rx={18} fill="rgba(0, 229, 255, 0.08)" stroke={COLORS.layerPhysical} strokeWidth={2} />
                <text x={28} y={48} fontFamily={FONTS.body} fontSize={26} fontWeight={800} fill={COLORS.textPrimary}>
                  {item.name}
                </text>
                <text x={28} y={88} fontFamily={FONTS.mono} fontSize={19} fill={COLORS.layerPhysical}>
                  {item.sub}
                </text>
                <rect x={576} y={32} width={88} height={56} rx={12} fill="rgba(2,12,22,0.95)" stroke={COLORS.layerMatrix} strokeWidth={2} />
                <text x={620} y={69} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.layerMatrix}>
                  {item.frag}
                </text>
              </g>
            ))}

            <rect x={928} y={76} width={796} height={610} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
            <text x={1326} y={134} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
              2. CUENTAS GEOGRÁFICAS VERIFICADAS
            </text>
            <rect x={972} y={180} width={708} height={240} rx={18} fill="rgba(0, 255, 157, 0.08)" stroke={COLORS.layerMatrix} strokeWidth={2.2} />
            <text x={1004} y={226} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={COLORS.layerMatrix}>
              POST /v1/accounts/events
            </text>
            <text x={1004} y={272} fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
              Header: x-account-key → SHA-256 verificado
            </text>
            <text x={1004} y={314} fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textSecondary}>
              Body: media_url_or_title + payload_digest_hex
            </text>
            <text x={1004} y={368} fontFamily={FONTS.body} fontSize={22} fontWeight={700} fill={COLORS.layerCommerce}>
              Anclada a (lat, lon) · Foto/video descartado tras hash
            </text>

            <rect x={972} y={456} width={708} height={184} rx={18} fill="rgba(255, 184, 0, 0.09)" stroke={COLORS.layerCommerce} strokeWidth={2.2} />
            <text x={1326} y={518} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
              RESPUESTA HTTP 202 ACCEPTED
            </text>
            <text x={1326} y={566} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fill={COLORS.textPrimary}>
              {`{ "accepted": true, "extracted_fragment": "7c" }`}
            </text>
            <text x={1326} y={610} textAnchor="middle" fontFamily={FONTS.body} fontSize={19} fill={COLORS.textSecondary}>
              0 medios brutos guardados · Solo azar georreferenciado al tick 1 Hz
            </text>
          </svg>
        )}

        {/* 1.5: Funnel overview into 2-char extraction */}
        {id === 'ep2_s1_twochar_intro' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bTwoIntro.fadeIn }}>
            {(() => {
              const flow = (frame * 6) % 240;
              return (
                <>
                  <text x={W / 2} y={96} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} letterSpacing={2.2} fill={COLORS.layerPhysical}>
                    EMBUDO CRIPTOGRÁFICO · PRIVACIDAD + CERO SESGO
                  </text>
                  {[
                    { label: 'GDELT', y: 185, c: COLORS.layerPhysical },
                    { label: 'Wikimedia SSE', y: 315, c: COLORS.layerBioTeal },
                    { label: 'RSS / Atom', y: 445, c: COLORS.layerMatrix },
                    { label: 'GeoAccounts POST', y: 575, c: COLORS.layerCommerce },
                  ].map((src) => (
                    <g key={src.label}>
                      <rect x={84} y={src.y - 38} width={340} height={76} rx={16} fill={`${src.c}16`} stroke={src.c} strokeWidth={2.2} />
                      <text x={254} y={src.y + 8} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={src.c}>
                        {src.label}
                      </text>
                      <line x1={428} y1={src.y} x2={750} y2={380} stroke={src.c} strokeWidth={3} strokeDasharray="10 8" strokeDashoffset={-flow} />
                    </g>
                  ))}

                  <polygon points="750,210 1070,310 1070,450 750,550" fill="rgba(0, 255, 157, 0.14)" stroke={COLORS.layerMatrix} strokeWidth={3.5} />
                  <text x={910} y={365} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerMatrix}>
                    EMBUDO
                  </text>
                  <text x={910} y={405} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.textPrimary}>
                    MAX 2 CHARS
                  </text>

                  <line x1={1070} y1={380} x2={1250} y2={380} stroke={COLORS.layerCommerce} strokeWidth={5} />
                  <rect x={1250} y={190} width={456} height={380} rx={28} fill="rgba(4, 20, 36, 0.94)" stroke={COLORS.layerCommerce} strokeWidth={3} />
                  <text x={1478} y={266} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
                    DESTILADO LIMPIO
                  </text>
                  <text x={1478} y={356} textAnchor="middle" fontFamily={FONTS.mono} fontSize={78} fontWeight={900} fill={COLORS.layerMatrix}>
                    &quot;7f&quot;
                  </text>
                  <text x={1478} y={432} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                    Imposible reconstruir
                  </text>
                  <text x={1478} y={468} textAnchor="middle" fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textSecondary}>
                    nota, autor o webhook original
                  </text>
                  <text x={1478} y={526} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerPhysical}>
                    96.87% del hash descartado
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
        beatLocalFrame={Math.max(0, frame - activeBeat.startFrame)}
      />
    </AbsoluteFill>
  );
};
