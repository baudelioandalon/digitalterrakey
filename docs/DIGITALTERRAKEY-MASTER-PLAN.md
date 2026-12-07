# DigitalTerraKey — Plan Maestro Unificado del Ecosistema Ciberfísico

- **Versión base del Arquitecto:** `ARCHITECT:v1.0.0`
- **Naturaleza del sistema:** Sistema web ciberfísico de entropía criptográfica, mapeo geoespacial del internet real, telemetría defensiva y datos en tiempo real (*Data-as-a-Service*).
- **Documentos ejecutables de Fase 1:**
  - Especificación técnica del núcleo base (completada): `docs/superpowers/specs/2026-12-06-digitalterrakey-core-design.md`
  - Plan de implementación del núcleo base (completado): `docs/superpowers/plans/2026-12-06-digitalterrakey-core.md`
  - **Especificación v1.0.0 — Streaming Distribuido 0-DB, Boyas Globales, MCP Público (`Ríos/Lagos`) y `DigitalPulseStream`:** `docs/superpowers/specs/2026-12-06-digitalterrakey-v1-distributed-mcp-design.md`

---

## 1. Arquitectura Unificada del Ecosistema

```mermaid
flowchart TB
    subgraph PHYS["Capa Física y Real (Superficie)"]
        BUOYS["Boyas Físicas (NOAA NDBC/CO-OPS, Open-Meteo, USGS)"]
        LIGHTHOUSES["Faros y Barcos (UN/LOCODE, Digitraffic AIS, Aduanas)"]
        FACECHECK["FaceCheck (Peces: DigitalPulseStream, Absorciones Master>Edad, KYC/INE sin PII)"]
        PLAYERS["Jugadores Sondeadores (Negocios con/sin FaceCheck · Firma Ed25519)"]
    end

    subgraph NET["Capa Digital Viva (Internet y Seguridad)"]
        TIDE["Marea Digital + Webhooks/GET/POST Verificados (Marcas, Apps, Webs, DBs)"]
        SYMBIONTS["Especies y Simbiontes en Arrecifes (Uber/DiDi/Coca-Cola autocontenidos)"]
        PING["Sondas Ping / Corrientes (Latencia rtt_ms -> Marea/Corriente)"]
        HONEYPOT["Honeypots Defensivos + Simulador de Krakens (is_simulation)"]
        PROBE["Sonda Submarina 3D (Agua Salada/Dulce/Estuarios + Nichos physical_only)"]
    end

    subgraph CORE["DigitalTerraKey Core — Rust Web + WASM + MCP (ARCHITECT:v1.0.0 · 0 DB Streaming)"]
        CRYPTO["digitalterrakey-crypto: 2-char Hash, BLAKE3/SHA3, Argon2id, HKDF, Ed25519, BIP-39/32/SLIP-0010, ZeroizeOnDrop"]
        WAVE["digitalterrakey-wave: Onda Expansiva 1 Hz, Quadkey z=0..30 Cara a Cara, Salud de Entropía Fail-Closed"]
        MCP["digitalterrakey-mcp: Streamable HTTP/SSE (/mcp), Ríos/Lagos por IP (MMDB 0-PII), Tokens Stateless, Anti-Sesgo"]
        API["digitalterrakey-server: Streaming 0-DB (Ring Buffers RAM), Malla Relay Distribuida, OpenAPI 3.1, WS 1 Hz"]
    end

    subgraph OUT["Productos, Mundos y Economía Real ($DTK)"]
        SURFACE["Sub-proyecto 2: La Superficie (Mapa Mundial 1 Hz + Forja 1 dígito/seg, Figma primero)"]
        DEPTHS["Sub-proyecto 3: Las Profundidades Matrix 3D (1ra Persona Ave/Humano/Pez + Ubicación Lat/Lon Compartible)"]
        DAAS["Economía Real & DaaS (Mercaditos Digitales en $DTK, Encuestas Probabilísticas 0-PII, Streams Marcas, Top 5)"]
        COIN["Sub-proyecto 4: Criptomoneda DigitalTerraKey ($DTK — Moneda Nativa de Cambio, Consenso, Ledger y Wallets)"]
    end

    BUOYS --> CORE
    LIGHTHOUSES --> CORE
    FACECHECK --> CORE
    PLAYERS --> CORE
    TIDE --> CORE
    SYMBIONTS --> CORE
    PING --> CORE
    HONEYPOT --> CORE
    PROBE --> CORE

    CORE --> SURFACE
    CORE --> DEPTHS
    CORE --> DAAS
    CORE --> COIN
    DAAS <--> COIN
```

