# DigitalTerraKey Core (Sub-proyecto 1) — Especificación de Diseño

- **Versión del Arquitecto:** `ARCHITECT:v1.0.0`
- **Fecha:** 2026-12-06
- **Alcance:** Sub-proyecto 1 de 4 — Núcleo Web en Rust (`digitalterrakey-core`), Motor Criptográfico y Espacial compilable a WASM, Ingesta Real (Boyas + Faros/Barcos con APIs Marítimas y de Aduanas + Marea Digital + Peces/Latidos de FaceCheck), Onda Expansiva a 1 Hz y API REST/WebSocket.
- **Idioma del dominio y contratos:** Tipos técnicos y rutas en inglés; documentación arquitectónica y taxonomía en español.

---

## 1. Visión del Ecosistema y Descomposición

**DigitalTerraKey** es un **sistema web ciberfísico** que enlaza telemetría física real del planeta con el flujo continuo del internet vivo para ofrecer aleatoriedad pública verificable y llaves criptográficas privadas irreproducibles. El ecosistema completo se divide en **cuatro sub-proyectos consecutivos** que comparten un único modelo de dominio y versionado:

1. **Sub-proyecto 1 — DigitalTerraKey Core *(este documento)***: Backend web compilado en **Rust** (`tokio` + `axum` + SQLite WAL + OpenAPI 3.1 + WebSocket a 1 Hz) y núcleo criptográfico/espacial compilable a **WebAssembly (`wasm32-unknown-unknown`)**. Alimentado por boyas/estaciones físicas reales (*Las Boyas*), estaciones costeras/portuarias donde atracan barcos y depositan información marítima AIS y de aduanas (*Los Faros*), el flujo continuo de noticias/fotos/videos de internet (*La Marea Digital*) y los nacimientos/latidos pseudonimizados de **FaceCheck** (*Los Peces*).
2. **Sub-proyecto 2 — La Superficie *(spec futura, diseño en Figma primero)***: Plataforma web interactiva con el mapa mundial en vivo, ondas expansivas a 1 Hz, forja manual eligiendo un dígito por segundo o haciendo zoom libre hasta nivel "cara a cara" con captura de micro-movimientos impredecibles del cursor en WASM, y consola de API/verificación.
3. **Sub-proyecto 3 — Las Profundidades *(spec futura, diseño en Figma primero)***: Sonda topológica que mapea páginas, enlaces y bases de datos del internet real en **Arrecifes de Información** (ecosistemas marinos clasificados por tamaño, ubicación, profundidad y tipo de agua: salada, dulce y estuarios), **Radar de Nichos de Negocio** (detección de locales físicos en mapa sin presencia digital) y explorador **Submarino 3D visión Neo en Matrix**.
4. **Sub-proyecto 4 — Criptomoneda DigitalTerraKey (`$DTK`) *(spec futura)***: Criptomoneda y moneda de cambio nativa de la economía real incrustada en el ecosistema (mercaditos digitales, comercio local, streams de marcas, consultas DaaS y continuidad ligada al `DigitalPulseStream`), construida sobre los pulsos verificables del faro, las semillas espaciales derivadas por nivel de zoom y las Versiones del Arquitecto (consenso, ledger/tokenomics y wallets).

Este documento especifica exclusivamente el **Sub-proyecto 1**, dejando los tipos de dominio (`ReefEcosystem`, `PresenceState`, `OpportunitySignal`), la derivación criptográfica lista para wallets (`BIP-39`, `BIP-32`/`SLIP-0010`, `Ed25519`, `secp256k1`) y la verificabilidad canónica on-chain de pulsos preparados para que los Sub-proyectos 2, 3 y 4 se integren sin migraciones destructivas.

---

## 2. Las Versiones del Arquitecto (Versionado Inmutable de la Matrix)

En DigitalTerraKey, la documentación y reglas matemáticas de cada infraestructura tienen la misma jerarquía criptográfica que la llave maestra: cada versión formal del sistema se denomina una **Versión del Arquitecto** (`architect_version`, formato `ARCHITECT:v<MAJOR>.<MINOR>.<PATCH>`, iniciando en `ARCHITECT:v1.0.0`).

### Reglas del Registro del Arquitecto
1. **Separación de dominios acoplada a versión:** Toda función hash y KDF antepone el prefijo `DIGITALTERRAKEY:ARCH:v1:<DOMAIN>` (donde `v1` corresponde a la versión mayor del Arquitecto).
2. **Huella criptográfica de la especificación (`spec_sha256`):** Cada versión publicada tiene un manifiesto inmutable en `docs/architect/v<MAJOR>.<MINOR>.<PATCH>.md` (creado al implementar cada versión) incrustado en compilación dentro de `digitalterrakey-domain` (`include_bytes!`), de modo que su `SHA-256` canónico (`spec_sha256`) sea verificable tanto en el servidor nativo como dentro de WASM sin depender de rutas en disco.
3. **Trazabilidad universal:** Cada pulso público firmado (`PublicPulse`), cada sobre de metadatos de llave derivada (`DerivedKeyEnvelope`), el manifiesto público `GET /.well-known/digitalterrakey.json` y el historial `GET /v1/architect/versions` incluyen explícitamente `architect_version` y `spec_sha256`.
4. **Compatibilidad histórica:** Cambiar la regla de extracción de 2 caracteres, los umbrales de zoom a seguridad, las constantes de onda o los primitivos criptográficos obliga a incrementar `MAJOR` (`ARCHITECT:v2.0.0`), preservando intacta la documentación y los verificadores de versiones anteriores.

---

## 3. Arquitectura del Workspace (5 Crates en Rust)

El repositorio se estructura como un workspace Cargo con fronteras estrictas entre lógica pura (sin I/O, compilable a nativo y WASM) y capas de ejecución web:

```text
DigitalTerraKey/
├── Cargo.toml
├── docs/
│   ├── superpowers/specs/2026-12-06-digitalterrakey-core-design.md
│   └── architect/v1.0.0.md
└── crates/
    ├── digitalterrakey-domain/      # Tipos puros, contratos, taxonomía marina y Versiones del Arquitecto (no I/O, WASM-ready)
    ├── digitalterrakey-crypto/      # Motor criptográfico puro con ZeroizeOnDrop (no I/O, nativo + WASM)
    ├── digitalterrakey-wave/        # Motor geoespacial 1 Hz, Quadkey hasta z=30 y ondas expansivas (no I/O, nativo + WASM)
    ├── digitalterrakey-ingestors/   # Conectores async (Boyas físicas, Marea digital, webhook FaceCheck) con circuit breakers
    └── digitalterrakey-server/      # Servidor web Axum (REST + OpenAPI 3.1 + WS 1 Hz) y SQLite WAL
```

