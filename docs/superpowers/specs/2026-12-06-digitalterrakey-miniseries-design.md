# DigitalTerraKey — Especificación de la Miniserie Documental (4 × 9:00 = 36 min, Horizontal 16:9) & Episodio 1

- **Fecha:** 2026-12-06
- **Marca y moneda nativa:** **DigitalTerraKey** (`$DTK`, `digitalterrakey.com`), versión base `ARCHITECT:v1.0.0`.
- **Formato maestro de la serie:** Horizontal Full HD `16:9` (`1920×1080`, `30 fps`), códec `H.264 (yuv420p)` + `AAC 48 kHz` estéreo, pensado para YouTube, `digitalterrakey.com` y presentaciones ejecutivas/científicas.
- **Voz y audio:** Español de México (`es-MX-DaliaNeural` a ritmo documental sereno) + banda sonora ambient-tech oceánica evolutiva + SFX sincronizados al cuadro (`-14 LUFS`, *sidechain ducking*).
- **Audiencia:** Entusiastas de tecnología, inversionistas, criptógrafos, biólogos, científicos y economistas.

---

## 1. Arquitectura de la Miniserie (4 Episodios × 9:00 = 36:00)

| Episodio | Título | Duración | Foco Temático |
|---|---|---:|---|
| **Episodio 1 *(actual)*** | **El Corazón de la Tierra** | `09:00` (`540 s`, `16,200` frames) | Prólogo, entropía aislada vs. física real, `EARTH ↔ HEART` (`1.0 Hz`), Las Boyas (`NOAA/Open-Meteo/USGS`), Los Faros (`UN/LOCODE`, `Digitraffic AIS`, aduanas `0 PII`), Los Peces FaceCheck (`HMAC`, absorción `Master > Edad`, dieta `h/d/s/m`), **`DigitalPulseStream`** (vida y apagado al morir), Jugadores Sondeadores (`Ed25519`) y **flujo de economía real incrustada con `$DTK`**. |
| **Episodio 2** | *La Marea Viva y los Simbiontes* | `09:00` | Marea digital (`GDELT`, `Wikimedia SSE`, `RSS`), API de marcas, Webhooks y `GET/POST` verificados con auto-enlaces, especies complementarias y simbiontes (`Uber/DiDi/Coca-Cola`), regla de los 2 caracteres (`96.87%` descartado), Sondas Ping y Honeypots/Krakens. |
| **Episodio 3** | *El Arquitecto (Rust + WASM)* | `09:00` | Versiones del Arquitecto (`spec_sha256`), motor de Onda Expansiva a `1.0 Hz` (`1,500 km/s`), escalera fractal `Quadkey u64` (`T1–T4` hasta `z=30`), Modo Sigilo WASM (`ZeroizeOnDrop`, *fail-closed `503`*) y doble salida (Merkle `BLAKE3`/Ed25519 + wallets `BIP-39/32/SLIP-0010/AES-256`). |
| **Episodio 4** | *Los Mundos Vivos y `$DTK`* | `09:00` | La Superficie (`v2.0.0`), cables submarinos × galaxias web en Matrix 3D, primera persona (`🦅 Ave · 🚶 Humano · 🐟 Pez`), ubicación virtual compartible `(lat, lon)`, Mercaditos Digitales en `$DTK`, Encuestas vivas (`6` distribuciones probabilísticas `0 PII`), Radar `physical_only`, DaaS, economía circular `$DTK` y Apache-2.0. |

---

## 2. Sistema Visual Widescreen `16:9` (`1920×1080`)

- **Lienzo `1920×1080`:**
  - **Franja Superior (`y: 28–112 px`, `x: 64–1856 px`):** insignia `EP. 01/04 · EL CORAZÓN DE LA TIERRA`, barra lineal de 5 actos (`ACT 1`..`ACT 5`), reloj `1.0 Hz` vivo, `ARCHITECT:v1.0.0`, reloj de episodio (`00:00 / 09:00`) y título del acto.
  - **Escenario Panorámico (`y: 132–916 px`, `x: 64–1856 px` → `1792×784 px`):** espacio amplio de doble columna / vista panorámica para animaciones científicas detalladas, trazas de telemetría reales, mapas costeros y flujos económicos sin amontonamiento.
  - **Franja Inferior Editorial (`y: 932–1048 px`, `x: 64–1856 px`):** tarjeta glassmórfica con el dato técnico/fórmula activa, disciplina destacada y barra de progreso del micro-beat actual.

---

## 3. Guion y Coreografía Visual del Episodio 1 (`09:00` = `540 s`, 5 Actos, 24 Micro-Beats)