---

## 2. Ontología Unificada del Sistema Ciberfísico

| Elemento del Sistema | Realidad Técnica | Aporte Criptográfico / Valor Comercial |
|---|---|---|
| **Versiones del Arquitecto** | Versionado inmutable (`ARCHITECT:v1.0.0` → `v4.0.0`) con huella `spec_sha256` incrustada en binario y WASM | Trazabilidad histórica equivalente a la Master Key en cada pulso, contrato y llave |
| **Las Boyas** | Estaciones reales oceanográficas, mareógrafos, meteorológicas y sísmicas (NOAA, Open-Meteo, USGS) | Raíces físicas incontrolables ancladas en coordenadas reales del mapa |
| **Los Faros y Barcos** | Puertos reales `UN/LOCODE` + API marítima abierta (Digitraffic AIS) + atraques marítimos/aduanales sin PII | Entropía del comercio marítimo global + ondas expansivas desde puertos + hub de eventos marítimos/aduanales |
| **La Marea Digital** | Flujo en vivo de noticias/fotos/videos (GDELT, Wikimedia SSE, RSS, cuentas geográficas) con extracción de máx. 2 caracteres (`0–9` + `a–f`) | Irreproducibilidad inversa ($>96.8\%$ de truncamiento) + actualización cada `1 Hz` en onda expansiva |
| **Zoom = Nivel de Seguridad** | `Quadkey` `u64` hasta `z=30` (precisión milimétrica "cara a cara") + micro-cursor impredecible en WASM | `T1_ORBIT` (128-bit) → `T2_COASTAL` (256-bit) → `T3_REEF` (384-bit + `Argon2id`) → `T4_FACE_TO_FACE` (512-bit Master Key) |
| **Los Peces (`DigitalPulseStream` / FaceCheck)** | Usuarios pseudonimizados vía HMAC (`fish_id`, cero PII/INE/biometría): nacimientos (`birth`), latidos (`heartbeat`), absorciones (`consume`: Master siempre gana > edad más antigua) y atenuación verificable del pulso al fallecer | Entropía humana real + historial por fecha y filtro `kyc_id_verified` (INE) + continuidad patrimonial criptográfica sin exponer PII |
| **Jugadores Sondeadores** | Navegación en juego con o sin FaceCheck (`anonymous_digital` vs `facecheck_biometric` / `facecheck_kyc_verified`) | Sondeo de negocios cercanos con **hash + firma `Ed25519`** + detección automática de nichos `physical_only` e incentivos en `$DTK` |
| **Marcas, Simbiontes y Arrecifes** | API de registro para marcas; apps, webs y DBs comunicándose vía **webhooks y GET/POST verificados** que auto-generan enlaces; especies complementarias/simbiontes (`Uber/DiDi/Coca-Cola`) y taxonomía marina (*agua salada*, *agua dulce*, *estuarios*) | Visualización 3D Matrix autocontenida del internet vivo + stream digital de marcas + **Radar B2B de locales físicos sin web/app** |
| **Honeypots y Krakens** | Sensores señuelo defensivos (servicio con FaceCheck) + caídas masivas de internet + simulador marcado `is_simulation: true` | Alertas digitales en vivo (`KrakenAlert`) + entropía defensiva (`KRAKEN_ALERT`) |
| **Economía Real, Encuestas y `$DTK`** | Mercaditos digitales en tiempo real, ubicación compartible `(lat, lon)` (*como pasar el celular sin pasarlo*), encuestas probabilísticas (`Bernoulli`, `Binomial`, `Poisson`, `Exponencial`, `Normal`, `Uniforme`), mapa de calor `Quadkey` y Top 5 plazas | **Circuito económico real incrustado con `$DTK` como moneda de cambio nativa** en compras, anuncios locales, streams de marcas, sorteos `Ed25519` y **API Keys DaaS por `scopes`** |

---

## 3. Plan Maestro Unificado por Fases (4 Sub-proyectos, 1 Sola Hoja de Ruta)