### Responsabilidades y Dependencias por Crate

| Crate | Qué hace | Qué NO hace | Dependencias internas | Destino de compilación |
|---|---|---|---|---|
| `digitalterrakey-domain` | Define tipos inmutables, enums de `SecurityTier`, `ArchitectVersionManifest`, `ReefEcosystem`, `PresenceState`, `OpportunitySignal` y mensajes JSON/WS. | Cero red, cero disco, cero criptografía pesada. | Ninguna | Nativo + `wasm32-unknown-unknown` |
| `digitalterrakey-crypto` | Extracción de 2 caracteres, `BLAKE3` (XOF), `SHA3-256/384/512`, `HKDF`, `Argon2id`, firmas `Ed25519`, `secp256k1`, `X25519`, `BIP-39`, derivación HD (`BIP-32`/`SLIP-0010`), pruebas Merkle, mezcla de `ClientEntropy`, `ZeroizeOnDrop`. | Cero I/O de red/archivo; la entropía del sistema se inyecta mediante `rand_core::CryptoRng`. | `digitalterrakey-domain` | Nativo + `wasm32-unknown-unknown` |
| `digitalterrakey-wave` | Reloj lógico de tick `1 Hz`, propagación geodésica Haversine de ondas expansivas, actualización de 2 caracteres por boya, codificación `Quadkey` (`u64`, `z=0..=30`) y `sample_field(lat, lon, zoom, tick)`. | Cero llamadas HTTP ni sockets; recibe eventos ya normalizados. | `digitalterrakey-domain`, `digitalterrakey-crypto` | Nativo + `wasm32-unknown-unknown` |
| `digitalterrakey-ingestors` | Conectores periódicos y streaming: NOAA NDBC/BuoyCAM, NOAA CO-OPS, Open-Meteo/METAR, USGS, APIs marítimas AIS (Digitraffic Marine AIS) y recepción de aduanas/puertos en Faros, GDELT, Wikimedia EventStreams, RSS/Atom, cuentas geográficas y verificación HMAC de FaceCheck. | No deriva llaves ni firma pulsos; emite eventos tipados por canal acotado `tokio::sync::mpsc`. | `digitalterrakey-domain`, `digitalterrakey-crypto` | Nativo |
| `digitalterrakey-server` | Orquesta el bucle de `1 Hz`, mantiene SQLite WAL para datos públicos, sirve REST/OpenAPI 3.1 y `WS /v1/stream`, expone `/.well-known/digitalterrakey.json`. | Jamás persiste llaves privadas, semillas, `ClientEntropy` ni coordenadas privadas del usuario. | Todos | Nativo |

---

## 4. Diseño Criptográfico Profundo (`digitalterrakey-crypto`)

### 4.1 Fuentes de Entropía y Separación de Dominios

Cada fuente pasa por una etiqueta de dominio explícita ligada a `ARCHITECT:v1`:

1. **Raíces Físicas — *Las Boyas*:**
   ```text
   buoy_root_i = BLAKE3("DIGITALTERRAKEY:ARCH:v1:BUOY_ROOT" || buoy_id || observed_at_ms || raw_telemetry_bytes)
   ```
   Representa el ancla física real a gran escala en la Tierra (olas, mareas, presión barométrica, viento, temperatura, actividad sísmica o hash de imagen BuoyCAM).

2. **Los Hijos — *La Marea Digital* (Extracción de Máximo 2 Caracteres):**
   Para cada noticia, foto, video o evento publicado en el flujo vivo de internet:
   ```text
   event_digest = SHA3-256("DIGITALTERRAKEY:ARCH:v1:TIDE_EVENT" || source_id || event_bytes || fetched_at_ns)
   hex = lower_hex(event_digest) // 64 caracteres [0-9a-f]
   ```
   **Regla determinista de extracción (`TwoCharFragment`):**
   - `char_1`: primer dígito decimal (`'0'..='9'`) hallado al recorrer `hex` de izquierda a derecha. Respaldo determinista si no existiera ninguno (probabilidad $\approx 5.4 \times 10^{-28}$): dígito decimal `event_digest[0] % 10`.
   - `char_2`: primera letra hexadecimal (`'a'..='f'`) hallada al recorrer `hex` de izquierda a derecha. Respaldo determinista si no existiera ninguna (probabilidad $\approx 8.6 \times 10^{-14}$): carácter `b"abcdef"[event_digest[1] % 6]`.
   - Salida: par ASCII de 2 caracteres (ej. `"7f"`, `"0a"`, `"9c"`), con espacio de $10 \times 6 = 60$ estados ($\approx 5.907$ bits por evento).
   - **Propiedad clave:** Se descarta $>96.8\%$ del hash original antes de la agregación; reconstruir a la inversa la noticia, imagen, cuenta o instante exacto desde el resultado final es matemáticamente imposible.
   - **Eliminación de sesgo:** Los fragmentos de 2 caracteres **nunca** se usan en crudo como bits de una llave; se acumulan en lotes y se pasan por el extractor criptográfico `BLAKE3` + `HKDF-SHA3`, garantizando distribución uniforme sin sesgo modular.