### Acto 1 — Prólogo, `EARTH ↔ HEART`, Mapa de la Serie e Importancia (`0:00 – 1:48` | ~108 s | 5 beats)
1. `ep1_s1_paradox`: Demostración del límite matemático de un PRNG aislado en silicio (semilla fija → período y patrón oculto en cuadrícula 16×10).
2. `ep1_s1_thermodynamics`: Contraste lado a lado (16:9 split screen): izquierda = chip predecible; derecha = caos físico real del planeta (olas oceánicas, presión atmosférica, sismos y tráfico vivo imposible de predecir).
3. `ep1_s1_earth_heart`: Anagrama cinético panorámico **`E A R T H` ↔ `H E A R T`** sobre el globo latiendo exactamente a `1.0 Hz`, expandiéndose al logotipo **DigitalTerraKey** (`$DTK` · `digitalterrakey.com`).
4. `ep1_s1_miniseries`: Mapa horizontal de los **4 episodios de la miniserie** (`EP.1 Corazón de la Tierra` → `EP.2 Marea y Simbiontes` → `EP.3 Arquitecto Rust/WASM` → `EP.4 Mundos Vivos y $DTK`), iluminando el Episodio 1 activo.
5. `ep1_s1_audiences`: Por qué importa para 4 disciplinas en pantalla panorámica: Oceanógrafos/Científicos · Biólogos (`0 PII`) · Criptógrafos (`BLAKE3/Ed25519`) · Economistas e Inversionistas (`$DTK`).

### Acto 2 — Las Boyas: Raíces Físicas del Planeta (`1:48 – 3:44` | ~116 s | 5 beats)
6. `ep1_s2_intro`: Mapa oceánico panorámico revelando las 4 redes reales de sensores físicos anclados al planeta (`NOAA NDBC`, `NOAA CO-OPS`, `Open-Meteo/METAR`, `USGS Earthquakes`).
7. `ep1_s2_noaa_buoys`: Enfoque detallado sobre **NOAA NDBC + BuoyCAM**: altura/período de ola, temperatura superficial, presión y hash de cámara marina convirtiéndose en telemetría viva.
8. `ep1_s2_tide_meteo_usgs`: Tres columnas en vivo mostrando **NOAA CO-OPS** (nivel de marea), **Open-Meteo/METAR** (cobertura continental de viento y presión) y **USGS** (magnitud sísmica y profundidad como pulsos geofísicos impredecibles).
9. `ep1_s2_buoy_root`: Paso a paso criptográfico de **`BuoyRoot`**: cómo `buoy_id || observed_at_ms || raw_telemetry_bytes` entra en `BLAKE3("DTK:ARCH:v1:BUOY_ROOT" || ...)` formando una raíz física imposible de falsificar.
10. `ep1_s2_resilience`: Resiliencia ante fallas reales: timeout `5 s`, backoff exponencial y *circuit breakers* aislados por boya para que ningún sensor caído detenga el pulso global.

### Acto 3 — Los Faros, Barcos AIS y Aduanas 0 PII (`3:44 – 5:22` | ~98 s | 4 beats)
11. `ep1_s3_unlocode`: Mapa portuario panorámico con los 6 **Faros reales `UN/LOCODE`** (`MXZLO` Manzanillo, `MXVER` Veracruz, `USLAX` Los Ángeles, `NLRTM` Róterdam, `SGSIN` Singapur, `FIHEL` Helsinki) girando sus haces dorados.
12. `ep1_s3_ais_live`: Conector abierto **Digitraffic Marine AIS**: buques reales enviando latitud, longitud, rumbo y velocidad, asignados dinámicamente al faro más cercano.
13. `ep1_s3_customs_hash`: Trazado completo de **atraque aduanal `0 PII`** (`POST /v1/lighthouses/{id}/dock`): un pedimento o manifiesto pasa por hash `SHA3-256` + extracción de **2 caracteres (`MARITIME_DROP`)**; ningún dato comercial o de importador entra al servidor.
14. `ep1_s3_lighthouse_wave`: Al atracar un barco o despacho aduanal, el Faro dispara una **onda expansiva geodésica** sobre el océano integrando comercio marítimo global en el pulso del segundo actual.