### Fase 1A — Núcleo Base (`ARCHITECT:v1.0.0`) *(Completado y verificado)*
Construcción completa del núcleo compilado en **Rust** + **WASM** siguiendo las 9 tareas en `docs/superpowers/plans/2026-12-06-digitalterrakey-core.md` (`52/52` pruebas pasando, `0` warnings en Clippy y 3 crates `wasm32-unknown-unknown`).

### Fases 1B a 1D — Catálogo Estructural Distribuido (`< 5 MB`), Streaming Puro `1 Hz`, MCP Público y Navegación Tipo Pez *(Especificación lista en `docs/superpowers/specs/2026-12-06-digitalterrakey-v1-distributed-mcp-design.md`)*
- **Fase 1B (Catálogo Estructural `DTK_CATALOG:v1.0.0` + Streaming Puro 0-DB + Boyas Globales Bulk):** separación limpia entre 7 tablas estructurales versionadas (`< 5 MB`: `world_genesis` `DTK-W01` `Día 0 / Seg 0`, boyas, faros, taxonomía de especies de peces/cardúmenes/ecosistemas, cauces MCP, sensores y control de acceso) y motor `LiveStreamEngine` 100% RAM (`0` disco a `1 Hz`), modo `--mode relay` verificado con `Ed25519`, e ingestores *bulk* reales (NOAA NDBC ~787, CO-OPS 303, USGS, Open-Meteo Marine).
- **Fase 1C (Servidor MCP Público `crates/digitalterrakey-mcp` + Peces FaceCheck + 1ª Persona Pez):** `/mcp` (JSON-RPC 2.0 + SSE `1 Hz`), tokens stateless (`dtk_stream_*` / `dtk_live_*`), 3 colas aisladas + anti-sesgo (1 hoja `BLAKE3`/cuenca/tick), lector MMDB local en RAM (cero IP guardada), ontología definitiva **`1 Pez = 1 cuenta FaceCheck`** (verificaciones = latidos/comida en su estela ECG `DigitalPulseStream` `ACTIVE → FADING → FLATLINE`), y `active_school_delta` para navegación tipo Pez en 1ª persona.
- **Fase 1D (Producción 24/7 + Mapa Mundo Plano + 1ª Persona Pez en `https://digitalterrakey.com` + Puente FaceCheck):** Docker Compose open-source (`api`/`mcp.digitalterrakey.com` + `--profile relay`), Mapa Mundo Plano (Robinson) y Navegación Tipo Pez en 1ª persona conectados por `WSS` en `https://digitalterrakey.com` (Hostinger por SSH), y emisor asíncrono no bloqueante en el backend de **FaceCheck** invocando `dtk_push_facecheck_pulse` en cada enrolamiento y verificación.

*(Detalle histórico de los 6 pasos base de Fase 1A:)*

1. **Paso 1 — Base, Toolchain Rust/WASM, Manifiesto `ARCHITECT:v1.0.0` y `digitalterrakey-domain`** *(Tarea 1)*
   - Entorno Rust estable + target `wasm32-unknown-unknown`, manifiesto inmutable `docs/architect/v1.0.0.md` y todos los tipos puros (Boyas, Faros/Aduanas, Marea, Peces/Absorciones/Dieta/KYC, Jugadores Sondeadores, Arrecifes/Nichos, Krakens/Honeypots, Ping/Corrientes, Mapa de Calor y `SecurityTier` `T1..T4`).
2. **Paso 2 — Núcleo Criptográfico Integrado (`digitalterrakey-crypto`, Nativo + WASM)** *(Tareas 2 y 3)*
   - Extracción determinista de 2 caracteres, separación de dominios `ARCHITECT:v1`, árbol Merkle `BLAKE3` + pruebas de inclusión on-chain, firma `Ed25519` de pulsos y lugares sondeados, KDF escalado por zoom (`128 → 512 bits` + `Argon2id`), wallets (`BIP-39`, `SLIP-0010` `Ed25519`, `BIP-32` `secp256k1`, `X25519`, `AES-256`), `ZeroizeOnDrop` y suite estadística de **10,000 llaves**.
3. **Paso 3 — Motor Espacial y Onda Expansiva a 1 Hz (`digitalterrakey-wave`, Nativo + WASM)** *(Tarea 4)*
   - `Quadkey` (`u64`, `z=0..=30`), propagación geodésica Haversine desde boyas y faros, buffer móvil de `60 s`, salud de entropía (`healthy`/`degraded`/`halted`) y prueba de avalancha en micro-desplazamientos.