3. **Los Peces, sus Latidos y Absorciones (*Integración FaceCheck*):**
   Cada usuario enrolado en FaceCheck corresponde a un pez pseudonimizado (`fish_id`), cada enrolamiento es un **nacimiento** (`birth`), cada checada es un **latido** (`heartbeat`) y cuando existen dos enrolamientos duplicados de la misma persona en distintos puntos ocurre una **absorción ("un pez se come a otro pez" — `consume`)**, acompañada de la atestación `identity_tier` (`unverified` | `biometric_only` | `kyc_id_verified`, donde `kyc_id_verified` indica rostro + identificación oficial/INE validados en FaceCheck):
   - **Regla determinista de precedencia (`resolve_fish_winner`):** si uno de los dos enrolamientos es **Master** (`is_master = true`), **el enrolamiento Master siempre gana aunque sea más joven** (`master_precedence`); si ambos tienen el mismo estatus Master, **prevalece la edad** (gana el `born_at_ms` más antiguo — `age_precedence`). El pez ganador conserva dentro de su linaje todos los peces absorbidos ("peces adentro") y agrega sus verificaciones/latidos como "su comida" consultable por **hora, día, semana o mes**.
   ```text
   bio_digest = SHA3-256("DIGITALTERRAKEY:ARCH:v1:BIO_HEARTBEAT" || fish_id || event_kind || identity_tier || event_hash || occurred_at_ms)
   bio_fragment = extract_two_char(bio_digest) // máximo 2 caracteres
   ```
   **Garantía estricta de privacidad biométrica y LFPDPPP:** FaceCheck realiza la validación facial, deduplicación de enrolamientos y verificación de INE de forma privada bajo consentimiento del usuario y calcula `fish_id = HMAC-SHA256(facecheck_secret_key, user_id)` antes de emitir el pulso. DigitalTerraKey **jamás** recibe ni almacena fotos faciales, vectores biométricos, imágenes/claves de INE, CURP, nombres ni direcciones exactas; únicamente recibe el `fish_id` pseudonimizado, el nivel de atestación (`identity_tier`) y el hash del evento, permitiendo a un verificador autorizado consultar el rastro de un `fish_id` en una fecha específica, filtrar por `kyc_id_verified` e inspeccionar los enrolamientos absorbidos y su actividad por hora/día/semana/mes sin exponer datos personales en internet.

4. **Los Faros y Barcos — *APIs Marítimas (AIS) y Aduanas*:**
   Cada **Faro** está anclado a un puerto real con código **UN/LOCODE** (ej. `MXZLO` Manzanillo, `MXVER` Veracruz, `USLAX` Los Ángeles, `NLRTM` Róterdam, `SGSIN` Singapur, `FIHEL` Helsinki). Cuando un **barco** arriba a un faro o una API marítima/aduanal reporta un movimiento (`vessel_arrival`, `ais_position`, `customs_clearance`, `port_manifest`), deja un registro/digest que alimenta el caos real de comercio global:
   ```text
   maritime_digest = SHA3-256("DIGITALTERRAKEY:ARCH:v1:MARITIME_DROP" || lighthouse_id || port_unlocode || drop_kind || vessel_ref || payload_digest_hex || docked_at_ms)
   maritime_fragment = extract_two_char(maritime_digest) // máximo 2 caracteres
   ```
   **Confidencialidad aduanal y comercial:** Para trámites de aduanas (ej. pedimentos VUCEM/SAT, conocimientos de embarque o manifiestos WCO), el faro acepta únicamente referencias opacas y hashes (`payload_digest_hex`, `customs_authority`, capítulo arancelario opcional), sin exigir ni almacenar datos comerciales confidenciales o PII de importadores/exportadores.

5. **Honeypots Defensivos y Alertas de Krakens (*Caídas Masivas de Internet y Amenazas*):**
   Nodos señuelo (honeypots defensivos ofrecidos como servicio junto a FaceCheck), detección de caídas masivas de internet y simulacros controlados (`is_simulation: true`) emiten eventos `KrakenAlert` (`honeypot_trip`, `internet_outage`, `ddos_spike`, `simulated_kraken`):
   ```text
   kraken_digest = SHA3-256("DIGITALTERRAKEY:ARCH:v1:KRAKEN_ALERT" || alert_id || kind || region_name || payload_digest_hex || detected_at_ms)
   kraken_fragment = extract_two_char(kraken_digest) // máximo 2 caracteres
   ```
   Los eventos de honeypot y alertas digitales alimentan el pool de entropía sin almacenar PII de víctimas ni credenciales, y se difunden en vivo en `WS /v1/stream` para avisar y ofrecer alertas digitales en el mapa (diferenciando siempre explícitamente con `is_simulation` los simulacros de incidentes reales).

6. **Sondas de Ping / Corrientes Marinas de Internet y Mapa de Calor Agregado (*Data-as-a-Service*):**
   Sondas HTTP/TCP responsables de baja frecuencia (`30–60 s`) miden disponibilidad y latencia (`rtt_ms`) de sitios clave de internet y grupos corporativos (ej. ecosistemas como Microsoft, Disney, Cloudflare, Wikimedia): a mayor latencia (`rtt_ms`), **mayor altura de marea digital / fuerza de corriente submarina (`current_knots`)**, y cada lectura aporta un fragmento de 2 caracteres (`DIGITALTERRAKEY:ARCH:v1:PING_CURRENT`). En paralelo, la actividad de sondeos y lugares se agrega **de forma anónima por celda espacial (`Quadkey`)** para exponer un **mapa de calor** y rankings regionales (ej. *Top 5 plazas/lugares activos por región*), monetizable mediante **API Keys comerciales con permisos por alcance (`scopes`)** almacenadas solo como hash `SHA-256`.

7. **Micro-Entropía Espacial y de Cursor — *Selección Libre en el Mapa (`ClientEntropy`)*:**
   Al navegar el mapa web y hacer zoom a cualquier nivel sin conocer la posición sub-píxel exacta del puntero, el módulo WASM en el navegador captura:
   - trayectoria sub-píxel del ratón (`dx`, `dy`),
   - deltas de rueda/gesto de zoom,
   - bits menos significativos IEEE-754 de `(lat, lon, zoom)`,
   - jitter temporal de alta resolución (`performance.now()`),
   - 32 bytes de `crypto.getRandomValues`.
   ```text
   client_entropy = BLAKE3("DIGITALTERRAKEY:ARCH:v1:CURSOR_ZOOM" || micro_trace_bytes || webcrypto_32B)
   ```

### 4.2 Nivel de Zoom = Magnitud de Hash y Nivel de Seguridad (`SecurityTier`)

El nivel de zoom elegido en el mapa define simultáneamente la **resolución espacial (`Quadkey`)** y la **magnitud criptográfica / nivel de seguridad** de la semilla o llave resultante:

| Nivel de Zoom (`z`) | Resolución Espacial Aprox. (Ecuador) | `SecurityTier` | Magnitud de Salida | Extractor y Endurecimiento | Uso Típico |
|---|---|---|---|---|---|
| `0.0 ..= 6.999` | Continentes y océanos ($> 313\text{ km}$) | `T1_ORBIT` | **128 bits** (`16 B`) | `BLAKE3-128` + `HKDF-SHA3-256` (mín. 32 fragmentos de marea) | Tokens efímeros, IDs aleatorios rápidos, nonces |
| `7.0 ..= 13.999` | Países, costas y metrópolis ($4.9\text{ km}..313\text{ km}$) | `T2_COASTAL` | **256 bits** (`32 B`) | `BLAKE3-256` + `SHA3-256` + `HKDF-SHA3-256` (mín. 64 fragmentos) | Llaves estándar: AES-256, Ed25519, X25519, BIP-39 (24 palabras) |
| `14.0 ..= 19.999` | Calles, locales, arrecifes y cardúmenes ($76\text{ m}..4.9\text{ km}$) | `T3_REEF` | **384 bits** (`48 B`) | `SHA3-384` + `BLAKE3-384` XOF + `Argon2id` (`16 MiB, t=2, p=1`) | Llaves reforzadas de infraestructura y firma institucional |
| `20.0 ..= 30.0` | Precisión sub-métrica hasta **"cara a cara"** ($0.04\text{ m}..38\text{ m}$; 1 px a `z=28` $\approx 0.58\text{ mm}$) | `T4_FACE_TO_FACE` | **512 bits** (`64 B`) | `SHA3-512` + `BLAKE3-512` XOF + `Argon2id` (`64 MiB, t=3, p=1`) + mezcla completa de micro-cursor y latidos | **Master Key / Architect Key** (margen simétrico post-cuántico) |

> **Nota sobre `Quadkey`:** Un código Morton (`Quadkey`) de hasta 30 niveles ocupa exactamente `60 bits`, cabiendo íntegro en un `u64` sin pérdida de precisión flotante hasta escala centimétrica/milimétrica ("cara a cara").

### 4.3 Doble Salida Criptográfica

#### Modo A — Faro Público Verificable (`PublicPulse` a 1 Hz, listo para verificación on-chain)
En cada segundo `tick`, las hojas de boyas ordenadas lexicográficamente por `buoy_id` forman un árbol Merkle `BLAKE3` y el encabezado del pulso se serializa en un **formato binario canónico determinista** (`canonical_pulse_bytes`: versión de protocolo `u16` big-endian + longitud + bytes UTF-8 de `architect_version` + `spec_sha256` 32 B + `tick_unix_sec` `i64` big-endian + `prev_pulse_hash` 32 B + `buoys_merkle_root` 32 B + `tide_batch_hash` 32 B):
```text
buoys_merkle_root = MerkleBLAKE3("DIGITALTERRAKEY:ARCH:v1:BUOY_LEAF", sorted_buoy_tick_states)
tide_batch_hash   = SHA3-256("DIGITALTERRAKEY:ARCH:v1:TIDE_BATCH" || ordered_2char_fragments || ordered_bio_2char_fragments || ordered_maritime_2char_fragments)
pulse_hash        = SHA3-256("DIGITALTERRAKEY:ARCH:v1:PUBLIC_PULSE" || canonical_pulse_bytes)
signature         = Ed25519::sign(beacon_signing_key, pulse_hash)
```
- Encadenado hacia atrás (`prev_pulse_hash`) y firmado con **Ed25519**.
- Incluye generación y verificación de **pruebas de inclusión Merkle** (`MerkleInclusionProof`) por `buoy_id` para que un futuro consenso o contrato inteligente del Sub-proyecto 4 pueda verificar cualquier pulso y cualquier boya participante on-chain.
- Imposible de predecir o sesgar antes del segundo `tick`; auditable públicamente después.

#### Modo B — Llaves Privadas y Semillas Espaciales (`PrivateKey` / `ForgedSeed`)
Combina defensa en profundidad desde 4 insumos independientes:
```text
ikm = BLAKE3_XOF(
    "DIGITALTERRAKEY:ARCH:v1:MASTER_MIX"
    || architect_version
    || security_tier_id
    || wave_field_vector(lat, lon, zoom, tick)
    || interactive_second_by_second_picks // vacío si es derivación directa por API
    || client_entropy                     // micro-cursor + zoom + webcrypto (en WASM o compromiso ciego)
    || os_rng_bytes(tier_len)             // CSPRNG del sistema (garantía matemática contra scraping histórico)
)
```
Para `T3_REEF` y `T4_FACE_TO_FACE`, `ikm` pasa además por `Argon2id` usando `pulse_hash || quadkey_u64` como salt de dominio antes de la expansión final con `HKDF-SHA3`.

**Formatos derivables (aislados mediante etiquetas `HKDF info` distintas):**
- `raw_seed`: semilla cruda de 128 / 256 / 384 / 512 bits (hex y base64url).
- `bip39`: frase mnemónica BIP-39 (12 palabras desde 128 bits en `T1_ORBIT`; 24 palabras desde 256 bits en `T2_COASTAL`, `T3_REEF` y `T4_FACE_TO_FACE`).
- `ed25519`: par de llaves de firma (semilla privada de 32 B + llave pública), con soporte de derivación jerárquica **SLIP-0010** para cadenas Ed25519.
- `secp256k1`: par de llaves elípticas (`k256`) + derivación jerárquica **BIP-32** (compatible con wallets Bitcoin/EVM y futuras cadenas).
- `x25519`: par de llaves para intercambio Diffie-Hellman.
- `symmetric_aead`: clave simétrica de 256 bits para AES-256-GCM / ChaCha20-Poly1305.

**Modelo de Privacidad en Dos Modos:**
1. **Modo Sigilo Local (WASM — recomendado para el navegador):** El cliente recibe los pulsos y ondas públicas por `WS /v1/stream`, ejecuta `digitalterrakey-wave::sample_field` + `digitalterrakey-crypto` localmente en el navegador con su `ClientEntropy` y su `(lat, lon, zoom)` exactos. **Ni la coordenada, ni el zoom, ni la llave generada viajan jamás al servidor.**
2. **Modo API Programática / Forja Asistida:** El servidor mezcla el campo de onda vivo + `OsRng` del kernel (+ `client_commitment` ciego opcional de 32 bytes), deriva la llave en buffers `ZeroizeOnDrop`, responde sobre TLS y borra de memoria todo estado secreto inmediatamente (cero escritura a SQLite, cero logs).

---

## 5. Ingesta Real, Onda Expansiva a 1 Hz y Modelo Extensible de Arrecifes