### Acto 4 — Los Peces (FaceCheck), Absorción y `DigitalPulseStream` (`5:22 – 7:46` | ~144 s | 6 beats)
15. `ep1_s4_hmac_privacy`: Arquitectura de privacidad en 2 paneles (`LFPDPPP / GDPR`): a la izquierda **FaceCheck** valida rostro e INE localmente; en el centro **barrera `HMAC-SHA256`**; a la derecha **DigitalTerraKey** recibe únicamente `fish_id` hex de 64 chars (`0 fotos`, `0 vectores`, `0 INE`) rechazando campos desconocidos (`deny_unknown_fields`).
16. `ep1_s4_birth_heartbeat`: Nacimiento (`birth`) y latidos (`heartbeat`) pseudonimizados tejiéndose en la fotografía criptográfica de cada segundo (`bio_snapshot_receipts`), consultables por fecha y nivel `kyc_id_verified`.
17. `ep1_s4_consume_rules`: Simulación paso a paso de **absorción biológica (`consume`)** ante registros duplicados de una misma persona: demostración de ambos casos —**`Master siempre gana`** aunque sea más joven, y a igualdad de estatus **`gana el pez más antiguo`** (`born_at_ms`).
18. `ep1_s4_lineage_diet`: Vista interior del pez ganador mostrando los **"peces absorbidos adentro"** (`consumed_fish`) y el panel analítico de su **"comida de verificaciones"** agregada por **hora, día, semana y mes**.
19. `ep1_s4_pulse_alive`: Nacimiento del **`DigitalPulseStream`**: visualización de la señal cardíaca digital luminosa de un ser humano fluyendo en armonía con el pulso del planeta.
20. `ep1_s4_pulse_death`: Clímax humano y científico: cuando una persona muere, su **`DigitalPulseStream`** se atenúa latido a latido hasta apagarse por completo, permitiendo verificar digitalmente y con **cero invasión de privacidad** cuándo dejó de latir una vida y activar protocolos de continuidad o herencia criptográfica.

### Acto 5 — Jugadores Sondeadores, Economía Real Incrustada en `$DTK` y Avance Ep. 2 (`7:46 – 9:00` | ~74 s | 4 beats)
21. `ep1_s5_player_probes`: Comparativa lado a lado de **Jugadores Sondeadores** (`anonymous_digital` vs. `facecheck_kyc_verified`) escaneando comercios reales sin guardar historial GPS y estampando `SignedPlaceBeacon` (`Hash + Ed25519`).
22. `ep1_s5_real_economy_in`: Flujo panorámico de **cómo entra y se incrusta la economía real**: aduanas portuarias de Los Faros, negocios de calle sondeados, emprendedores saliendo de WhatsApp hacia mercados vivos y marcas registradas fluyen al motor económico.
23. `ep1_s5_dtk_currency`: **`$DTK` como moneda de cambio nativa del sistema**: toda compra en mercaditos, recompensa por sondeo, anuncio geolocalizado, stream comercial y liquidación ligada al `DigitalPulseStream` opera y se liquida nativamente en **`$DTK`** sobre pulsos firmados y pruebas Merkle.
24. `ep1_s5_ep2_bridge`: Cierre de Episodio 1 con la Capa 1 completa latiendo a `1.0 Hz` y transición anunciando el **Episodio 2: *La Marea Viva, Webhooks Verificados y los Simbiontes***.

---

## 4. Arquitectura de Código Multi-Episodio en `video/`

```text
video/
├── script/
│   ├── narration.json                 # Video 9:16 (existente, intacto)
│   └── ep01/narration.json            # Episodio 1 (09:00, 16:9, 24 beats)
├── scripts/
│   ├── generate_audio.py              # Soporta --episode ep01 (default: legacy 9:16)
│   ├── validate_timeline.py           # Soporta --episode ep01
│   ├── generate_soundscape.py         # Soporta --episode ep01 (9:00 ambient-tech score + SFX)
│   └── render_stills.mjs              # Soporta --episode ep01 --comp DigitalTerraKeyEp01
├── public/audio/ep01/
│   ├── beats/*.mp3
│   ├── timeline.json
│   └── master_audio.wav
└── src/
    ├── Root.tsx                       # Registra DigitalTerraKeyExplainer (9:16) y DigitalTerraKeyEp01 (16:9)
    └── series/
        ├── shared/
        │   ├── Tokens16x9.ts
        │   ├── WidescreenAbyssBackground.tsx
        │   ├── WidescreenChrome.tsx
        │   ├── WidescreenFooterCard.tsx
        │   └── WidescreenTransition.tsx
        └── ep01/
            ├── timeline.generated.ts
            ├── Episode01Video.tsx
            └── scenes/
                ├── Ep1Act1Prologue.tsx
                ├── Ep1Act2Buoys.tsx
                ├── Ep1Act3Lighthouses.tsx
                ├── Ep1Act4FishPulse.tsx
                └── Ep1Act5EconomyBridge.tsx
```

---

## 5. Verificación Obligatoria Antes de Entregar

1. `python3 video/scripts/validate_timeline.py --episode ep01 --check-master` → `5` actos, `24` beats, duración `538.0–542.0 s` (`16,140–16,260` frames), `48 kHz` estéreo limpio.
2. `cd video && npx tsc --noEmit` → `0` errores TypeScript (sin romper la composición `9:16` existente).
3. Auditoría visual de **12 fotogramas PNG `1920×1080`** cubriendo los 5 actos y animaciones clave antes del render final.
4. Render completo a `/Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video/out/digitalterrakey-ep01-el-corazon-de-la-tierra-16x9.mp4`, verificación `ffprobe` + `volumedetect` + extracción de fotogramas de control del MP4 final.
