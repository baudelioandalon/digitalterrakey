# DigitalTerraKey — Especificación de Diseño del Video Explicativo Animado (6:00, Vertical 9:16)

- **Fecha:** 2026-12-06
- **Marca oficial del video:** **DigitalTerraKey** (`DTK`, `digitalterrakey.com`), con el eje conceptual **`DigitalPulseStream`** y el motivo visual **`EARTH ↔ HEART`** (el corazón vivo de la Tierra latiendo a `1 Hz`).
- **Base arquitectónica del ecosistema:** `ARCHITECT:v1.0.0` ([CRIPTOKEY-MASTER-PLAN.md](file:///Users/baudelio/Documents/ChatGPT/CRIPTOKEY/docs/CRIPTOKEY-MASTER-PLAN.md), [2026-12-06-criptokey-core-design.md](file:///Users/baudelio/Documents/ChatGPT/CRIPTOKEY/docs/superpowers/specs/2026-12-06-criptokey-core-design.md), [v1.0.0.md](file:///Users/baudelio/Documents/ChatGPT/CRIPTOKEY/docs/architect/v1.0.0.md)) + las capacidades estratégicas definidas durante el diseño (*API de registro/stream para marcas*, *navegación como pez guiado por la marea*, *ubicación virtual compartible `(lat, lon)`* y *`DigitalPulseStream` con detección del fin de pulso sin PII*).
- **Formato de entrega:** Vertical `9:16` Full HD (`1080×1920`, `30 fps`, duración objetivo `360.0 s ± 2.0 s` / `10,800` cuadros), códec `H.264 (yuv420p)` + `AAC 48 kHz` estéreo, optimizado para formatos verticales largos (TikTok, YouTube móvil, Reels, demos en teléfono/tablet).
- **Idioma y narración:** Español de México (`es-MX-DaliaNeural`, voz femenina documental) + banda sonora ambient-tech oceánica procedural + efectos de sonido sincronizados al beat con *sidechain ducking* y normalización `-14 LUFS`.
- **Audiencia objetivo:** Entusiastas y amantes de la tecnología, inversionistas, criptógrafos, biólogos y científicos.
- **Ubicación del subproyecto reproducible:** `/Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video/`
- **Salida MP4 final:** `/Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video/out/digitalterrakey-explainer-9x16.mp4`

---

## 1. Propósito, Duración (6:00) y Principio Rector

Un mini-documental animado de **6 minutos exactos (`360 s`)** da el equilibrio perfecto entre profundidad y retención: otorga **12 a 24 segundos a cada concepto estrella** para que biólogos, científicos, criptógrafos, tecnólogos e inversionistas absorban cada capa sin apresurar una sola idea ni caer en relleno.

1. **Contextualizar desde el segundo cero:** plantear el límite matemático de la entropía digital aislada, revelar el espíritu de **DigitalTerraKey** (`EARTH ↔ HEART` latiendo a `1 Hz`), anunciar explícitamente la ruta lineal de 4 capas y mostrar su importancia multidisciplinaria.
2. **Construir capa por capa sin saltos:** Capa 1 (Superficie Física y Biológica + `DigitalPulseStream`) → Capa 2 (Marea Digital, API de Marcas, Regla de 2 Caracteres, Ping y Krakens) → Capa 3 (Núcleo Rust + WASM, Onda `1 Hz`, Zoom `T1`–`T4` y Doble Salida) → Capa 4 (La Superficie, Profundidades 3D Matrix, Navegar como Pez por la Marea, Ubicación Virtual Compartible `(lat, lon)`, Radar `physical_only`, Stream de Marcas / DaaS) → Criptomoneda `$DTK`, Open Source Apache-2.0 y Gran Cierre.
3. **Animaciones creadas específicamente para lo que se está narrando:** cada uno de los **28 micro-beats** activa su propia coreografía visual construida para ilustrar exactamente ese mecanismo o fenómeno.
4. **Transiciones físicas continuas:** cada escena enlaza con la siguiente mediante un movimiento espacial coherente con el descenso desde órbita hacia el océano, el núcleo y las profundidades 3D Matrix.

---

## 2. Sistema Visual y Tokens (`video/src/tokens.ts`)

### 2.1 Paleta "Bioluminiscencia Matrix-Oceánica"

| Token | Hex | Uso semántico |
|---|---|---|
| `bgAbyss` | `#020810` | Fondo base profundo |
| `bgDeep` | `#041524` | Gradiente marino y profundidad |
| `surfaceGlass` | `rgba(6, 24, 42, 0.80)` | Tarjetas translúcidas con borde fino |
| `gridLine` | `rgba(0, 229, 255, 0.08)` | Retícula geodésica y sonar |
| `layerPhysical` | `#00E5FF` | Capa 1: Boyas, océano, física planetaria |
| `layerBio` | `#A855F7` | Capa 1/4: Peces FaceCheck, `DigitalPulseStream`, absorción |
| `layerBioTeal` | `#2DD4BF` | Cardúmenes bioluminiscentes, agua dulce y estuarios |
| `layerMatrix` | `#00FF9D` | Capa 2/3/4: Marea digital, extractor 2-char, Core Rust/WASM, Matrix 3D |
| `layerCommerce` | `#FFB800` | Faros portuarios, API de marcas, ubicación compartible, Radar `physical_only`, DaaS, `$DTK` |
| `layerAlert` | `#FF3B5C` | PRNG predecible, Honeypots, Krakens, fin de pulso, *fail-closed `503`* |
| `textPrimary` | `#F4FAFF` | Títulos y datos principales (contraste $\ge 12:1$) |
| `textSecondary` | `#9EC5DC` | Subtítulos, etiquetas técnicas y métricas |

### 2.2 Tipografía y Zonas Seguras `9:16` (`1080×1920`)

- **Familias tipográficas:**
  - Display / Títulos: `'SF Pro Display', 'Inter', -apple-system, BlinkMacSystemFont, sans-serif` (`700`–`800`, `50–68 px`).
  - Cuerpo / Etiquetas: `'SF Pro Text', 'Inter', sans-serif` (`28–36 px`).
  - Datos / Hashes / Coordenadas / Fórmulas: `'SF Mono', 'JetBrains Mono', ui-monospace, monospace` (`24–34 px`).
- **Zonas seguras para plataformas verticales (`1080×1920`):**
  - Margen superior reservado: `0 – 110 px`.
  - **Franja Superior (`y: 110 – 260 px`, `x: 64 – 960 px`):** indicador lineal de progreso (`INTRO`, `CAPA 1`, `CAPA 2`, `CAPA 3`, `CAPA 4`, `FUTURO`), versión `ARCHITECT:v1.0.0`, LED `1 Hz` y título breve.
  - **Escenario Protagonista (`y: 270 – 1400 px`, `x: 48 – 968 px`):** lienzo de `920×1130 px` con margen derecho libre (`112 px`) para evitar solaparse con botones laterales.
  - **Franja Inferior Segura (`y: 1416 – 1616 px`, `x: 64 – 956 px`):** tarjeta translúcida de dato/fórmula clave, respetando los últimos `290 px` inferiores libres para controles y descripciones.

---

## 3. Estructura Lineal, Guion por Beats y Animaciones Dedicadas (`6:00` / `360 s`)

El guion está calibrado en **~885 palabras** distribuidas en **6 escenas y 28 micro-beats** (ritmo documental sereno en español de México de ~155 palabras/minuto + pausas de respiración `0.35 s` + transiciones continuas). `generate_audio.py` genera un MP3 por `beatId` con `es-MX-DaliaNeural`, mide su duración real con `ffprobe` y calibra suavemente `--rate` (rango natural `-6%` a `+10%`) + pausas hasta clavar **`360.0 s ± 2.0 s` (`10,800` frames a `30 fps`)**.

### Escena 1 — Contexto, `EARTH ↔ HEART`, Agenda e Importancia (`0:00 – 0:52` | ~52 s | 4 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s1_hook` | *"Casi toda la seguridad digital del mundo moderno depende de algoritmos encerrados en silicio que simulan el azar. Pero ningún algoritmo determinista puede crear entropía verdadera: tarde o temprano, toda máquina aislada revela patrones."* | **Animación 1A (PRNG frágil):** nube de bits verdes simulando aleatoriedad se congela bajo un escáner coral (`layerAlert`), exponiendo una rejilla geométrica periódica repetitiva (`PRNG AISLADO = PATRÓN PREDECIBLE`). |
| `s1_earth_heart` | *"Por eso nace DigitalTerraKey: un sistema que une el misterio vivo de los océanos, la criptografía más estricta y un puente real entre el mundo físico y el digital, latiendo a un hercio como el corazón de la Tierra."* | **Animación 1B (Anagrama `EARTH ↔ HEART` → `DigitalTerraKey`):** tipografía cinética donde las 5 letras **`E A R T H`** se desprenden en órbita luminosa y se reordenan en **`H E A R T`** pulsando exactamente a `1 Hz`, expandiéndose hasta revelar el logotipo **DigitalTerraKey**. |
| `s1_agenda` | *"En los próximos seis minutos vamos a recorrer su arquitectura de manera lineal, capa por capa: primero el planeta físico y biológico, después la marea digital viva, luego su núcleo criptográfico, y por último los mundos y negocios que brotan de él."* | **Animación 1C (Torre vertical de 4 capas):** columna arquitectónica translúcida de 4 pisos (`1. Física y Biología` → `2. Marea Digital y Marcas` → `3. Core Rust + WASM` → `4. Profundidades, DaaS y $DTK`) iluminándose escalón por escalón. |
| `s1_importance` | *"¿Por qué importa este proyecto? Porque por primera vez, oceanografía real, biología humana privada, criptografía verificable e inteligencia comercial convergen en una misma infraestructura abierta."* | **Animación 1D (Convergencia de 4 disciplinas):** cuatro órbitas luminosas (Océano/Física, Biología/Privacidad, Criptografía, Comercio/Datos) convergen en un solo núcleo dorado-emerald `ARCHITECT:v1.0.0`. |

- **Transición 1 → 2 (`Zoom Orbital → Superficie Oceánica`, `21` frames):** cámara desciende en aceleración vertical atravesando la retícula orbital hasta romper la línea del horizonte marino.

---

### Escena 2 — Capa 1: La Superficie Física, Biológica y el `DigitalPulseStream` (`0:52 – 2:00` | ~68 s | 6 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s2_buoys` | *"Capa uno: el mundo físico real. Todo comienza en el mar con Las Boyas: estaciones reales de NOAA, Open-Meteo y USGS que miden olas, mareas, presión barométrica y sismos. Son raíces físicas imposibles de controlar."* | **Animación 2A (Las Boyas):** océano vivo con olas sinusoidales y 3 boyas georreferenciadas (`NOAA NDBC`, `Open-Meteo`, `USGS`) proyectando trazas reales de oleaje, barómetro y sismógrafo que se funden en su hash raíz `BuoyRoot`. |
| `s2_lighthouses` | *"En la costa están Los Faros, anclados a puertos reales UN/LOCODE. Cuando barcos en tráfico marítimo AIS atracan o reportan despachos aduanales hasheados —siempre sin datos comerciales confidenciales—, cada arribo dispara una onda nueva."* | **Animación 2B (Faros, Barcos y Aduanas):** faro portuario (`MXZLO` / `NLRTM`) girando su haz dorado; buques AIS navegan hasta atracar y sueltan cápsulas hasheadas (`MARITIME_DROP · 0 PII`) disparando anillos concéntricos. |
| `s2_fish_privacy` | *"Y bajo la superficie nadan Los Peces de FaceCheck. Cada persona se pseudonimiza antes de entrar mediante HMAC: DigitalTerraKey jamás recibe ni guarda fotos faciales, claves de INE ni vectores biométricos."* | **Animación 2C (Escudo HMAC Zero-PII):** un perfil humano con rostro/INE cruza una barrera criptográfica `HMAC-SHA256`; los datos personales se disuelven por completo y del otro lado emerge un pez bioluminiscente identificado solo por un `fish_id` hexadecimal. |
| `s2_fish_consume` | *"En este océano, cada enrolamiento es un nacimiento y cada verificación es un latido. Si una persona tiene dos registros duplicados ocurre una absorción biológica: el pez Master siempre gana, o prevalece el más antiguo, guardando adentro su linaje y su dieta de verificaciones por hora, día, semana o mes."* | **Animación 2D (Nacimiento, Latido y Absorción `consume`):** destello de `birth`, pulso de `heartbeat` y encuentro de dos peces duplicados; el pez con corona **MASTER** absorbe al duplicado, volviéndose translúcido para mostrar los peces absorbidos en su interior y un gráfico animado de "comida" (`h / d / s / m`). |
| `s2_pulse_death` | *"Cada ser humano construye así su propio DigitalPulseStream. Mientras vivimos, ese pulso brilla en la corriente; pero cuando morimos, nuestro pulso digital se va atenuando hasta apagarse, permitiendo saber digitalmente y sin invadir privacidad cuándo una vida dejó de latir."* | **Animación 2E (`DigitalPulseStream` — Vida y Apagado del Pulso):** una curva luminosa estilo ECG acompaña a un pez vivo pulsando en violeta-cyan; gradualmente su amplitud disminuye latido a latido (`ACTIVE → FADING → FLATLINE`), la luz del pez se disuelve en partículas hacia el abismo y queda una marca criptográfica verificable `PULSE ENDED · 0 PII`. |
| `s2_players` | *"Finalmente, Jugadores Sondeadores recorren calles reales y sellan cada negocio cercano con su hash y firma digital Ed25519."* | **Animación 2F (Jugadores Sondeadores):** pulso de radar móvil sobre retícula urbana detectando locales reales y estampando sobre cada punto un sello verde `Ed25519`. |

- **Transición 2 → 3 (`Pulso de Faro → Cascada Digital`, `21` frames):** un frente de luz del faro barre verticalmente transformando las ondas oceánicas en corrientes digitales de internet.

---

### Escena 3 — Capa 2: La Marea Digital Viva, API de Marcas y Seguridad Defensiva (`2:00 – 2:56` | ~56 s | 5 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s3_tide` | *"Capa dos: la marea digital viva. Noticias globales de GDELT, ediciones por segundo de Wikimedia EventStreams, feeds RSS geolocalizados y cuentas ancladas a coordenadas reales fluyen sin pausa sobre el mapa."* | **Animación 3A (Torrente de la Marea Digital):** cuatro carriles luminosos en paralelo (`GDELT`, `Wikimedia SSE`, `RSS`, `Geo Accounts`) inyectando micro-paquetes geolocalizados sobre un mapa base oscuro. |
| `s3_brands_api` | *"Además, exponemos una API abierta para que las marcas se registren y puedan conectarnos sus propios datos digitales, sumándose al flujo vivo del ecosistema de forma segura y estructurada."* | **Animación 3B (Portal API de Registro de Marcas):** puerta API dorada (`BRANDS REGISTER API`) donde nodos de marcas se autentican, validan su esquema y envían flujos en vivo hacia la marea digital. |
| `s3_two_char` | *"Aquí ocurre el filtro criptográfico clave: cada evento pasa por SHA3-256, pero extraemos únicamente dos caracteres —el primer dígito decimal y la primera letra hexadecimal— descartando más del noventa y seis punto ocho por ciento del hash. Reconstruir la fuente original a la inversa es matemáticamente imposible."* | **Animación 3C (Extractor de 2 Caracteres — animación didáctica estrella):** cadena real de 64 caracteres `SHA3-256` en primer plano; un escáner láser verde recorre de izquierda a derecha, resalta el primer dígito (`0–9`) y la primera letra (`a–f`) —ej. `7f`— mientras los otros **62 caracteres se desintegran en partículas** con el indicador `96.87% DESCARTADO · BLAKE3 + HKDF SIN SESGO`. |
| `s3_ping` | *"En paralelo, sondas Ping miden la latencia real en milisegundos hacia redes gigantes como Microsoft, Disney o Cloudflare: a mayor latencia, más alta sube la marea y más intensa corre la corriente submarina."* | **Animación 3D (Sondas Ping → Corrientes):** cables submarinos disparan pings hacia nodos (`Microsoft`, `Disney`, `Cloudflare`); al subir `rtt_ms` (`24 ms → 192 ms`), el perfil de ola y las flechas vectoriales de corriente (`current_knots`) aceleran en tiempo real. |
| `s3_kraken` | *"Y si un atacante golpea nuestros honeypots defensivos o cae una gran región de internet, despierta un Kraken: dispara alertas vivas —siempre distinguiendo simulacros explícitos— e inyecta entropía defensiva."* | **Animación 3E (Honeypots y Krakens):** tentáculo/pulso coral (`layerAlert`) golpea un nodo señuelo; el sensor activa una alerta `KRAKEN_ALERT` en el mapa (mostrando el badge `is_simulation` cuando es simulacro) y extrae un par defensivo de 2 caracteres. |

- **Transición 3 → 4 (`Embudo Magnético de 2 Caracteres → Reactor Core`, `21` frames):** decenas de pares (`7f`, `0a`, `9c`, `4e`) convergen magnéticamente en un embudo hexagonal que enciende el núcleo Rust + WASM.

---

### Escena 4 — Capa 3: `DigitalTerraKey Core` (`ARCHITECT:v1.0.0`, Rust + WASM) (`2:56 – 4:02` | ~66 s | 5 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s4_architect` | *"Capa tres: el núcleo compilado en Rust y WebAssembly bajo Versiones del Arquitecto inmutables. Cada regla matemática lleva su huella SHA-256 incrustada en el binario para garantizar trazabilidad histórica exacta."* | **Animación 4A (Arquitectura Rust + WASM & `ARCHITECT:v1.0.0`):** núcleo hexagonal dividido en `Rust Native` y `WASM32` sellado con el bloque inmutable `ARCHITECT:v1.0.0` y su huella `spec_sha256` verificándose en ambos lados. |
| `s4_wave` | *"Cada segundo exacto —a un hercio— nacen ondas expansivas geodésicas a mil quinientos kilómetros por segundo desde boyas y faros. Al cruzar otra boya, su dígito vivo de dos caracteres se recalcula al instante."* | **Animación 4B (Onda Expansiva Haversine a 1 Hz):** mapa geodésico latiendo cada `1.0 s`; anillos luminosos (`1,500 km/s`) se expanden desde boyas y faros y, al tocar nodos vecinos, sus etiquetas de 2 caracteres mutan en cadena (`7f → 3c → 9a`). |
| `s4_zoom` | *"En este mapa, tu nivel de zoom determina tu nivel de seguridad usando un Quadkey de sesenta y cuatro bits hasta nivel treinta: desde órbita con ciento veintiocho bits, costa con doscientos cincuenta y seis, arrecife con trescientos ochenta y cuatro y Argon2id, hasta precisión milimétrica cara a cara con quinientos doce bits de margen post-cuántico."* | **Animación 4C (Escalera Fractal de Zoom `T1 → T4`):** zoom continuo subdividiendo cuadrantes Morton `Quadkey u64` a través de los 4 niveles mientras sube la barra de potencia criptográfica: `T1_ORBIT 128-bit` → `T2_COASTAL 256-bit` → `T3_REEF 384-bit + Argon2id` → `T4_FACE_TO_FACE 512-bit (z=30, <1 mm)`. |
| `s4_stealth` | *"En Modo Sigilo Local dentro de WebAssembly, la micro-trayectoria impredecible de tu cursor, tu coordenada y tu llave se calculan solo en tu navegador, jamás viajan al servidor y se borran con ZeroizeOnDrop. Si faltara entropía, el sistema responde fail-closed quinientos tres."* | **Animación 4D (Cápsula WASM Sigilo Local & Fail-Closed):** rastro sub-píxel del cursor entra en una bóveda `WASM LOCAL` separada de la nube por un cortafuegos (`0 BYTES ENVIADOS`); tras emitir la llave, los bytes se limpian a `0x00` (`ZeroizeOnDrop`) y se muestra el seguro `503 ENTROPY_HALTED`. |
| `s4_dual` | *"Así obtenemos una doble salida criptográfica: un faro público encadenado con firma Ed25519 y árbol Merkle BLAKE3 verificable on-chain, más llaves listas para BIP-39, wallets HD BIP-32, SLIP-0010 y AES-256."* | **Animación 4E (Doble Salida Criptográfica):** bifurcación simétrica desde el núcleo: izquierda = **Faro Público** (árbol Merkle `BLAKE3` + sello `Ed25519`), derecha = **Llaves y Wallets** (`BIP-39`, `BIP-32`, `SLIP-0010`, `X25519`, `AES-256`). |

- **Transición 4 → 5 (`Inmersión Submarina Z-Depth`, `24` frames):** al llegar a `z=30`, la cámara perfora la superficie oceánica con anillos de sonar y burbujas ascendentes entrando en la dimensión submarina 3D Matrix.

---

### Escena 5 — Capa 4: Productos, Profundidades Matrix, Pez en la Marea, Ubicación Compartible y DaaS (`4:02 – 5:18` | ~76 s | 5 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s5_surface` | *"Capa cuatro: todo lo que cobra vida sobre este motor. En La Superficie, un mapa mundial en vivo reúne boyas, faros, cardúmenes, alertas Kraken y una forja interactiva eligiendo un dígito por segundo o con zoom libre."* | **Animación 5A (La Superficie `v2.0.0`):** interfaz estilizada del mapa mundial vivo con nodos activos y un dial de **Forja 1 dígito/seg** capturando fragmentos al compás exacto de `1 Hz`. |
| `s5_depths_ecosystem` | *"Al sumergirte en Las Profundidades con visión Matrix en tres dimensiones, internet entero aparece como un océano biológico: agua salada para la web pública, agua dulce para redes curadas, estuarios de APIs, arrecifes de coral y fosas abisales de grandes bases de datos."* | **Animación 5B (Las Profundidades 3D Matrix — Ecosistemas Marinos):** túnel submarino 3D con lluvia de caracteres Matrix modelando relieves etiquetados: *Agua Salada* (arrecifes de coral verde), *Agua Dulce* (lagunas turquesa curadas), *Estuarios* (puentes API) y *Fosas Abisales* (bases de datos profundas). |
| `s5_fish_serendipity` | *"Y aquí ocurre algo fascinante: puedes navegar como un pez dejándote guiar por la marea entre las URLs de todo internet, abriendo videos, imágenes, reels o enlaces que ni siquiera estabas buscando, mientras cada descubrimiento sigue reflejando al mundo físico dentro del mundo digital."* | **Animación 5C (Navegar como Pez por la Marea — momento estrella):** cámara acompaña a un **pez bioluminiscente** deslizándose por corrientes luminosas entre nodos `https://...`; a su paso florecen tarjetas holográficas de **Video, Imagen, Reel y Enlace** descubiertos por serendipia pura, mientras en la parte superior una línea de espejo proyecta en paralelo la geografía del mundo físico. |
| `s5_share_loc` | *"Además, el sistema te da una ubicación virtual de latitud y longitud que puedes compartir con cualquiera. Esa persona se para exactamente donde tú estás y ve los mismos anuncios digitales de ese lugar: prácticamente como pasarle tu celular sin pasárselo."* | **Animación 5D (Ubicación Virtual Compartible `(lat, lon)`):** dos smartphones estilizados separados; el Usuario A está en `(20.6534°, -105.2253°)` rodeado de anuncios digitales y streams, y envía un pin luminoso `(lat, lon)` en arco hacia el Usuario B; al tocarlo, la pantalla B se teletransporta a esa misma coordenada mostrando en espejo exacto los mismos anuncios digitales (`"Como pasarle tu celular… sin pasárselo"`). |
| `s5_radar_daas` | *"Al cruzar el mapa físico contra el digital nace nuestro Radar de Nichos, que detecta comercios reales sin web ni app. Y Data-as-a-Service entrega el stream en vivo de la información digital de las marcas registradas, mapas de calor por Quadkey, Top cinco plazas y API Keys comerciales."* | **Animación 5E (Radar `physical_only` + Stream de Marcas + DaaS):** dos capas de mapa se superponen encendiendo locales `physical_only` en ámbar bajo un barrido de radar; luego se despliega el panel comercial con **Streams en vivo de Marcas Registradas**, cuadrícula de calor `Quadkey`, podio **Top 5 Plazas** y `API Keys` con `scopes`. |

- **Transición 5 → 6 (`Ascenso Holográfico de Bloques`, `21` frames):** los streams digitales, firmas y pruebas Merkle ascienden formando bloques luminosos encadenados hacia el futuro del ecosistema.

---

### Escena 6 — Criptomoneda `DigitalTerraKey` (`$DTK`), Open Source y Gran Cierre (`5:18 – 6:00` | ~42 s | 3 beats)

| Beat | Guion narrado (es-MX) | Animación dedicada en pantalla |
|---|---|---|
| `s6_coin` | *"Sobre toda esta arquitectura nace la Criptomoneda DigitalTerraKey: consenso, ledger y wallets construidas sobre pulsos firmados y pruebas Merkle on-chain, con defensa anti-Sybil verificada sin PII y continuidad conectada al DigitalPulseStream."* | **Animación 6A (Criptomoneda `$DTK`, `v4.0.0`):** bloques encadenados por firmas `Ed25519` y ramas Merkle verificadas, protegidos por un escudo anti-Sybil `kyc_id_verified (0 PII)` y un hilo luminoso del `DigitalPulseStream` enlazado a wallets nativas. |
| `s6_opensource` | *"El proyecto nace como código abierto bajo licencia Apache dos punto cero, regido por reglas inmutables: cero datos personales, cero retención de secretos y verificabilidad matemática abierta."* | **Animación 6B (Open Source Apache-2.0 + 3 Pilares):** emblema `APACHE-2.0` acompañado de tres sellos validados en secuencia: `0 PII` · `0 RETENCIÓN DE SECRETOS` · `VERIFICABLE ON-CHAIN`. |
| `s6_outro` | *"Cuando los océanos, el latido humano y el internet vivo se sincronizan cada segundo para crear verdad criptográfica y reflejar nuestro planeta… eso es DigitalTerraKey."* | **Animación 6C (Gran Finale — `EARTH ↔ HEART` y Torre de 4 Capas a 1 Hz):** zoom-out revelando la torre completa de las 4 capas de **DigitalTerraKey** enviando un pulso `1 Hz` desde la base abisal hasta la cima, cerrando con **`EARTH ↔ HEART`** → **`DigitalTerraKey`** (`digitalterrakey.com` · `ARCHITECT:v1.0.0`). |

---

## 4. Arquitectura Técnica del Subproyecto `video/`

```text
video/
├── package.json                       # Remotion + React + TypeScript
├── tsconfig.json
├── remotion.config.ts                 # Chrome local + H.264 yuv420p
├── script/
│   └── narration.json                 # Guion estructurado (6 escenas, 28 micro-beats, metas SFX)
├── scripts/
│   ├── generate_audio.py              # edge-tts (es-MX-DaliaNeural) + ffprobe + calibración 360s -> timeline.generated.ts
│   ├── generate_soundscape.py         # Síntesis ambient-tech oceánica + SFX por beat + mezcla FFmpeg (-14 LUFS + ducking)
│   └── validate_timeline.py           # Valida duración 358–362 s, 28/28 beats, 0 clips vacíos, 0 solapes
├── public/
│   └── audio/
│       ├── beats/*.mp3                # Clips individuales por beat (generados, ignorados en git)
│       └── master_audio.wav           # Mezcla final voz + música + SFX (ignorada en git)
├── src/
│   ├── index.ts                       # registerRoot
│   ├── Root.tsx                       # Composición DigitalTerraKeyExplainer (1080×1920, 30fps, durationInFrames dinámico)
│   ├── tokens.ts                      # Paleta, tipografía y zonas seguras 9:16
│   ├── timeline.generated.ts          # Tiempos exactos por escena y beat en frames (autogenerado)
│   ├── components/
│   │   ├── AbyssBackground.tsx        # Fondo abisal animado + retícula geodésica + partículas sutiles
│   │   ├── LayerChrome.tsx            # Cabecera segura (progreso 4 capas, ARCHITECT:v1.0.0, pulso 1 Hz, título)
│   │   ├── SafeFooterCard.tsx         # Tarjeta inferior segura (dato clave / fórmula)
│   │   └── SceneTransition.tsx        # Transiciones físicas continuas (orbital, ola, embudo, inmersión, ascenso)
│   ├── scenes/
│   │   ├── Scene01Context.tsx         # Animaciones 1A, 1B (EARTH↔HEART), 1C, 1D
│   │   ├── Scene02PhysicalLayer.tsx   # Animaciones 2A..2F (incl. absorción y DigitalPulseStream vida/fin)
│   │   ├── Scene03DigitalLayer.tsx    # Animaciones 3A..3E (incl. Brands API, extractor 2-char, ping, Kraken)
│   │   ├── Scene04CoreLayer.tsx       # Animaciones 4A..4E (incl. onda 1 Hz, zoom T1-T4, WASM local, doble salida)
│   │   ├── Scene05ProductsDepths.tsx  # Animaciones 5A..5E (incl. Matrix 3D, pez en marea, lat/lon compartible, DaaS)
│   │   └── Scene06CryptoClosing.tsx   # Animaciones 6A, 6B, 6C (Torre completa + EARTH↔HEART + DigitalTerraKey)
│   └── DigitalTerraKeyVideo.tsx       # Ensamblado lineal de las 6 escenas + pista master_audio.wav
└── out/
    ├── stills/                        # Fotogramas clave PNG para auditoría visual
    └── digitalterrakey-explainer-9x16.mp4  # Entregable final (excluido de git vía .gitignore)
```

### 4.1 Flujo de Datos y Sincronización Determinista

1. `narration.json` define las 6 escenas y sus **28 micro-beats** con texto en español de México y etiquetas de SFX.
2. `generate_audio.py` invoca `uvx --from edge-tts edge-tts --voice es-MX-DaliaNeural` para cada beat (con reintentos exponenciales ante errores de red) y mide la duración exacta con `ffprobe`.
3. **Calibración automática a `360.0 s` (`6:00`):** si la duración natural difiere de `360.0 s`, el script ajusta suavemente `--rate` dentro del rango natural (`-6%` a `+10%`) y distribuye las pausas entre beats (`0.30–0.55 s`) y transiciones (`0.60–0.85 s`) hasta clavar **`358.0 – 362.0 s` (`10,740 – 10,860` frames)**.
4. `generate_audio.py` genera `video/src/timeline.generated.ts` como fuente única de verdad de todos los `startFrame`/`endFrame`.
5. `generate_soundscape.py` lee `timeline.generated.ts` y produce:
   - Pista de voz continua posicionada a precisión de muestra (`48 kHz`).
   - Música ambient-tech oceánica evolutiva por acto (en Re dorio, con respiración de marea, capas más íntimas en `s2_pulse_death`, latido subgrave exacto a `1.0 Hz` en Escena 4 y ascenso armónico en el cierre).
   - Efectos de sonido por beat (barrido de ola, sonar submarino, chispazo de truncamiento 2-char, pulso cardíaco que se desvanece en `s2_pulse_death`, alerta Kraken, brillo al compartir `(lat, lon)` en `s5_share_loc`).
   - Mezcla final FFmpeg con `sidechaincompress` (`-6 dB` ducking guiado por la voz) + `loudnorm=I=-14:TP=-1.5:LRA=11` → `video/public/audio/master_audio.wav`.
6. Remotion renderiza cuadro por cuadro con el Chrome local (`/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`) a `H.264 (yuv420p)` + `AAC 192 kbps`.

### 4.2 Manejo de Errores y Verificación Antes de Entregar

- **Cero fallos silenciosos en TTS:** cada clip debe superar `2 KB` y decodificar limpio en `ffprobe`; de lo contrario el script aborta con código de error.
- **Validación automática (`validate_timeline.py` + `tsc --noEmit`):** `28/28` beats presentes, `0` traslapes, duración total en `[358.0, 362.0] s`, `0` errores TypeScript.
- **Auditoría visual de 16 fotogramas clave PNG (`1080×1920`) antes del render completo:** inspección directa cubriendo las 6 escenas, `EARTH ↔ HEART`, absorción de peces, `DigitalPulseStream` atenuándose, extractor 2-char, onda `1 Hz`, zoom `T1–T4`, pez Matrix abriendo reels, ubicación virtual compartible `(lat, lon)`, radar `physical_only`, stream de marcas y torre final.
- **Render final y auditoría con `ffprobe` + extracción de frames del MP4:** confirmar `1080×1920`, `30 fps`, `yuv420p`, `h264`, `aac 48000 Hz stereo`, duración `~360 s` (`6:00`) e inspección visual sobre frames extraídos directamente del archivo final `/Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video/out/digitalterrakey-explainer-9x16.mp4`.