### 5.1 Conectores Reales en `digitalterrakey-ingestors`

1. **Las Boyas (raíces físicas en mapa, refresco 60–600 s):**
   - **NOAA NDBC:** lecturas en tiempo real de boyas oceanográficas (altura/periodo de ola, viento, presión, temperatura superficial) + digest de imágenes recientes de **BuoyCAM**.
   - **NOAA CO-OPS:** estaciones de marea (*tide gauges* — nivel de agua y corrientes).
   - **Open-Meteo / METAR:** estaciones meteorológicas terrestres globales para cobertura continental.
   - **USGS Earthquake Feeds:** eventos sísmicos en tiempo real como pulsos geofísicos de alta impredecibilidad.
2. **La Marea Digital (flujo continuo en tierra, streaming / polling 2–15 s):**
   - **GDELT Project (Live Global News & Visual/Media stream):** noticias e imágenes geolocalizadas globales en vivo.
   - **Wikimedia EventStreams (SSE):** flujo real de ediciones y eventos multimedia multilingües por segundo.
   - **Feeds RSS/Atom geolocalizados:** fuentes abiertas distribuidas por región.
   - **Cuentas geográficas registradas (`POST /v1/accounts/events`):** cuentas externas o propias ancladas a una coordenada en el mapa que aportan fotos/videos/noticias (se calcula el hash y se extraen los 2 caracteres descartando el payload bruto).
   - **Sondas Jugadoras en Juego (`POST /v1/probe/scan`):** mientras los jugadores navegan con su ubicación `(lat, lon, zoom)`, sondean negocios y lugares físicos cercanos en el mapa. Los jugadores pueden operar **sin FaceCheck** (`anonymous_digital`: identidad puramente digital que no garantiza si es la misma persona física) o **logueados con FaceCheck** (`facecheck_biometric` / `facecheck_kyc_verified`, resuelto vía su `fish_id` pseudonimizado en `fish_registry`). DigitalTerraKey registra los lugares públicos descubiertos en `reefs` (disparando automáticamente `OpportunitySignal("missing_website")` si el negocio existe físicamente sin web/app), alimenta la marea con fragmentos de 2 caracteres (`TideSourceKind::PlayerProbe`) sin guardar historial privado de ubicación del jugador, y devuelve `ProbeScanResponse` con el estado de identidad del sondeo (`probe_identity_state`) y cada negocio/lugar con su **hash + firma digital `Ed25519` (`SignedPlaceBeacon`)** ligada al `tick_unix_sec` y `pulse_hash` actual para mostrarla en el juego.
3. **Los Faros, Barcos y APIs Marítimas/Aduanales:**
   - **Catálogo de Faros portuarios (`UN/LOCODE`):** puertos reales pre-registrados (`MXZLO`, `MXVER`, `USLAX`, `NLRTM`, `SGSIN`, `FIHEL`) con rango de faro y autoridad aduanal asociada (`ANAM/VUCEM`, `CBP`, `EU-Customs`, `Singapore Customs`, `Tulli`).
   - **Conector abierto de tráfico marítimo AIS (sin costo):** **Digitraffic Finland Marine AIS** (`https://meri.digitraffic.fi/api/ais/v1/locations`) consultando posiciones reales de embarcaciones vivas y asignándolas al faro más cercano para extraer su par de 2 caracteres.
   - **Atraque y entrega de información en Faros (`POST /v1/lighthouses/{lighthouse_id}/dock`):** endpoint autenticado con API Key marítima/aduanal donde barcos, navieras, sistemas portuarios o agentes aduanales entregan avisos de arribo (`vessel_arrival`), telemetría AIS (`ais_position`), despachos/pedimentos hasheados (`customs_clearance`) y manifiestos (`port_manifest`). Cada entrega genera un fragmento de 2 caracteres, queda consultable como arribo público/hasheado del faro (`GET /v1/lighthouses/{lighthouse_id}/arrivals`) y dispara un frente de onda expansiva desde las coordenadas del faro.
4. **Los Peces y Latidos (FaceCheck):**
   - Endpoint `POST /v1/ingest/facecheck/pulse` autenticado con `X-FaceCheck-Key-Id`, `X-FaceCheck-Timestamp` (ventana anti-replay ±60 s) y `X-FaceCheck-Signature` (`HMAC-SHA256` del cuerpo canónico).
   - Acepta únicamente `{ fish_id, event_kind: "birth" | "heartbeat" | "consume", identity_tier?: "unverified" | "biometric_only" | "kyc_id_verified", is_master?: bool, consumed_fish_id?: string, peer_is_master?: bool, peer_born_at_ms?: i64, event_hash, coarse_region?: { lat, lon, precision_km }, occurred_at_ms }`. Rechaza cualquier campo extra (`deny_unknown_fields`) para impedir la llegada accidental de PII, datos de INE o vectores biométricos.

### 5.2 Motor de Onda Expansiva a 1 Hz (`digitalterrakey-wave`)

Cada segundo (`tick` exacto alineado a reloj UTC):
1. El motor toma los fragmentos de 2 caracteres de la marea digital + las entregas marítimas/aduanales en Faros + los latidos/nacimientos de FaceCheck llegados durante el segundo anterior.
2. Selecciona las boyas epicentro activas del tick (dirigidas por el `prev_pulse_hash` + picos recientes de actividad digital/latidos) —y además dispara ondas desde cualquier **Faro** que haya recibido un atraque de barco o despacho aduanal en ese segundo— e inicia o avanza sus **frentes de onda expansivos (`WaveFront`)** con radio creciente en kilómetros sobre la esfera terrestre (distancia geodésica Haversine, velocidad angular configurable, ej. `1,500 km/s`, ciclo de vida `12 s`).
3. Cuando un frente de onda cruza la coordenada de otra boya $B_j$, esa boya recalcula su estado y su **dígito vivo de 2 caracteres** (`current_fragment`) mezclando su `BuoyRoot_j`, el estado de la onda entrante y los fragmentos de la marea digital asignados a su región en ese segundo.
4. `sample_field(lat, lon, zoom, tick)`:
   - Convierte `(lat, lon, zoom)` a `quadkey: u64` y determina `SecurityTier`.
   - Encuentra las $k$ boyas más cercanas y todos los `WaveFront` activos cuya distancia Haversine a `(lat, lon)` esté dentro del ancho de banda del frente de onda, más los latidos de peces recientes en el radio correspondiente al nivel de zoom.
   - Produce un `WaveFieldVector` determinista de 64 bytes (`BLAKE3_XOF`) que representa exactamente el "estado del mar digital" en ese punto, zoom y segundo.

