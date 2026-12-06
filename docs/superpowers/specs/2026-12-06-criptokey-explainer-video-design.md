# CRIPTOKEY — Especificación de Diseño del Video Explicativo Animado (3:00, Vertical 9:16)

- **Fecha:** 2026-12-06
- **Versión base de referencia del ecosistema:** `ARCHITECT:v1.0.0` ([CRIPTOKEY-MASTER-PLAN.md](file:///Users/baudelio/Documents/ChatGPT/CRIPTOKEY/docs/CRIPTOKEY-MASTER-PLAN.md), [2026-12-06-criptokey-core-design.md](file:///Users/baudelio/Documents/ChatGPT/CRIPTOKEY/docs/superpowers/specs/2026-12-06-criptokey-core-design.md), [v1.0.0.md](file:///Users/baudelio/Documents/ChatGPT/CRIPTOKEY/docs/architect/v1.0.0.md))
- **Formato de entrega:** Vertical `9:16` Full HD (`1080×1920`, `30 fps`, duración objetivo `180.0 s ± 1.0 s` / `5,400` cuadros), códec `H.264 (yuv420p)` + `AAC 48 kHz` estéreo, optimizado para Reels, Shorts y TikTok.
- **Idioma y narración:** Español de México (`es-MX-DaliaNeural`, voz femenina documental) + banda sonora ambient-tech oceánica procedural + efectos de sonido sincronizados al beat con *sidechain ducking* y normalización `-14 LUFS`.
- **Audiencia objetivo:** Entusiastas y amantes de la tecnología, inversionistas, criptógrafos, biólogos y científicos.
- **Ubicación del subproyecto reproducible:** `/Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video/`
- **Salida MP4 final:** `/Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video/out/criptokey-explainer-9x16.mp4`

---

## 1. Propósito y Principio Rector

Explicar de manera **lineal, progresiva y capa por capa** el funcionamiento completo del ecosistema ciberfísico **CRIPTOKEY** en exactamente **3 minutos**:

1. **Contextualizar desde el segundo cero:** plantear el problema real de la entropía digital aislada, enunciar explícitamente de qué trata el recorrido y explicar la importancia científica, criptográfica, tecnológica y comercial del proyecto.
2. **Construir capa por capa sin saltos lógicos:** Capa 1 (Superficie Física y Biológica) → Capa 2 (Marea Digital, API de Marcas y Seguridad Defensiva) → Capa 3 (Núcleo CRIPTOKEY Rust + WASM y Onda 1 Hz) → Capa 4 (Productos: La Superficie, Las Profundidades 3D Visión Matrix con navegación como pez y ubicación virtual compartible, Stream Digital de Marcas / DaaS y Criptomoneda).
3. **Animaciones creadas específicamente para cada concepto:** cada beat narrado activa una animación dedicada a lo que se está diciendo en ese preciso segundo, evitando diapositivas genéricas o iconos estáticos.
4. **Transiciones físicas continuas:** cada escena conecta con la siguiente mediante un movimiento espacial coherente con el descenso oceánico-digital.

---

## 2. Sistema Visual y Tokens (`video/src/tokens.ts`)

### 2.1 Paleta "Bioluminiscencia Matrix-Oceánica"

| Token | Hex | Uso semántico |
|---|---|---|
| `bgAbyss` | `#020810` | Fondo base profundo |
| `bgDeep` | `#041524` | Gradiente marino y profundidad |
| `surfaceGlass` | `rgba(6, 24, 42, 0.78)` | Tarjetas translúcidas con borde fino |
| `gridLine` | `rgba(0, 229, 255, 0.08)` | Retícula geodésica y sonar |
| `layerPhysical` | `#00E5FF` | Capa 1: Boyas, océano, física planetaria |
| `layerBio` | `#A855F7` | Capa 1/4: Peces FaceCheck, absorción, biología |
| `layerBioTeal` | `#2DD4BF` | Cardúmenes bioluminiscentes y agua dulce/estuarios |
| `layerMatrix` | `#00FF9D` | Capa 2/3/4: Marea digital, extractor 2-char, Core Rust/WASM, Matrix 3D |
| `layerCommerce` | `#FFB800` | Faros portuarios, API de marcas, streams digitales, Radar `physical_only`, DaaS, Criptomoneda |
| `layerAlert` | `#FF3B5C` | PRNG predecible, Honeypots, Krakens, política *fail-closed `503`* |
| `textPrimary` | `#F4FAFF` | Títulos y datos principales (contraste $\ge 12:1$) |
| `textSecondary` | `#9EC5DC` | Subtítulos, etiquetas técnicas y métricas |

### 2.2 Tipografía y Zonas Seguras `9:16` (`1080×1920`)

- **Familias tipográficas (sistema macOS / sans-serif geométrica + monoespaciada técnica):**
  - Display / Títulos: `'SF Pro Display', 'Inter', -apple-system, BlinkMacSystemFont, sans-serif` (pesos `700`–`800`, `52–70 px`).
  - Cuerpo / Etiquetas: `'SF Pro Text', 'Inter', sans-serif` (`28–36 px`).
  - Datos / Hashes / Coordenadas / Fórmulas: `'SF Mono', 'JetBrains Mono', ui-monospace, monospace` (`24–34 px`).
- **Zonas seguras para Reels / Shorts / TikTok (`1080×1920`):**
  - Margen superior reservado (status bar / encabezado app): `0 – 110 px`.
  - **Franja Superior (`y: 110 – 260 px`, `x: 64 – 960 px`):** indicador lineal de progreso por capas (`INTRO`, `CAPA 1`, `CAPA 2`, `CAPA 3`, `CAPA 4`, `VISIÓN`), versión `ARCHITECT:v1.0.0`, LED de pulso `1 Hz` y título breve de la escena.
  - **Escenario Protagonista (`y: 270 – 1400 px`, `x: 48 – 968 px`):** lienzo de `920×1130 px` centrado visualmente con margen derecho extra (`112 px`) para no quedar tapado por botones laterales de Reels/Shorts/TikTok.
  - **Franja Inferior Segura (`y: 1416 – 1616 px`, `x: 64 – 956 px`):** tarjeta translúcida de dato clave / fórmula / micro-resumen técnico, siempre arriba de la zona inferior reservada (`1630 – 1920 px`, `290 px` libres para descripciones y controles de plataforma).

---

## 3. Estructura Lineal, Guion por Beats y Animaciones Dedicadas (`180 s`)

Cada escena se divide en **micro-beats atómicos** (`beatId`). El guion está calibrado en **~460 palabras** (ritmo documental natural en español de México de ~160 palabras/minuto + pausas de respiración y transiciones), de modo que la narración no corra ni quede vacía. El script de audio genera un MP3 por `beatId`, mide su duración real y compila `video/src/timeline.generated.ts`, garantizando sincronización cuadro a cuadro entre voz, animaciones y SFX. La velocidad de locución de `es-MX-DaliaNeural` se calibra automáticamente (rango natural `-8%` a `+12%` + pausas de `0.25–0.50 s`) para que la duración total del video sea **`180.0 s ± 1.0 s` (`5,400` frames a `30 fps`)**.

### Escena 1 — Contexto, Agenda e Importancia (`0:00 – 0:24` | ~24 s | 3 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s1_hook` | *"Casi toda la seguridad digital nace de algoritmos aislados que imitan el azar, pero siempre dejan patrones."* | **Animación 1A (PRNG frágil):** matriz de bits verdes aparentando caos se congela con un barrido rojo (`layerAlert`), revelando una rejilla geométrica periódica y predecible con la etiqueta `PRNG AISLADO = PATRÓN PREDECIBLE`. |
| `s1_agenda` | *"En tres minutos recorreremos CRIPTOKEY capa por capa: naturaleza física, marea digital, núcleo criptográfico y los mundos y negocios que nacen de él."* | **Animación 1B (Torre vertical de 4 capas):** aparece una columna arquitectónica translúcida de 4 niveles apilados verticalmente que se iluminan en secuencia (`1. Física y Biología` → `2. Marea Digital y Marcas` → `3. Core Rust + WASM` → `4. Profundidades, DaaS y Cripto`). |
| `s1_why` | *"Importa porque une oceanografía real, biología humana privada, criptografía verificable e inteligencia comercial en una sola infraestructura viva."* | **Animación 1C (Convergencia de 4 disciplinas):** cuatro órbitas luminosas (Física oceánica, Biología/Privacidad, Criptografía, Negocio) colisionan en el núcleo brillante de **CRIPTOKEY** con `ARCHITECT:v1.0.0`. |

- **Transición 1 → 2 (`Zoom Orbital → Superficie Oceánica`, `18` frames):** cámara acelera verticalmente hacia abajo atravesando una grilla orbital hasta romper el horizonte de olas oceánicas.

---

### Escena 2 — Capa 1: La Superficie Física y Biológica (`0:24 – 0:53` | ~29 s | 4 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s2_buoys` | *"Capa uno: el mundo físico. Las Boyas de NOAA, Open-Meteo y USGS convierten olas, clima y sismos en raíces imposibles de manipular."* | **Animación 2A (Las Boyas):** sección oceánica con olas sinusoidales vivas y 3 boyas georreferenciadas (`NOAA NDBC`, `Open-Meteo`, `USGS`); de cada boya brotan trazas de oleaje, barómetro y sismógrafo que se funden en su hash raíz `BuoyRoot`. |
| `s2_lighthouses` | *"En la costa, Los Faros en puertos UN/LOCODE reciben tráfico AIS y despachos aduanales hasheados sin datos confidenciales."* | **Animación 2B (Faros, Barcos y Aduanas):** faro costero (`MXZLO` / `NLRTM`) girando su haz dorado; siluetas de buques AIS navegan hasta atracar y liberan cápsulas hasheadas (`MARITIME_DROP`, 0 PII) generando anillos expansivos en el agua. |
| `s2_fish` | *"Bajo el mar nadan Los Peces de FaceCheck con HMAC y cero PII: nacen, laten y, ante duplicados, el Master o el más antiguo absorbe al otro."* | **Animación 2C (Cardumen FaceCheck y Absorción):** escudo HMAC disuelve siluetas de rostro/INE en un token `fish_id` hex; nacen peces bioluminiscentes (`birth`) con pulso cardíaco (`heartbeat`); dos peces duplicados convergen, el pez con corona **MASTER** absorbe al otro (`consume`), mostrando los peces absorbidos en su interior y un mini-histograma de verificaciones (`hora / día / semana / mes`). |
| `s2_players` | *"Y Jugadores Sondeadores sellan comercios reales cercanos con firma Ed25519."* | **Animación 2D (Jugadores Sondeadores):** pulso de radar móvil sobre retícula urbana que detecta comercios locales y estampa sobre cada punto un sello verificable `Ed25519`. |

- **Transición 2 → 3 (`Pulso de Faro → Flujo Digital`, `18` frames):** un frente de luz del faro barre de abajo hacia arriba transformando las ondas de agua en carriles luminosos de datos de internet.

---

### Escena 3 — Capa 2: Marea Digital, API de Marcas y Seguridad Defensiva (`0:53 – 1:20` | ~27 s | 4 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s3_tide_brands` | *"Capa dos: la marea digital. GDELT, Wikimedia y una API donde las marcas se registran para exponer sus datos en vivo."* | **Animación 3A (Marea Digital + Portal API de Marcas):** tres corrientes paralelas (`GDELT`, `Wikimedia SSE`, `RSS`) se unen a un **portal API dorado (`BRANDS API`)** donde nodos de marcas se registran y emiten eventos digitales en vivo hacia el torrente. |
| `s3_two_char` | *"Cada evento pasa por SHA3-256 y conservamos solo dos caracteres: un dígito y una letra. Descartamos noventa y seis punto ocho por ciento: es irreversible."* | **Animación 3B (Extractor de 2 Caracteres — animación didáctica estrella):** cadena real de 64 hex `SHA3-256` al centro; un escáner láser verde recorre de izquierda a derecha, atrapa el primer dígito (`0–9`) y la primera letra (`a–f`) —ej. `7f`— mientras los otros **62 caracteres se fragmentan y se disuelven en partículas** con el contador `96.87% DESCARTADO · IRREVERSIBLE`. |
| `s3_ping` | *"Sondas Ping convierten la latencia de grandes redes en mareas y corrientes submarinas."* | **Animación 3C (Sondas Ping → Corrientes):** cables submarinos disparan pings hacia nodos corporativos (`Microsoft`, `Disney`, `Cloudflare`); al subir un medidor `rtt_ms` (`28 ms → 184 ms`), el perfil de marea y las flechas de corriente (`current_knots`) se intensifican en vivo. |
| `s3_kraken` | *"Honeypots defensivos y Krakens alertan caídas reales o simuladas e inyectan entropía defensiva."* | **Animación 3D (Honeypots y Krakens):** tentáculo/pulso coral (`layerAlert`) impacta un nodo señuelo; el sensor destella emitiendo una onda de alerta `KRAKEN_ALERT` (mostrando el badge transparente `is_simulation` cuando es simulacro) y extrae un par defensivo de 2 caracteres. |

- **Transición 3 → 4 (`Embudo Magnético de 2 Caracteres → Reactor Core`, `18` frames):** decenas de pares (`7f`, `0a`, `9c`, `4e`) son succionados hacia el centro en un embudo hexagonal que enciende el núcleo Rust + WASM.

---

### Escena 4 — Capa 3: CRIPTOKEY Core (`ARCHITECT:v1.0.0`, Rust + WASM) (`1:20 – 1:52` | ~32 s | 4 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s4_wave` | *"Capa tres: CRIPTOKEY Core en Rust y WebAssembly bajo Versiones del Arquitecto inmutables. Cada segundo a un hercio viajan ondas geodésicas actualizando cada boya."* | **Animación 4A (Onda Expansiva a 1 Hz):** globo/mapa geodésico con sello `ARCHITECT:v1.0.0` (`spec_sha256`) y reloj exacto latiendo cada `1.0 s`; anillos Haversine (`1,500 km/s`) se expanden desde boyas y faros y, cada vez que un anillo cruza otra boya, su etiqueta de 2 caracteres muta al instante (`7f → 3c → 9a`). |
| `s4_zoom` | *"Tu zoom define la seguridad con Quadkey de sesenta y cuatro bits: ciento veintiocho, doscientos cincuenta y seis, trescientos ochenta y cuatro y quinientos doce bits cara a cara."* | **Animación 4B (Escalera Fractal de Zoom T1 → T4):** cámara hace zoom continuo dividiendo cuadrantes Morton `Quadkey u64` a través de 4 niveles mientras una barra vertical de potencia sube: `T1_ORBIT 128-bit` → `T2_COASTAL 256-bit` → `T3_REEF 384-bit + Argon2id` → `T4_FACE_TO_FACE 512-bit (z=30, <1 mm)`. |
| `s4_stealth` | *"En Modo Sigilo WASM tu cursor y llave nunca salen del navegador, con ZeroizeOnDrop y fail-closed."* | **Animación 4C (Cápsula WASM Sigilo Local):** rastro brillante de micro-cursor se combina dentro de una bóveda local `WASM` separada del servidor por un escudo cortafuegos (`0 BYTES ENVIADOS`); tras forjarse, la memoria se borra (`ZeroizeOnDrop`) y se muestra el interruptor de seguridad `FAIL-CLOSED 503`. |
| `s4_dual` | *"Doble salida: faro público firmado Ed25519 con árbol Merkle on-chain, más wallets BIP-39, BIP-32 y AES-256."* | **Animación 4D (Doble Salida Criptográfica):** el núcleo se divide en dos flujos simétricos: izquierda = **Faro Público** (árbol Merkle `BLAKE3` + sello `Ed25519`), derecha = **Llaves y Wallets** (`BIP-39`, `BIP-32`, `SLIP-0010`, `X25519`, `AES-256`). |

- **Transición 4 → 5 (`Inmersión Submarina Z-Depth`, `20` frames):** al llegar al nivel `z=30`, la cámara perfora la superficie del océano con anillos de sonar y burbujas ascendentes entrando en la perspectiva 3D Matrix.

---

### Escena 5 — Capa 4: Productos, Profundidades Matrix, Navegación como Pez, Ubicación Compartible y DaaS (`1:52 – 2:36` | ~44 s | 5 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s5_surface` | *"Capa cuatro: los productos. La Superficie ofrece mapa mundial vivo y forja segundo a segundo."* | **Animación 5A (La Superficie `v2.0.0`):** interfaz estilizada del mapa oceánico en vivo con dial interactivo de **Forja 1 dígito/seg** atrapando fragmentos al ritmo del reloj `1 Hz`. |
| `s5_depths_fish` | *"En Las Profundidades Matrix 3D, internet es un océano de agua salada, dulce y estuarios. Navegas como un pez guiado por la marea abriendo videos, imágenes, reels y enlaces inesperados que reflejan al mundo físico."* | **Animación 5B (Inmersión 3D Matrix + Pez Navegando por la Marea — momento estrella):** túnel submarino 3D con cascadas de código verde formando arrecifes (*agua salada*), lagunas cyan (*agua dulce*) y *estuarios*; un **pez bioluminiscente** nada en perspectiva guiado por líneas de corriente Matrix entre nodos `https://...`, abriendo a su paso tarjetas flotantes de **Video, Foto, Reel y Enlace** descubiertos por serendipia, mientras una línea de espejo en la parte superior proyecta el mapa físico correspondiente. |
| `s5_share_loc` | *"El sistema te da una latitud y longitud virtual compartible para que otro vea los mismos anuncios digitales: como pasarle tu celular sin pasárselo."* | **Animación 5C (Ubicación Virtual Compartible `(lat, lon)`):** dos smartphones estilizados separados; el Usuario A está en `(20.6534°, -105.2253°)` rodeado de anuncios digitales vivos y envía un pin luminoso `(lat, lon)` en arco hacia el Usuario B; al abrirlo, la pantalla de B hace un *snap* espacial y despliega en espejo los mismos anuncios digitales con la insignia `"Como pasarle tu celular… sin pasárselo"`. |
| `s5_radar` | *"El Radar de Nichos cruza ambos mapas y detecta negocios físicos reales que aún no tienen web."* | **Animación 5D (Radar de Nichos `physical_only`):** dos planos isométricos (Mapa Físico arriba, Mapa Digital abajo) se alinean; los negocios con web brillan en verde y los locales sin presencia digital parpadean en ámbar bajo un barrido de radar `NICHO: physical_only`. |
| `s5_brands_daas` | *"Y Data-as-a-Service entrega el stream digital en vivo de marcas registradas, mapas de calor por Quadkey, Top cinco plazas y API Keys comerciales."* | **Animación 5E (Stream de Marcas + Data-as-a-Service):** panel dinámico mostrando canales de **Stream Digital de Marcas en vivo**, una cuadrícula `Quadkey` con mapa de calor anonimizado, un podio animado **Top 5 Plazas** y tarjetas de `API Key` con alcances (`scopes`). |

- **Transición 5 → 6 (`Ascenso Holográfico de Bloques`, `18` frames):** los streams, firmas y pruebas Merkle ascienden verticalmente ensamblándose en bloques luminosos encadenados.

---

### Escena 6 — Criptomoneda CRIPTOKEY, Open Source y Cierre (`2:36 – 3:00` | ~24 s | 3 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s6_coin` | *"Al final nace la Criptomoneda CRIPTOKEY: consenso y wallets sobre pulsos firmados y pruebas Merkle, con defensa anti-Sybil sin PII."* | **Animación 6A (Criptomoneda `v4.0.0`):** cadena de bloques luminosos conectados por enlaces `Ed25519` + rama Merkle verificada y un escudo anti-Sybil `kyc_id_verified (0 PII)` protegiendo wallets nativas. |
| `s6_opensource` | *"Código abierto Apache dos punto cero, cero datos personales, cero retención de secretos y verificación total."* | **Animación 6B (Open Source Apache-2.0 + 3 Pilares):** emblema `APACHE-2.0` acompañado de tres sellos que se validan secuencialmente: `0 PII` · `0 RETENCIÓN DE SECRETOS` · `VERIFICABLE ON-CHAIN`. |
| `s6_outro` | *"Cuando el planeta entero y el internet vivo laten al mismo segundo para crear verdad criptográfica… eso es CRIPTOKEY."* | **Animación 6C (Gran Cierre — Torre Completa a 1 Hz):** zoom-out épico mostrando la torre vertical completa de las 4 capas de CRIPTOKEY interconectadas y enviando un pulso luminoso a `1 Hz` de base a cima, cerrando con el logotipo **CRIPTOKEY** y `ARCHITECT:v1.0.0`. |

---

## 4. Arquitectura Técnica del Subproyecto `video/`

```text
video/
├── package.json                       # Remotion + React 19 + TypeScript
├── tsconfig.json
├── remotion.config.ts                 # Chrome local + H.264 yuv420p
├── script/
│   └── narration.json                 # Guion estructurado por escena y micro-beat
├── scripts/
│   ├── generate_audio.py              # edge-tts (es-MX-DaliaNeural) + ffprobe + calibración 180s -> timeline.generated.ts
│   ├── generate_soundscape.py         # Síntesis ambient-tech oceánica + SFX por beat + mezcla FFmpeg (-14 LUFS + ducking)
│   └── validate_timeline.py           # Valida duración total 179–181s, 0 clips vacíos, 0 solapes
├── public/
│   └── audio/
│       ├── beats/*.mp3                # Clips individuales por beat (generados)
│       └── master_audio.wav           # Mezcla final voz + música + SFX (referenciada por Remotion)
├── src/
│   ├── index.ts                       # registerRoot
│   ├── Root.tsx                       # Composición CriptoKeyExplainer (1080×1920, 30fps, durationInFrames dinámico)
│   ├── tokens.ts                      # Paleta, tipografía y zonas seguras 9:16
│   ├── timeline.generated.ts          # Tiempos exactos por escena y beat en frames (autogenerado)
│   ├── components/
│   │   ├── AbyssBackground.tsx        # Fondo abisal animado + retícula geodésica + partículas sutiles
│   │   ├── LayerChrome.tsx            # Cabecera segura (progreso 4 capas, ARCHITECT:v1.0.0, pulso 1 Hz, título)
│   │   ├── SafeFooterCard.tsx         # Tarjeta inferior segura (dato clave / fórmula)
│   │   └── SceneTransition.tsx        # Transiciones físicas continuas (orbital, ola, embudo, inmersión, ascenso)
│   ├── scenes/
│   │   ├── Scene01Context.tsx         # Animaciones 1A, 1B, 1C
│   │   ├── Scene02PhysicalLayer.tsx   # Animaciones 2A, 2B, 2C, 2D
│   │   ├── Scene03DigitalLayer.tsx    # Animaciones 3A, 3B, 3C, 3D
│   │   ├── Scene04CoreLayer.tsx       # Animaciones 4A, 4B, 4C, 4D
│   │   ├── Scene05ProductsDepths.tsx  # Animaciones 5A, 5B, 5C, 5D, 5E
│   │   └── Scene06CryptoClosing.tsx   # Animaciones 6A, 6B, 6C
│   └── CriptoKeyVideo.tsx             # Ensamblado lineal de las 6 escenas + pista master_audio.wav
└── out/
    ├── stills/                        # Fotogramas clave PNG para auditoría visual
    └── criptokey-explainer-9x16.mp4   # Entregable final (excluido de git vía .gitignore)
```

### 4.1 Flujo de Datos y Sincronización Determinista

1. `narration.json` define las 6 escenas y sus **23 micro-beats** con texto en español de México y metadatos de SFX.
2. `generate_audio.py` invoca `uvx --from edge-tts edge-tts --voice es-MX-DaliaNeural` para cada beat (con reintentos exponenciales en caso de error de red). Mide la duración exacta en segundos con `ffprobe`.
3. **Calibración automática a `180.0 s`:** si la suma natural de beats + pausas difiere de `180.0 s`, el script calcula el ajuste mínimo de velocidad dentro del rango natural (`-8%` a `+12%`, regenerando con `--rate`) y distribuye las pausas entre beats (`0.25–0.50 s`) y transiciones (`0.35–0.75 s`) hasta quedar exactamente en **`179.5 – 180.5 s` (`5,385 – 5,415` frames)**.
4. `generate_audio.py` emite `video/src/timeline.generated.ts` con `{ fps: 30, totalFrames, scenes: [...], beats: { [beatId]: { startFrame, endFrame, durationFrames, startSec, endSec } } }`.
5. `generate_soundscape.py` lee `timeline.generated.ts` y sintetiza:
   - **Pista de voz continua** posicionando cada MP3 de beat en su `startSec` exacto con precisión de muestra (`48 kHz`).
   - **Música ambient-tech oceánica** (dron armónico en Re dorio, filtro pasa-bajos respirando con el oleaje, arpegio suave en escenas 4–6 y latido subgrave exacto a `1.0 Hz` durante la Escena 4 y el cierre).
   - **Efectos de sonido por beat** (barrido de ola en transiciones, ping sonar al sumergirse en Escena 5, pulso eléctrico al truncar a 2 caracteres en `s3_two_char`, alerta grave en `s3_kraken`, destello cristalino al compartir `(lat, lon)` en `s5_share_loc`).
   - **Mezcla en FFmpeg:** `sidechaincompress` disparado por la voz para atenuar automáticamente la música `-6 dB` mientras Dalia habla, seguido de `loudnorm=I=-14:TP=-1.5:LRA=11` → `video/public/audio/master_audio.wav`.
6. Remotion renderiza cada frame determinísticamente usando el Chrome local (`/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`) a `H.264 (yuv420p)` + `AAC 192 kbps`.

### 4.2 Manejo de Errores y Reglas de Integridad

- **Cero fallos silenciosos en TTS:** si algún beat falla o genera un archivo menor a `2 KB`, `generate_audio.py` falla explícitamente con código distinto de cero.
- **Sin solapamientos ni frases cortadas:** `validate_timeline.py` verifica que `beat[i].endFrame <= beat[i+1].startFrame`, que cada escena contenga íntegramente todos sus beats, y que `totalFrames` esté dentro de `[5370, 5430]` (`179–181 s`).
- **Aislamiento del workspace Rust:** `video/` no altera `Cargo.toml` ni los crates Rust; se agrega `video/node_modules`, `video/out` y `video/public/audio` a `.gitignore` para mantener el repositorio limpio.

---

## 5. Estrategia de Verificación Antes de Entregar

1. **Verificación de tipos y timeline:**
   - `python3 video/scripts/validate_timeline.py` → `0` errores, duración `179–181 s`, `23/23` beats presentes.
   - `cd video && npx tsc --noEmit` → `0` errores TypeScript.
2. **Auditoría visual de fotogramas clave (antes del render final):**
   - Renderizado de **12 stills PNG (`1080×1920`)** cubriendo todas las escenas, animaciones estrella (extractor 2-char, absorción de peces, zoom T1–T4, pez Matrix abriendo reels, ubicación virtual compartible, torre final) y transiciones.
   - Inspección directa de cada PNG confirmando: contraste alto, cero recortes de texto, cero colisiones entre elementos y respeto estricto de zonas seguras Reels/Shorts/TikTok.
3. **Renderizado final y auditoría del MP4:**
   - `npx remotion render src/index.ts CriptoKeyExplainer out/criptokey-explainer-9x16.mp4`
   - Verificación con `ffprobe`: `width=1080`, `height=1920`, `r_frame_rate=30/1`, `pix_fmt=yuv420p`, `codec_name=h264`, audio `aac 48000 Hz stereo`, duración `179.0–181.0 s`, tamaño de archivo saludable.
   - Extracción de fotogramas de control directo desde el MP4 renderizado con `ffmpeg` e inspección visual final.

---

## 6. Nota de Consistencia con el Plan Maestro (Opcional en Implementación)

Las tres capacidades estratégicas enriquecidas durante el diseño de este video —(1) **API de registro para marcas y stream de su información digital**, (2) **navegación como pez guiado por la marea entre URLs/videos/reels reflejando el mundo físico**, y (3) **ubicación virtual compartible `(lat, lon)` ("como pasarle tu celular sin pasárselo")**— se reflejarán fielmente en el video y pueden sincronizarse también en `docs/CRIPTOKEY-MASTER-PLAN.md` si se solicita.