4. **Paso 4 — Conectores Ciberfísicos Reales (`digitalterrakey-ingestors`)** *(Tareas 5 y 6)*
   - *Circuit breakers*, timeouts y backoff para Boyas (NOAA NDBC/CO-OPS, Open-Meteo, USGS), Marea (GDELT, Wikimedia SSE, RSS), Faros marítimos (**Digitraffic Marine AIS** + 6 puertos `UN/LOCODE`), Sondas HTTP Ping/Corrientes (Microsoft, Disney, Cloudflare, Wikimedia) y verificador HMAC-SHA256 anti-replay cero-PII de **FaceCheck**.
5. **Paso 5 — Servidor Web, SQLite WAL (14 Tablas Públicas), OpenAPI 3.1 y Stream a 1 Hz (`digitalterrakey-server`)** *(Tareas 7 y 8)*
   - Orquestador real `1 Hz` + todas las rutas web: descubrimiento (`/.well-known/digitalterrakey.json`, `/v1/architect/versions`, `/v1/openapi.json`), faro verificable y pruebas Merkle (`/v1/beacon/*`), Boyas (`/v1/buoys`), Faros y atraque aduanal (`/v1/lighthouses/*`), Peces por fecha/INE y perfil con absorciones/dieta (`/v1/fish/{fish_id}/snapshots`, `/v1/fish/{fish_id}/profile`), Sondeo de negocios en juego (`/v1/probe/scan`), Forja interactiva (`/v1/forge/*`), Derivación de llaves *fail-closed* `503` (`/v1/keys/derive`), Honeypots y simulador Kraken (`/v1/threat/*`), Corrientes/Mapa de calor/Top plazas/API Keys comerciales (`/v1/ping/currents`, `/v1/insights/*`, `/v1/data/api-keys`), Arrecifes (`/v1/reefs`) y `WS /v1/stream`.
6. **Paso 6 — Auditoría de Cero Retención, Verificación Completa y Cierre** *(Tarea 9 + Revisión Final)*
   - Prueba automatizada con valores centinela demostrando **0 filtraciones** de secretos, compromisos, API keys en claro o coordenadas privadas en las 14 tablas SQLite; `cargo test --workspace --release`, `cargo clippy -- -D warnings` y compilación cruzada a `wasm32-unknown-unknown`.

---

### Fase 2 — Sub-proyecto 2: La Superficie (`ARCHITECT:v2.0.0`) *(Figma primero)*
- **Diseño y aprobación en Figma:** tokens visuales Matrix-oceánicos, paleta, tipografía y flujos responsivos antes de escribir código frontend.
- **Aplicación Web del Mapa Mundial en Vivo:**
  - Mapa interactivo con Boyas, Faros portuarios con arribos de barcos, ondas expansivas a `1 Hz`, mapa de calor anonimizado, alertas Kraken y cardúmenes de peces FaceCheck (clic en un pez para ver peces absorbidos y comida por hora/día/semana/mes).
  - **Forja Interactiva en WASM (Modo Sigilo Local):** elegir 1 dígito por segundo o hacer zoom libre hasta `z=30` ("cara a cara") capturando la micro-posición impredecible del cursor localmente en el navegador sin enviar jamás coordenadas ni llaves al servidor.
  - Consola de API, emisión de API Keys comerciales y verificador de firmas `Ed25519` / pruebas Merkle.

---

### Fase 3 — Sub-proyecto 3: Las Profundidades, Primera Persona y Economía Viva (`ARCHITECT:v3.0.0`) *(Figma primero)*
- **Diseño y aprobación en Figma:** interfaz de inmersión submarina, HUD en primera persona, mercaditos digitales y panel comercial de nichos.
- **Sonda Topológica, Webhooks Verificados y Simbiontes:** crawler distribuido + API abierta para marcas, aplicaciones, webs y bases de datos comunicándose mediante **webhooks y GET/POST verificados** que auto-generan enlaces, agrupando especies complementarias y simbiontes (`Uber`, `DiDi`, `Coca-Cola`) por ecosistema marino (*agua salada*, *agua dulce*, *estuarios*) y alimentando automáticamente el **Radar de Nichos `physical_only`**.
- **Explorador 3D en Primera Persona (WebGL / Three.js — Visión Matrix):** fusión de cables submarinos/IXPs con galaxias de tráfico web, navegando en primera persona como **Pez** (guiado por la marea entre URLs/videos/imágenes/reels), **Humano** (en tierra firme entre locales y mercaditos) o **Ave** (aspectos aéreos), más **ubicación virtual compartible `(lat, lon)`** para ver exactamente los mismos anuncios digitales de un lugar (*"como pasarle tu celular sin pasárselo"*).
- **Mercaditos Digitales en Tiempo Real y Encuestas Probabilísticas:** publicación de mercados vivos (reemplazando estados efímeros de WhatsApp) para compraventa en línea real, acompañados de generación de encuestas vivas y analítica estadística (`Bernoulli`, `Binomial`, `Poisson`, `Exponencial`, `Normal`, `Uniforme` verificable) sobre datos reales sin PII.
- **Modo Juego Sondeador:** jugadores con o sin FaceCheck explorando lugares/negocios reales cercanos y visualizando en vivo su hash firma digital `Ed25519`.