### 5.3 Esquema Preparado para Arrecifes y Alerta de Nichos (`digitalterrakey-domain`)

Sin implementar todavía el crawler (reservado para el Sub-proyecto 3), `digitalterrakey-domain` y SQLite definen desde `ARCHITECT:v1.0.0` las estructuras base de ecosistemas marinos:

```rust
pub enum WaterType {
    Saltwater,   // Internet público abierto e indexado
    Freshwater,  // Fuentes curadas, institucionales, académicas o redes privadas autorizadas
    Estuary,     // APIs y puentes entre redes privadas/curadas e internet abierto
}

pub enum EcosystemKind {
    CoralReef,    // Hub denso de sitios y enlaces interconectados
    Atoll,        // Clúster circular o ecosistema cerrado de servicios
    AbyssalTrench,// Bases de datos profundas / repositorios pesados
    Shoal,        // Cardumen móvil (ej. usuarios activos/latidos de FaceCheck)
    PelagicCloud, // Entidades nativas digitales sin ancla física
}

pub enum PresenceState {
    PhysicalAndDigital, // Existe en mapa físico y tiene presencia digital (web/app)
    DigitalOnly,        // Creado solo digitalmente, sin local físico
    PhysicalOnly,       // Existe físicamente en mapa pero SIN web/app (nicho de negocio)
}

pub struct OpportunitySignal {
    pub signal_id: String,
    pub reef_id: String,
    pub category: String,          // ej. "missing_website", "missing_app", "no_attendance_system"
    pub confidence: f32,
    pub detected_at_ms: i64,
}
```

---

## 6. Contratos Web API (REST / OpenAPI 3.1 + WebSocket) y Persistencia

### 6.1 Endpoints REST y WebSocket (`digitalterrakey-server`)

| Método y Ruta | Autenticación | Propósito |
|---|---|---|
| `GET /.well-known/digitalterrakey.json` | Pública | Descubrimiento: `architect_version`, `spec_sha256`, llave pública `Ed25519` del faro y endpoints activos. |
| `GET /v1/architect/versions` | Pública | Lista inmutable de todas las **Versiones del Arquitecto** con su `spec_sha256` y fecha de publicación. |
| `GET /v1/openapi.json` | Pública | Especificación OpenAPI 3.1 autogenerada y sincronizada desde los tipos Rust (`utoipa`). |
| `GET /v1/health` | Pública | Estado del servidor, salud por conector y `EntropyHealth` actual (`healthy` \| `degraded` \| `halted`). |
| `GET /v1/buoys` | Pública | Catálogo de boyas activas con coordenadas, última telemetría física y dígito actual de 2 caracteres. |
| `GET /v1/lighthouses` | Pública | Catálogo de **Faros** costeros/portuarios (`UN/LOCODE`, autoridad aduanal, coordenadas y último dígito de 2 caracteres). |
| `POST /v1/lighthouses/{lighthouse_id}/dock` | API Key (`DIGITALTERRAKEY_API_KEYS`) | Punto de atraque donde barcos, APIs marítimas (AIS) o aduanas dejan información/digests (`vessel_arrival`, `ais_position`, `customs_clearance`, `port_manifest`), disparando una onda expansiva desde el faro. |
| `GET /v1/lighthouses/{lighthouse_id}/arrivals` | Pública | Historial reciente de arribos de barcos y entregas aduanales/marítimas hasheadas depositadas en ese faro. |
| `GET /v1/beacon/latest`, `GET /v1/beacon/{tick}` y `GET /v1/beacon/{tick}/proof/{buoy_id}` | Pública | Último pulso público, pulso histórico por segundo Unix con bytes canónicos + firma `Ed25519`, y prueba de inclusión Merkle verificable on-chain por boya. |
| `WS /v1/stream` | Pública | Stream en vivo a **1 Hz**: `PublicPulse`, deltas de 2 caracteres en boyas, `WaveFront` activos, arribos en Faros (`maritime_events`), eventos `fish_birth` / `fish_heartbeat` y `EntropyHealth`. |
| `POST /v1/forge/session` | Pública / Rate-limited | Inicia una sesión interactiva efímera en memoria (TTL 120 s) para elegir 1 punto/dígito cada segundo. |
| `POST /v1/forge/{id}/pick` | Token de sesión | Registra la elección del segundo actual (`lat`, `lon`, `zoom` o `buoy_id` + compromiso ciego opcional) y devuelve el dígito capturado. |
| `POST /v1/forge/{id}/finalize` | Token de sesión | Finaliza la sesión, deriva la llave según el `SecurityTier` máximo alcanzado y borra la sesión con `ZeroizeOnDrop`. |
| `POST /v1/keys/derive` | API Key (`DIGITALTERRAKEY_API_KEYS`) / Rate-limited | Derivación programática inmediata en `(lat, lon, zoom)` + `format` (`raw_seed`, `bip39`, `ed25519`, `secp256k1`, `x25519`, `symmetric_aead`) + `derivation_path` HD opcional (`BIP-32`/`SLIP-0010`) + `client_commitment` opcional (`require_healthy` por defecto `false`). Cero retención. |
| `POST /v1/accounts/events` | API Key de cuenta | Permite a cuentas geográficas registradas enviar eventos/noticias/medios para extracción de 2 caracteres. |
| `POST /v1/ingest/facecheck/pulse` | HMAC-SHA256 | Webhook oficial de FaceCheck para inyectar nacimientos (`birth`) y latidos (`heartbeat`) pseudonimizados, devolviendo el fragmento de 2 caracteres y quedando registrados en la foto de hashes del tick correspondiente. |
| `GET /v1/fish/{fish_id}/snapshots` | Pública (pseudonimizada) | Rastrea los registros pseudonimizados de un `fish_id` filtrables por fecha específica (`from_ms`, `to_ms`) y nivel de atestación (`identity_tier=kyc_id_verified` / `biometric_only` / `unverified`), devolviendo los `tick_unix_sec` y `pulse_hash` donde quedó tejido en la foto completa de hashes del mapa. |
| `GET /v1/fish/{fish_id}/profile` | Pública (pseudonimizada) | Devuelve el perfil vivo del pez (resolviendo al ganador canónico si fue absorbido): su bandera `is_master`, edad (`born_at_ms`), lista de **peces absorbidos adentro** (`consumed_fish` con `win_reason`: `master_precedence` \| `age_precedence`) y **comida de verificaciones** (`diet`) agregada y filtrable por `window=hour\|day\|week\|month` (o rango `from_ms..to_ms`). |
| `GET /v1/reefs` | Pública | Catálogo de arrecifes de información filtrable por `water_type`, `ecosystem_kind`, `presence_state` y bounding box (listo para Sub-proyecto 3). |
| `POST /v1/probe/scan` | Pública / Rate-limited | Sondeo desde el juego: recibe la zona `(lat, lon, zoom, radius_m)` y lugares/negocios cercanos detectados, clasifica nichos `physical_only` en `reefs`/`opportunity_signals`, y devuelve cada lugar con su **hash y firma digital `Ed25519` (`SignedPlaceBeacon`)** verificable para mostrar en el juego (sin guardar historial GPS del jugador). |
| `POST /v1/threat/honeypot` | API Key (`DIGITALTERRAKEY_API_KEYS`) | Ingesta de eventos de **honeypots defensivos** (sensores señuelo de FaceCheck/DigitalTerraKey): extrae fragmento de 2 caracteres, persiste alerta `KrakenAlert` y la difunde en vivo por `WS /v1/stream`. |
| `POST /v1/threat/kraken/simulate` | API Key (`DIGITALTERRAKEY_API_KEYS`) | Lanza un simulacro controlado de caída masiva de internet / ataque de Kraken en el mapa (`is_simulation: true`) para demos y pruebas de alertas digitales. |
| `GET /v1/threat/alerts` | Pública | Consulta las alertas digitales activas de honeypots y caídas de internet filtrables por `severity` e `include_simulations`. |
| `GET /v1/ping/currents` | Pública / API Key | Estado en vivo de latencia (`rtt_ms`), disponibilidad, altura de marea y corriente marina por sitio/grupo corporativo sondeado (ej. Microsoft, Disney, Cloudflare). |
| `GET /v1/insights/heatmap` | API Key (`heatmap_insights`) | Mapa de calor espacial agregado y anonimizado por celda `Quadkey` dentro de una región/bounding box (sin rastreo individual). |
| `GET /v1/insights/top-places` | API Key (`heatmap_insights`) | Ranking en vivo de los lugares/plazas más activos por región y radio (ej. Top 5 plazas de Puerto Vallarta) con estado de presencia digital y firma. |
| `POST /v1/data/api-keys` | Admin Key (`DIGITALTERRAKEY_ADMIN_KEY`) | Emite nuevas API Keys comerciales con alcances (`keys`, `telemetry_stream`, `heatmap_insights`, `honeypot_alerts`), persistiendo solo su hash `SHA-256`. |

