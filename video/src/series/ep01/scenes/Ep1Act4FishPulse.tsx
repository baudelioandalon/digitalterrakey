import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import {
  clamp01,
  easeInOutCubic,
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
const ACT_LABELS = ['ACTO 1 · PRÓLOGO', 'ACTO 2 · BOYAS', 'ACTO 3 · FAROS', 'ACTO 4 · PECES & PULSO', 'ACTO 5 · ECONOMÍA $DTK'];

const FishMark: React.FC<{
  x: number;
  y: number;
  scale?: number;
  color: string;
  opacity?: number;
  flip?: boolean;
  crown?: boolean;
  wagPhase?: number;
}> = ({
  x,
  y,
  scale = 1,
  color,
  opacity = 1,
  flip = false,
  crown = false,
  wagPhase = 0,
}) => {
  const tailWag = Math.sin(wagPhase) * 9;
  return (
    <g
      transform={`translate(${x}, ${y}) scale(${flip ? -scale : scale}, ${scale})`}
      opacity={opacity}
    >
      <path d={`M -44 0 L -78 ${-24 + tailWag} L -68 0 L -78 ${24 + tailWag} Z`} fill={color} opacity={0.78} />
      <path d="M -46 0 C -30 -32, 24 -34, 58 0 C 24 34, -30 32, -46 0 Z" fill={`${color}33`} stroke={color} strokeWidth={3.2} />
      <path d="M -10 -26 Q 8 -46 24 -22" fill="none" stroke={color} strokeWidth={2.5} />
      <circle cx={34} cy={-5} r={5} fill="#FFF" />
      <circle cx={35} cy={-5} r={2.2} fill={COLORS.bgAbyss} />
      {crown && (
        <path d="M -4 -36 L 4 -56 L 14 -42 L 24 -58 L 32 -36 Z" fill={COLORS.layerCommerce} stroke="#FFF3C4" strokeWidth={1.5} />
      )}
    </g>
  );
};

export const Ep1Act4FishPulse: React.FC = () => {
  const frame = useCurrentFrame();
  const scene = TIMELINE.scenes[3];
  const { beat: activeBeat, progress: activeProgress } = getActiveBeatForScene(
    frame,
    scene,
    TIMELINE.beats,
  );
  const hb = pulse1Hz(frame);

  const bHmac = getBeatState(frame, 'ep1_s4_hmac_privacy', TIMELINE.beats);
  const bBirth = getBeatState(frame, 'ep1_s4_birth_heartbeat', TIMELINE.beats);
  const bConsume = getBeatState(frame, 'ep1_s4_consume_rules', TIMELINE.beats);
  const bDiet = getBeatState(frame, 'ep1_s4_lineage_diet', TIMELINE.beats);
  const bAlive = getBeatState(frame, 'ep1_s4_pulse_alive', TIMELINE.beats);
  const bDeath = getBeatState(frame, 'ep1_s4_pulse_death', TIMELINE.beats);

  const id = activeBeat.id;

  return (
    <AbsoluteFill>
      <WidescreenAbyssBackground
        depth={id === 'ep1_s4_pulse_death' ? 0.72 : scene.depth}
        accent={id === 'ep1_s4_pulse_death' ? COLORS.layerBioTeal : scene.accent}
      />

      <WidescreenChrome
        episodeLabel="EP. 01/04"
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
        {/* 4.1: FaceCheck HMAC Zero-PII Architecture (LFPDPPP / GDPR) */}
        {id === 'ep1_s4_hmac_privacy' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bHmac.fadeIn }}>
            {(() => {
              const p = bHmac.progress;
              const rightIn = easeOutCubic(clamp01((p - 0.28) / 0.3));
              return (
                <>
                  {/* Left: Private FaceCheck Vault */}
                  <rect x={68} y={96} width={500} height={580} rx={26} fill="rgba(255, 59, 92, 0.08)" stroke={COLORS.layerAlert} strokeWidth={2.8} strokeDasharray="10 8" />
                  <text x={318} y={156} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerAlert}>
                    ENTORNO PRIVADO FACECHECK
                  </text>
                  <text x={318} y={196} textAnchor="middle" fontFamily={FONTS.body} fontSize={20} fill={COLORS.textSecondary}>
                    Validación con consentimiento · LFPDPPP
                  </text>
                  {[
                    { l: 'Rostro / Biometría', tag: 'NUNCA SALE ✕' },
                    { l: 'INE / ID Oficial', tag: 'NUNCA SALE ✕' },
                    { l: 'Nombre / CURP / GPS', tag: 'NUNCA SALE ✕' },
                  ].map((item, idx) => (
                    <g key={item.l}>
                      <rect x={106} y={248 + idx * 124} width={424} height={96} rx={18} fill="rgba(8, 20, 34, 0.92)" stroke="rgba(255,59,92,0.45)" strokeWidth={2} />
                      <text x={136} y={290 + idx * 124} fontFamily={FONTS.body} fontSize={23} fontWeight={700} fill={COLORS.textPrimary}>
                        {item.l}
                      </text>
                      <text x={136} y={324 + idx * 124} fontFamily={FONTS.mono} fontSize={17} fontWeight={800} fill={COLORS.layerAlert}>
                        {item.tag}
                      </text>
                    </g>
                  ))}

                  {/* Center: HMAC-SHA256 + deny_unknown_fields Barrier */}
                  <line x1={568} y1={386} x2={724} y2={386} stroke={COLORS.layerBio} strokeWidth={5} />
                  <rect x={724} y={160} width={356} height={450} rx={28} fill="rgba(168, 85, 247, 0.16)" stroke={COLORS.layerBio} strokeWidth={3.5} />
                  <text x={902} y={232} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} fill={COLORS.layerBio}>
                    ESCUDO HMAC
                  </text>
                  <text x={902} y={272} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.textPrimary}>
                    HMAC-SHA256(secret, uid)
                  </text>
                  <rect x={756} y={316} width={292} height={110} rx={16} fill="rgba(3, 14, 28, 0.92)" stroke={COLORS.layerBioTeal} strokeWidth={2} />
                  <text x={902} y={362} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.layerBioTeal}>
                    deny_unknown_fields
                  </text>
                  <text x={902} y={398} textAnchor="middle" fontFamily={FONTS.body} fontSize={18} fill={COLORS.textSecondary}>
                    Rechaza HTTP 422 si entra PII
                  </text>
                  <text x={902} y={512} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fontWeight={800} fill={COLORS.layerMatrix}>
                    ✓ FIRMA ANTI-REPLAY ±60 s
                  </text>

                  {/* Right: DigitalTerraKey Ocean */}
                  <g opacity={rightIn}>
                    <line x1={1080} y1={386} x2={1204} y2={386} stroke={COLORS.layerBioTeal} strokeWidth={5} />
                    <rect x={1204} y={96} width={520} height={580} rx={26} fill="rgba(45, 212, 191, 0.08)" stroke={COLORS.layerBioTeal} strokeWidth={3} />
                    <text x={1464} y={156} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerBioTeal}>
                      OCÉANO DIGITALTERRAKEY
                    </text>

                    <FishMark x={1464} y={316 + Math.sin(frame * 0.1) * 12} scale={1.9} color={COLORS.layerBioTeal} wagPhase={frame * 0.25} />

                    <rect x={1242} y={448} width={444} height={174} rx={18} fill="rgba(4, 18, 34, 0.95)" stroke={COLORS.layerMatrix} strokeWidth={2} />
                    <text x={1464} y={492} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.layerMatrix}>
                      fish_id: 9f4c81e2...7b30a4
                    </text>
                    <text x={1464} y={536} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
                      identity_tier: "kyc_id_verified"
                    </text>
                    <text x={1464} y={580} textAnchor="middle" fontFamily={FONTS.mono} fontSize={18} fill={COLORS.layerBioTeal}>
                      ✓ 0 FOTOS  ·  ✓ 0 INE  ·  ✓ 0 PII
                    </text>
                  </g>
                </>
              );
            })()}
          </svg>
        )}

        {/* 4.2: Birth & Heartbeat Snapshots Woven into Ticks */}
        {id === 'ep1_s4_birth_heartbeat' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bBirth.fadeIn }}>
            {(() => {
              const events = [
                { kind: 'BIRTH', fish: 'fish:9f4c...a4', tier: 'kyc_id_verified', tick: 't=1796574890', frag: '3c', c: COLORS.layerBio },
                { kind: 'HEARTBEAT', fish: 'fish:9f4c...a4', tier: 'kyc_id_verified', tick: 't=1796574921', frag: '7a', c: COLORS.layerBioTeal },
                { kind: 'HEARTBEAT', fish: 'fish:41bd...09', tier: 'biometric_only', tick: 't=1796574922', frag: '0f', c: COLORS.layerPhysical },
              ];
              return (
                <>
                  <text x={W / 2} y={76} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2} fill={COLORS.layerBio}>
                    NACIMIENTOS (BIRTH) Y LATIDOS (HEARTBEAT) TEJIDOS EN CADA TICK
                  </text>

                  {/* Left Animated School */}
                  <rect x={68} y={120} width={760} height={592} rx={26} fill="rgba(4, 18, 34, 0.92)" stroke={COLORS.layerBioTeal} strokeWidth={2.5} />
                  {[0, 1, 2].map((i) => {
                    const fx = 230 + ((frame * (2.6 + i * 0.7) + i * 180) % 440);
                    const fy = 260 + i * 150 + Math.sin(frame * 0.08 + i) * 18;
                    const pulseR = ((frame * 2.2 + i * 30) % 68);
                    return (
                      <g key={i}>
                        <circle cx={fx} cy={fy} r={pulseR} fill="none" stroke={events[i].c} strokeWidth={2} opacity={1 - pulseR / 68} />
                        <FishMark x={fx} y={fy} scale={1.2} color={events[i].c} wagPhase={frame * 0.24 + i} />
                      </g>
                    );
                  })}
                  <text x={448} y={666} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fill={COLORS.textSecondary}>
                    bio_digest = SHA3("DTK:ARCH:v1:BIO_HEARTBEAT" || fish_id || tier || tick)
                  </text>

                  {/* Right Verifiable Snapshot Receipts */}
                  <rect x={868} y={120} width={856} height={592} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerMatrix} strokeWidth={2.5} />
                  <text x={1296} y={176} textAnchor="middle" fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerMatrix}>
                    GET /v1/fish/{'{fish_id}'}/snapshots
                  </text>
                  {events.map((ev, idx) => (
                    <g key={ev.tick}>
                      <rect x={908} y={214 + idx * 150} width={776} height={124} rx={18} fill="rgba(255,255,255,0.03)" stroke={ev.c} strokeWidth={2.2} />
                      <text x={938} y={258 + idx * 150} fontFamily={FONTS.mono} fontSize={20} fontWeight={900} fill={ev.c}>
                        ● {ev.kind} · {ev.fish}
                      </text>
                      <text x={938} y={294 + idx * 150} fontFamily={FONTS.mono} fontSize={18} fill={COLORS.textPrimary}>
                        tier: {ev.tier} · {ev.tick}
                      </text>
                      <text x={1652} y={278 + idx * 150} textAnchor="end" fontFamily={FONTS.mono} fontSize={28} fontWeight={900} fill={COLORS.layerMatrix}>
                        "{ev.frag}"
                      </text>
                    </g>
                  ))}
                </>
              );
            })()}
          </svg>
        )}

        {/* 4.3: Biological Consume Rules (Master Always Wins > Oldest Born Wins) */}
        {id === 'ep1_s4_consume_rules' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bConsume.fadeIn }}>
            {(() => {
              const p = bConsume.progress;
              const merge1 = easeInOutCubic(clamp01((p - 0.25) / 0.35));
              const merge2 = easeInOutCubic(clamp01((p - 0.50) / 0.35));
              return (
                <>
                  <text x={W / 2} y={76} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2} fill={COLORS.layerCommerce}>
                    REGLA DETERMINISTA DE ABSORCIÓN ("UN PEZ SE COME A OTRO PEZ")
                  </text>

                  {/* Left Case: RULE 1 — MASTER ALWAYS WINS EVEN IF YOUNGER */}
                  <rect x={68} y={118} width={796} height={592} rx={26} fill="rgba(168, 85, 247, 0.09)" stroke={COLORS.layerBio} strokeWidth={3} />
                  <text x={466} y={176} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerCommerce}>
                    REGLA 1: MASTER SIEMPRE GANA (master_precedence)
                  </text>
                  <text x={466} y={214} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                    Aunque el registro Master sea más reciente, absorbe al anterior
                  </text>

                  {merge1 < 0.72 && (
                    <g opacity={Math.max(0, 1 - merge1 * 1.5)}>
                      <FishMark x={670 - merge1 * 210} y={400} scale={1.25} color={COLORS.layerPhysical} flip={true} wagPhase={frame * 0.25} />
                      <text x={670 - merge1 * 210} y={472} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fill={COLORS.layerPhysical}>
                        Antiguo (no Master)
                      </text>
                    </g>
                  )}
                  <FishMark x={270 + merge1 * 196} y={400} scale={1.55 + merge1 * 0.35} color={COLORS.layerBio} crown={true} wagPhase={frame * 0.22} />
                  <text x={270 + merge1 * 196} y={488} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.layerCommerce}>
                    ★ PEZ MASTER (GANA SIEMPRE)
                  </text>
                  <text x={466} y={644} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.layerMatrix}>
                    {merge1 >= 0.85 ? '✓ ABSORCIÓN COMPLETADA · MASTER SOBREVIVE' : 'Convergiendo registros duplicados...'}
                  </text>

                  {/* Right Case: RULE 2 — EQUAL STATUS -> OLDEST AGE WINS */}
                  <rect x={928} y={118} width={796} height={592} rx={26} fill="rgba(45, 212, 191, 0.08)" stroke={COLORS.layerBioTeal} strokeWidth={3} />
                  <text x={1326} y={176} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerBioTeal}>
                    REGLA 2: IGUAL ESTATUS → GANA MAYOR EDAD
                  </text>
                  <text x={1326} y={214} textAnchor="middle" fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                    A igualdad de estatus Master, prevalece el born_at_ms más antiguo
                  </text>

                  {merge2 < 0.72 && (
                    <g opacity={Math.max(0, 1 - merge2 * 1.5)}>
                      <FishMark x={1530 - merge2 * 210} y={400} scale={1.15} color={COLORS.layerPhysical} flip={true} wagPhase={frame * 0.28} />
                      <text x={1530 - merge2 * 210} y={472} textAnchor="middle" fontFamily={FONTS.mono} fontSize={17} fill={COLORS.layerPhysical}>
                        Más joven (absorbido)
                      </text>
                    </g>
                  )}
                  <FishMark x={1130 + merge2 * 196} y={400} scale={1.55 + merge2 * 0.35} color={COLORS.layerBioTeal} wagPhase={frame * 0.2} />
                  <text x={1130 + merge2 * 196} y={488} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={800} fill={COLORS.layerBioTeal}>
                    PEZ MÁS ANTIGUO (age_precedence)
                  </text>
                  <text x={1326} y={644} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.layerMatrix}>
                    {merge2 >= 0.85 ? '✓ ANTIGÜEDAD PRESERVADA · SIN DUPLICADOS' : 'Resolviendo por fecha de nacimiento...'}
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 4.4: Absorbed Fish Inside + Verification Diet (h/d/w/m) */}
        {id === 'ep1_s4_lineage_diet' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bDiet.fadeIn }}>
            {(() => {
              const p = bDiet.progress;
              const grow = easeOutCubic(clamp01(p * 1.8));
              const bars = [
                { lbl: 'HORA', count: '6', val: 0.28 },
                { lbl: 'DÍA', count: '24', val: 0.52 },
                { lbl: 'SEMANA', count: '118', val: 0.78 },
                { lbl: 'MES', count: '462', val: 1.0 },
              ];
              return (
                <>
                  {/* Left: Translucent Winner Fish Showing Absorbed Lineage Inside */}
                  <rect x={68} y={68} width={810} height={654} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerBio} strokeWidth={3} />
                  <text x={473} y={126} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerBio}>
                    LINAJE VIVO · "PECES ADENTRO"
                  </text>

                  <FishMark x={473} y={356} scale={3.1} color={COLORS.layerBio} crown={true} wagPhase={frame * 0.18} />
                  {/* Absorbed Inner Fish */}
                  <FishMark x={402} y={346} scale={0.76} color={COLORS.layerPhysical} wagPhase={frame * 0.3} />
                  <FishMark x={492} y={372} scale={0.65} color={COLORS.layerBioTeal} wagPhase={frame * 0.27 + 1} />
                  <FishMark x={548} y={338} scale={0.55} color={COLORS.layerMatrix} wagPhase={frame * 0.33 + 2} />

                  <rect x={128} y={536} width={690} height={136} rx={18} fill="rgba(168, 85, 247, 0.12)" stroke={COLORS.layerBio} strokeWidth={2} />
                  <text x={473} y={584} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.textPrimary}>
                    consumed_fish: [fish:41bd, fish:7c02, fish:2a91]
                  </text>
                  <text x={473} y={626} textAnchor="middle" fontFamily={FONTS.body} fontSize={22} fill={COLORS.textSecondary}>
                    Para biólogos: organismo vivo · Para criptógrafos: defensa anti-Sybil
                  </text>

                  {/* Right: Diet Histogram by Hour / Day / Week / Month */}
                  <rect x={916} y={68} width={808} height={654} rx={26} fill="rgba(4, 18, 34, 0.94)" stroke={COLORS.layerBioTeal} strokeWidth={3} />
                  <text x={1320} y={126} textAnchor="middle" fontFamily={FONTS.mono} fontSize={22} fontWeight={900} fill={COLORS.layerBioTeal}>
                    DIETA DE VERIFICACIONES ("SU COMIDA")
                  </text>
                  <line x1={990} y1={560} x2={1650} y2={560} stroke="rgba(158, 197, 220, 0.25)" strokeWidth={2} />
                  {bars.map((bar, idx) => {
                    const bh = 340 * bar.val * grow;
                    const bx = 1020 + idx * 158;
                    const col = idx === 3 ? COLORS.layerCommerce : COLORS.layerBioTeal;
                    return (
                      <g key={bar.lbl}>
                        <rect x={bx} y={560 - bh} width={114} height={bh} rx={14} fill={col} opacity={0.86} />
                        <text x={bx + 57} y={544 - bh} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} fill={COLORS.textPrimary}>
                          {bar.count}
                        </text>
                        <text x={bx + 57} y={604} textAnchor="middle" fontFamily={FONTS.mono} fontSize={20} fontWeight={800} fill={COLORS.textSecondary}>
                          {bar.lbl}
                        </text>
                      </g>
                    );
                  })}
                </>
              );
            })()}
          </svg>
        )}

        {/* 4.5: Living DigitalPulseStream */}
        {id === 'ep1_s4_pulse_alive' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bAlive.fadeIn }}>
            {(() => {
              const pts: string[] = [];
              const wy = 456;
              for (let x = 100; x <= W - 100; x += 6) {
                const u = (x - 100) / (W - 200);
                const phase = ((u * 4.5 - (frame / 30) * 0.8) % 1 + 1) % 1;
                let dy = 0;
                if (phase > 0.44 && phase < 0.48) dy = -22;
                else if (phase >= 0.48 && phase < 0.51) dy = 34;
                else if (phase >= 0.51 && phase < 0.55) dy = -132 * (0.78 + 0.22 * hb);
                else if (phase >= 0.55 && phase < 0.59) dy = 48;
                else if (phase >= 0.62 && phase < 0.70) dy = -26 * Math.sin(((phase - 0.62) / 0.08) * Math.PI);
                pts.push(`${x},${(wy + dy).toFixed(1)}`);
              }
              return (
                <>
                  <text x={W / 2} y={76} textAnchor="middle" fontFamily={FONTS.mono} fontSize={24} fontWeight={900} letterSpacing={2.5} fill={COLORS.layerBioTeal}>
                    DIGITALPULSESTREAM · SEÑAL VITAL EN CORRIENTE
                  </text>

                  <FishMark x={420 + Math.sin(frame * 0.04) * 90} y={208 + Math.cos(frame * 0.06) * 14} scale={1.85} color={COLORS.layerBioTeal} wagPhase={frame * 0.24} />
                  <rect x={820} y={142} width={860} height={124} rx={22} fill="rgba(45, 212, 191, 0.12)" stroke={COLORS.layerBioTeal} strokeWidth={2.5} />
                  <text x={864} y={194} fontFamily={FONTS.mono} fontSize={21} fontWeight={900} fill={COLORS.layerBioTeal}>
                    ● PULSO ACTIVO · LATIDO SINCRONIZADO AL PLANETA
                  </text>
                  <text x={864} y={236} fontFamily={FONTS.body} fontSize={22} fill={COLORS.textPrimary}>
                    Cada verificación y presencia en vida alimenta tu curva luminosa anónima
                  </text>

                  <rect x={76} y={306} width={W - 152} height={310} rx={26} fill="rgba(3, 14, 28, 0.94)" stroke={COLORS.layerBioTeal} strokeWidth={2.8} />
                  <line x1={100} y1={wy} x2={W - 100} y2={wy} stroke="rgba(158,197,220,0.16)" strokeWidth={1.5} />
                  <polyline points={pts.join(' ')} fill="none" stroke={COLORS.layerBioTeal} strokeWidth={5} strokeLinecap="round" />

                  <text x={W / 2} y={692} textAnchor="middle" fontFamily={FONTS.display} fontSize={28} fontWeight={800} fill={COLORS.textPrimary}>
                    Una huella vital matemática que te acompaña sin exponer jamás quién eres
                  </text>
                </>
              );
            })()}
          </svg>
        )}

        {/* 4.6: DigitalPulseStream Fading Gently When Passing Away -> Cryptographic Continuity & Inheritance */}
        {id === 'ep1_s4_pulse_death' && (
          <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ opacity: bDeath.fadeIn }}>
            {(() => {
              const p = bDeath.progress;
              const vitality = 1 - easeInOutCubic(clamp01((p - 0.28) / 0.44));
              const isFlat = p >= 0.72;
              const wy = 446;

              const pts: string[] = [];
              for (let x = 100; x <= W - 100; x += 6) {
                const u = (x - 100) / (W - 200);
                const localAmp = Math.max(0, vitality * 1.15 - u * (1 - vitality) * 0.92);
                const phase = ((u * 4.5 - (frame / 30) * 0.55) % 1 + 1) % 1;
                let dy = 0;
                if (phase > 0.45 && phase < 0.49) dy = -20 * localAmp;
                else if (phase >= 0.49 && phase < 0.52) dy = 28 * localAmp;
                else if (phase >= 0.52 && phase < 0.56) dy = -132 * localAmp;
                else if (phase >= 0.56 && phase < 0.60) dy = 44 * localAmp;
                else if (phase >= 0.64 && phase < 0.72) dy = -22 * localAmp * Math.sin(((phase - 0.64) / 0.08) * Math.PI);
                pts.push(`${x},${(wy + dy).toFixed(1)}`);
              }

              const rng = seededRand(90210);
              const motes = Array.from({ length: 42 }, (_, i) => ({
                ox: (rng() - 0.5) * 200,
                oy: (rng() - 0.5) * 80,
                dx: (rng() - 0.5) * 260,
                dy: -60 + rng() * 200,
                r: 2.5 + rng() * 4.5,
                i,
              }));
              const dissolve = easeOutCubic(clamp01((p - 0.48) / 0.44));

              return (
                <>
                  <text x={W / 2} y={70} textAnchor="middle" fontFamily={FONTS.mono} fontSize={23} fontWeight={900} letterSpacing={2.2} fill={isFlat ? COLORS.layerAlert : COLORS.layerCommerce}>
                    {isFlat ? '● DIGITALPULSESTREAM APAGADO · VERIFICABLE SIN PII' : '● ATENUACIÓN GRADUAL DEL PULSO VITAL...'}
                  </text>

                  {/* Dissolving Bioluminescent Fish on Left */}
                  <g>
                    <FishMark x={420} y={190} scale={1.85} color={vitality > 0.35 ? COLORS.layerBioTeal : COLORS.layerCommerce} opacity={Math.max(0.08, vitality)} wagPhase={frame * (0.22 * Math.max(0.14, vitality))} />
                    {dissolve > 0.02 &&
                      motes.map((m) => (
                        <circle
                          key={m.i}
                          cx={420 + m.ox + m.dx * dissolve}
                          cy={190 + m.oy + m.dy * dissolve}
                          r={m.r * (1 - dissolve * 0.4)}
                          fill={m.i % 2 === 0 ? COLORS.layerBioTeal : COLORS.layerBio}
                          opacity={Math.sin(Math.PI * Math.min(0.95, dissolve)) * 0.85}
                        />
                      ))}
                  </g>

                  {/* Status / Continuity Cards on Right */}
                  <rect x={776} y={114} width={940} height={154} rx={22} fill="rgba(5, 18, 34, 0.94)" stroke={isFlat ? COLORS.layerAlert : COLORS.layerBio} strokeWidth={2.5} />
                  <text x={816} y={168} fontFamily={FONTS.display} fontSize={25} fontWeight={800} fill={COLORS.textPrimary}>
                    Saber digitalmente cuándo alguien murió, sin invadir privacidad
                  </text>
                  <text x={816} y={216} fontFamily={FONTS.body} fontSize={21} fill={COLORS.textSecondary}>
                    El fin del DigitalPulseStream habilita cierre digital y herencia verificable en $DTK
                  </text>

                  {/* ECG Decay Container */}
                  <rect x={76} y={294} width={W - 152} height={294} rx={26} fill="rgba(3, 14, 28, 0.94)" stroke={isFlat ? `${COLORS.layerAlert}88` : `${COLORS.layerBioTeal}66`} strokeWidth={2.8} />
                  <line x1={100} y1={wy} x2={W - 100} y2={wy} stroke="rgba(158,197,220,0.16)" strokeWidth={1.5} />
                  <polyline points={pts.join(' ')} fill="none" stroke={isFlat ? COLORS.layerAlert : vitality > 0.4 ? COLORS.layerBioTeal : COLORS.layerCommerce} strokeWidth={5} strokeLinecap="round" />

                  {/* Bottom 3 Post-Pulse Continuity Pillars */}
                  {[
                    { t: '0 INVASIÓN DE PRIVACIDAD', d: 'Solo cambia el estado del fish_id pseudonimizado', c: COLORS.layerPhysical, x: 76 },
                    { t: 'CIERRE DE CUENTAS', d: 'Notifica servicios conectados vía pulso verificable', c: COLORS.layerMatrix, x: 642 },
                    { t: 'HERENCIA CRIPTOGRÁFICA', d: 'Libera testamentos y wallets en $DTK a herederos', c: COLORS.layerCommerce, x: 1208 },
                  ].map((pil) => (
                    <g key={pil.t} opacity={0.3 + easeOutCubic(clamp01((p - 0.55) / 0.25)) * 0.7}>
                      <rect x={pil.x} y={616} width={508} height={116} rx={18} fill="rgba(5, 20, 36, 0.94)" stroke={pil.c} strokeWidth={2.2} />
                      <text x={pil.x + 254} y={658} textAnchor="middle" fontFamily={FONTS.mono} fontSize={19} fontWeight={900} fill={pil.c}>
                        {pil.t}
                      </text>
                      <text x={pil.x + 254} y={698} textAnchor="middle" fontFamily={FONTS.body} fontSize={20} fill={COLORS.textPrimary}>
                        {pil.d}
                      </text>
                    </g>
                  ))}
                </>
              );
            })()}
          </svg>
        )}
      </div>

      <WidescreenFooterCard
        label={activeBeat.footerLabel}
        value={activeBeat.footerValue}
        accent={id === 'ep1_s4_pulse_death' ? COLORS.layerBioTeal : scene.accent}
        beatProgress={activeProgress}
        beatLocalFrame={frame - activeBeat.startFrame}
      />
    </AbsoluteFill>
  );
};