---

### Fase 4 — Sub-proyecto 4: Criptomoneda DigitalTerraKey (`$DTK`) y Economía Real Incrustada (`ARCHITECT:v4.0.0`)
- **Moneda nativa de cambio del ecosistema (`$DTK`):** toda la economía real incrustada en DigitalTerraKey (compras y ventas en **Mercaditos Digitales**, anuncios geolocalizados por `(lat, lon)`, suscripción al stream de marcas registradas, consultas comerciales `DaaS`, recompensas a Jugadores Sondeadores, sorteos verificables `Ed25519` y atestaciones aduanales/marítimas) cotiza, liquida y circula directamente sobre **`$DTK`** (con equivalencia referencial local opcional, nunca dependiente de fiat).
- **Especificación económica, legal y de consenso:** arquitectura basada en `Ed25519` + `PublicPulse` como faro de épocas y pruebas Merkle `BLAKE3` on-chain, tokenomics ligados al tráfico real, protección anti-Sybil apoyada en atestaciones `kyc_id_verified` sin PII, continuidad/herencia conectada al **`DigitalPulseStream`**, auditoría criptográfica externa y wallets construidas directamente sobre `digitalterrakey-crypto` (`BIP-39` / `SLIP-0010` / `BIP-32`).

---

## 4. Principios Inmutables Transversales (Fases 1 a 4)

1. **Privacidad y cumplimiento (LFPDPPP / GDPR):** Cero PII, cero vectores biométricos, cero imágenes/claves de INE y cero datos aduanales confidenciales en DigitalTerraKey.
2. **Cero retención de secretos:** Ninguna llave privada, semilla o coordenada privada del usuario se persiste en disco ni en logs.
3. **Figma primero para toda UI:** Las Fases 2 y 3 requieren aprobación visual y de tokens en Figma antes de implementar interfaces.
4. **Simulaciones etiquetadas:** Todo simulacro de caída masiva / Kraken lleva `is_simulation: true` explícito.
5. **Verificación antes de completar:** Cada fase exige pruebas automatizadas, auditoría de contratos/OpenAPI y revisión de código antes de integrarse a `main`.

---

## 5. Gobernanza Open Source en GitHub (Control Exclusivo del Propietario)

DigitalTerraKey se publicará como **proyecto de código abierto en GitHub** bajo licencia **Apache-2.0** (estándar en infraestructura criptográfica Rust con concesión explícita de patentes y protección de marca), garantizando que **únicamente el propietario (Baudelio) autoriza cambios en `main`**:

- **Archivos base del repositorio público:** `LICENSE` (Apache-2.0), `README.md`, `CONTRIBUTING.md`, `SECURITY.md` (divulgación responsable criptográfica), `.github/CODEOWNERS` (`* @<owner-github>`) y `.github/workflows/ci.yml` (CI automático en cada Pull Request: `cargo test --workspace`, `cargo clippy -- -D warnings` y `cargo check --target wasm32-unknown-unknown`).
- **Protección de rama `main` en GitHub:**
  - Prohibición de `push` directo o *force push* a `main` por terceros.
  - Todo cambio externo entra vía Pull Request con CI verde obligatorio.
  - Aprobación obligatoria de **CODEOWNERS** (solo tu usuario de GitHub puede autorizar el merge).
  - Ninguna clave privada, secreto de FaceCheck ni credencial real se sube jamás al repositorio (`.env` ignorado + auditoría de cero secretos).