### 6.2 Esquema SQLite (Modo WAL — Solo Datos Públicos)

SQLite almacena exclusivamente estado público y de configuración en 14 tablas:
1. `architect_versions (version PRIMARY KEY, spec_sha256, published_at_ms, notes)`
2. `buoys (buoy_id PRIMARY KEY, name, source_kind, lat, lon, last_telemetry_json, last_root_hex, updated_at_ms)`
3. `geographic_accounts (account_id PRIMARY KEY, name, lat, lon, api_key_hash, enabled, created_at_ms)`
4. `public_pulses (tick_unix_sec PRIMARY KEY, architect_version, prev_pulse_hash, buoys_merkle_root, tide_batch_hash, pulse_hash, canonical_bytes_hex, buoys_leaves_json, signature_hex, health_status, tide_count, bio_count, maritime_count, created_at_ms)`
5. `reefs (reef_id PRIMARY KEY, name, lat, lon, depth_m, water_type, ecosystem_kind, presence_state, metadata_json, updated_at_ms)`
6. `opportunity_signals (signal_id PRIMARY KEY, reef_id, category, confidence, detected_at_ms)`
7. `lighthouses (lighthouse_id PRIMARY KEY, name, port_unlocode, country_code, customs_authority, lat, lon, range_km, last_fragment, updated_at_ms)`
8. `vessel_arrivals (arrival_id PRIMARY KEY, lighthouse_id, port_unlocode, lat, lon, vessel_ref, drop_kind, customs_ref_hash, payload_digest_hex, extracted_fragment, docked_at_ms)`
9. `bio_snapshot_receipts (receipt_id PRIMARY KEY, fish_id, event_kind, identity_tier, extracted_fragment, tick_unix_sec, pulse_hash, occurred_at_ms)` *(solo `fish_id` HMAC pseudonimizado + atestación booleana/nivel — cero PII, cero datos de INE ni biometría)*
10. `fish_registry (fish_id PRIMARY KEY, is_master, identity_tier, born_at_ms, merged_into_fish_id, updated_at_ms)` *(linaje pseudonimizado de enrolamientos y precedencia Master/edad)*
11. `fish_consumptions (consumption_id PRIMARY KEY, winner_fish_id, consumed_fish_id, win_reason, tick_unix_sec, pulse_hash, consumed_at_ms)` *(registro de peces absorbidos "adentro" de cada pez ganador)*
12. `kraken_alerts (alert_id PRIMARY KEY, kind, severity, is_simulation, region_name, lat, lon, radius_km, summary, extracted_fragment, detected_at_ms)` *(alertas digitales de honeypots defensivos y caídas/simulacros de internet)*
13. `ping_currents (target_id PRIMARY KEY, org_group, url, lat, lon, is_up, rtt_ms, tide_height_index, current_knots, last_fragment, probed_at_ms)` *(telemetría de latencia/corrientes de sitios importantes de internet)*
14. `api_keys (key_id PRIMARY KEY, client_name, key_sha256 UNIQUE, scopes_json, enabled, created_at_ms)` *(API Keys comerciales con alcances; nunca almacena la llave en claro)*

Las llaves de acceso de clientes API (`/v1/keys/derive`) se validan mediante hashes `SHA-256` cargados por configuración (`DIGITALTERRAKEY_API_KEYS`, con bandera explícita `DIGITALTERRAKEY_ALLOW_ANONYMOUS_DERIVE=false` para evitar exponer derivación sin control en producción).

**Prohibición absoluta de persistencia:** Jamás existen tablas ni columnas para semillas privadas, llaves derivadas, `ClientEntropy`, trazas del cursor, selecciones de forja ni identidades reales de FaceCheck.

---

## 7. Resiliencia, Manejo de Errores y Reglas *Fail-Closed*

### 7.1 Aislamiento de Conectores
- Cada conector corre en su propia tarea Tokio con timeout HTTP de `5 s`, reintentos con *exponential backoff* (`2 s → 60 s`) y *circuit breaker* (abre tras 5 fallos consecutivos y reintenta en semi-abierto cada `60 s`).
- Los canales `mpsc` hacia el motor `1 Hz` tienen capacidad acotada (ej. 4,096 eventos); ante congestión descartan los más antiguos (*ring buffer*), evitando crecimiento descontrolado de RAM.

### 7.2 Evaluación de Salud de Entropía (`EntropyHealth`)
El motor mantiene una **ventana móvil de marea de `60 s`** (ring buffer acotado de hasta 4,096 fragmentos de 2 caracteres) para garantizar volumen criptográfico suficiente en cada derivación. En cada tick `1 Hz`:
- **`healthy`**: `OsRng` operativo + $\ge 3$ boyas físicas con telemetría fresca ($< 30\text{ min}$) + $\ge 64$ fragmentos de 2 caracteres en la ventana móvil de `60 s` (con al menos $\ge 16$ pares distintos para detectar fuentes atascadas o repetitivas).
- **`degraded`**: `OsRng` operativo, pero alguna fuente externa cayó por debajo del umbral óptimo (por ejemplo, caída temporal de NOAA o GDELT). Los pulsos públicos se etiquetan `health_status = "degraded"`; las llaves privadas siguen permitidas solo si el solicitante no exige `require_healthy = true`, respaldadas por `OsRng` + las fuentes aún vivas.
- **`halted`**: fallo de `OsRng` o pérdida simultánea de **todas** las boyas y **toda** la marea digital por más de `120 s`. **Regla *fail-closed*:** `/v1/keys/derive` y `/v1/forge/*/finalize` devuelven `503 Service Unavailable` con código `ENTROPY_HALTED`; nunca se emiten llaves débiles ni degradadas silenciosamente.

### 7.3 Errores HTTP Estándar
Todas las respuestas de error siguen formato JSON uniforme `{ error_code, message, architect_version, request_id }`:
- `400 INVALID_COORDINATES` / `INVALID_ZOOM` (fuera de `lat ∈ [-90, 90]`, `lon ∈ [-180, 180]`, `zoom ∈ [0.0, 30.0]`).
- `401 INVALID_SIGNATURE` (firma HMAC de FaceCheck o API key inválida).
- `409 REPLAY_DETECTED` (timestamp de FaceCheck fuera de ±60 s o `event_hash` duplicado en ventana anti-replay).
- `422 PRIVACY_POLICY_VIOLATION` (payload de FaceCheck con campos desconocidos o `fish_id` no hexadecimal de 64 chars).
- `429 RATE_LIMITED` (protección contra abuso en derivación de llaves o forja).
- `503 ENTROPY_HALTED` (protección *fail-closed*).

---

## 8. Estrategia de Pruebas y Criterios de Verificación

1. **Pruebas Unitarias y Vectores Criptográficos Deterministas (`digitalterrakey-crypto` y `digitalterrakey-wave`):**
   - Verificación exacta de `TwoCharFragment` (casos normales y ambos respaldos deterministas sin dígitos o sin letras hex).
   - Vectores conocidos para `BuoyRoot`, separación de dominios `ARCHITECT:v1`, serialización binaria canónica de `PublicPulse`, pruebas de inclusión Merkle por boya (`MerkleInclusionProof`) y verificación `Ed25519`.
   - Mapeo exhaustivo de `zoom` → `SecurityTier` (`T1_ORBIT`, `T2_COASTAL`, `T3_REEF`, `T4_FACE_TO_FACE`) validando tamaños exactos de salida (16, 32, 48, 64 bytes) y formatos (`raw_seed`, `bip39`, `ed25519` + `SLIP-0010`, `secp256k1` + `BIP-32`, `x25519`, `symmetric_aead`).
   - Precisión de `Quadkey` (`u64`) hasta `z = 30` y propagación Haversine de `WaveFront`.
2. **Pruebas Estadísticas de Aleatoriedad y Efecto Avalancha:**
   - Generación de 10,000 llaves y verificación automatizada de: balance de bits ($50\% \pm 1\%$), entropía de Shannon ($\ge 7.98$ bits/byte), prueba Chi-cuadrado uniforme por byte ($p > 0.01$) y efecto avalancha ($\approx 50\%$ de bits cambiados al alterar `lat` o `lon` en $10^{-7}$ grados o `zoom` en $10^{-4}$).
3. **Compilación Cruzada WebAssembly (Gate obligatorio):**
   - `cargo check --target wasm32-unknown-unknown -p digitalterrakey-domain -p digitalterrakey-crypto -p digitalterrakey-wave` y pruebas `wasm-bindgen` garantizando que el cliente web del Sub-proyecto 2 y 3 podrá ejecutar exactamente el mismo código en modo sigilo local.
4. **Pruebas de Integración Sin Red Externa (Mocks Reproducibles):**
   - Servidores mock locales simulando NOAA NDBC, Open-Meteo, GDELT, Wikimedia SSE, Digitraffic Marine AIS, entregas de barcos/aduanas en Faros (`/v1/lighthouses/{id}/dock`) y webhooks firmados de FaceCheck (incluyendo pruebas negativas de firma inválida, replay y campos PII prohibidos).
   - Prueba end-to-end de `WS /v1/stream` emitiendo ticks a 1 Hz, verificación de cadena Ed25519 desde `/.well-known/digitalterrakey.json`, flujo completo de forja interactiva (`/v1/forge/*`) y prueba de regla *fail-closed* (`503 ENTROPY_HALTED`).
5. **Auditoría de Cero Retención:**
   - Prueba automatizada que genera llaves privadas y sesiones de forja con valores centinela conocidos, y luego inspecciona todas las filas de SQLite y el buffer de logs capturado verificando **0 ocurrencias** de secretos, `ClientEntropy` o coordenadas privadas del solicitante.
