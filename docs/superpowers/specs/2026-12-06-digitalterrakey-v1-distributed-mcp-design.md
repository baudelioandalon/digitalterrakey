# DigitalTerraKey v1.0.0 (MVP) — Especificación Definitiva: Catálogo Estructural Distribuido (`< 5 MB`), Streaming Puro `1 Hz`, MCP y Navegación Tipo Pez en 1ª Persona

- **Estado:** Lista para aprobación final antes del Plan de Implementación
- **Versión base del protocolo:** `ARCHITECT:v1.0.0` (compatible hacia adelante con `v2.0.0` → `v4.0.0`)
- **Versionado dual desacoplado:**
  - **Estructura persistente distribuida:** `DTK_CATALOG:v1.0.0` (`< 5 MB`, firmado `Ed25519`, replicable vía Git / SQLite ligero / HTTP / IPFS)
  - **Contenido vivo en tiempo real:** `DTK_STREAM:v1.0.0` (`0` bytes de contenido en disco, 100% RAM ring buffers `< 128 MB` + malla distribuida de relays)
- **Licencia:** `Apache-2.0` (100% código abierto)

---

## 1. Principio Central: Esqueleto Estructural (`< 5 MB`) + Contenido 100% Streaming (`0` bytes en disco)

DigitalTerraKey separa estrictamente **la anatomía del mundo** (que casi no crece y necesita coherencia estructurada en todos los nodos open-source) del **flujo vivo de información** (que corre a `1 Hz` en memoria y jamás se almacena en disco):

```mermaid
flowchart LR
    subgraph CAT["1. SÍ SE ALMACENA — Catálogo Estructural DTK (< 5 MB)\nDTK_CATALOG:v1.0.0 · Firmado Ed25519 · Replicable por cualquier nodo en < 1 s"]
        C1["world_genesis + architect_versions\n(DTK-W01, Día 0 Seg 0, pubkey Ed25519)"]
        C2["catalog_buoys (~1,100) + catalog_lighthouses (UN/LOCODE)"]
        C3["taxonomy_ecosystems + taxonomy_reefs\n(agua salada/dulce/estuarios, arrecifes)"]
        C4["taxonomy_fish_species + taxonomy_schools\n(especies de peces, reglas Master>Edad, cardúmenes)"]
        C5["catalog_basins (cauces Ríos/Lagos MCP) + catalog_sensors + catalog_access_control"]
    end

    subgraph STR["2. NO SE ALMACENA — Streaming Puro en Tiempo Real (0 bytes de contenido en disco)\nDTK_STREAM:v1.0.0 · RAM Ring Buffers (< 128 MB) · Hash-and-Discard"]
        T1["Lecturas físicas bulk en RAM (NOAA NDBC 787+, CO-OPS 303, USGS, Open-Meteo, AIS)"]
        T2["Entradas MCP (/mcp): IP pública -> MMDB RAM -> ciudad -> descarte inmediato"]
        T3["Peces FaceCheck vivos (1 Pez = 1 Cuenta)\nEnrolamientos/verificaciones = latidos y comida en su estela ECG DigitalPulseStream"]
        T4["Motor 1 Hz: Letras viajeras 2-char + Llave Digital de la Tierra (Ed25519)"]
    end

    subgraph EXP["3. Experiencias y Consumidores en Tiempo Real"]
        MAP["Mapa Mundo Plano (Robinson)\nhttps://digitalterrakey.com"]
        FPS["Navegación Tipo Pez en 1ª Persona\n(corrientes DigitalPulseStream + captura 2-char + forja WASM)"]
        RELAY["Nodos Relay Comunitarios Open Source (0 DB)\nVerifican Ed25519 y retransmiten"]
        FC["Backend FaceCheck\nEnvía enrolamientos/latidos al MCP y guarda sus propios recibos firmados"]
    end

    CAT -->|"Hidrata estructura en < 1 s"| STR
    STR -->|"WS /v1/stream + SSE /mcp (1 Hz)"| MAP & FPS & RELAY & FC
```

### Qué SÍ se almacena en el Catálogo Estructural (`DTK_CATALOG:v1.0.0`, `< 5 MB`)

| # | Entidad estructural | Contenido exacto almacenado | Lo que **NO** entra al catálogo (va solo por streaming) |
|---|---|---|---|
| **1** | `world_genesis` y `architect_versions` | `world_id` (`DTK-W01`), `genesis_unix_sec` (`Día 0, Segundo 0`), `beacon_pubkey_hex` inmutable, `ARCHITECT:v1.0.0`, `spec_sha256`. | Las `86,400` llaves/pulsos diarios (solo anillo de `60 s` en RAM + puntero opcional de cabeza de `256 B`). |
| **2** | `catalog_buoys` y `catalog_lighthouses` | Estación (`buoy_id`, `source_kind`, nombre, `(lat, lon)` reales) y puertos `UN/LOCODE` (`MXZLO`, `MXVER`, `USLAX`, `NLRTM`, `SGSIN`, `FIHEL`). | Series históricas de oleaje, mareas, viento, presión o rutas AIS. |
| **3** | `taxonomy_ecosystems` y `taxonomy_reefs` | Tipos de agua (`agua_salada`, `agua_dulce`, `estuario`), regiones oceánicas y ficha estructural de arrecifes/nichos (`reef_id`, `quadkey`, categoría, `presence_state`). | Contenido web, tráfico de navegación o logs de usuarios. |
| **4** | `taxonomy_fish_species` y `taxonomy_schools` | Tipos de peces (`anonymous_digital`, `facecheck_standard`, `facecheck_kyc_verified`, `facecheck_master`, simbiontes), silueta/color/velocidad, regla `Master > Edad` y definición de **cardúmenes / corredores oceánicos**. | Datos personales de usuarios FaceCheck, fotos, biometría, nombres, INE ni historial de latidos. |
| **5** | `catalog_basins` | Ficha fija de cauces registrados en MCP (`basin_id`, `kind: river|lake`, nombre público, `expected_hz`, ciudad declarada, `token_sha256` o pubkey del emisor). | Payloads crudos enviados por agentes o direcciones IP públicas. |
| **6** | `catalog_sensors` | Lista de targets Ping globales (`Microsoft`, `Disney`, `Cloudflare`, `Wikimedia`) y definición de sensores honeypot defensivos. | Historial de `rtt_ms` ni tráfico crudo de ataques. |
| **7** | `catalog_access_control` | `key_id`, `client_name`, `key_sha256`, `scopes`, `enabled` y revocaciones de tokens stateless `dtk_stream_*` / `dtk_live_*`. | Credenciales, semillas o llaves privadas en claro. |

---

## 2. Ontología Definitiva de los Peces FaceCheck y Navegación en 1ª Persona

### 2.1 Regla de Identidad Única (`1 Pez = 1 Cuenta FaceCheck`)
- **Un Pez = una cuenta persistente de FaceCheck** representada únicamente por `fish_id = HMAC-SHA256(clave_privada_facecheck, user_id)` (64 hex, **0 fotos, 0 biometría, 0 nombre, 0 INE**).
- **Cada enrolamiento (`birth`)** hace nacer al pez en su cardumen oceánico, registra su segundo de nacimiento (`born_existence_seq`) y enciende su **`DigitalPulseStream`**.
- **Cada verificación en FaceCheck (`heartbeat`)** **NO crea un pez nuevo**: es un **latido / comida** que alimenta a ese pez, hace brillar su **estela ECG `DigitalPulseStream`**, incrementa su contador de actividad (`hora / día / semana / mes` conservado en FaceCheck con recibos firmados `Ed25519` de DTK) y dispara un fragmento irreversible de 2 caracteres (`BIO_PULSE`) hacia la **Llave Digital de la Tierra (`1 Hz`)**.
- **Ciclo vital `DigitalPulseStream`:**
  - `ACTIVE`: latiendo dentro de la ventana activa.
  - `FADING`: amplitud ECG atenuándose al bajar la frecuencia de verificaciones.
  - `FLATLINE`: inactividad prolongada o cierre criptográfico emitido por FaceCheck (`PULSE ENDED · 0 PII`), listo para continuidad en Fase 4.
- **Autoridad de absorción (`Master > Edad`):** el linaje oficial de absorciones solo lo confirman eventos `consume` firmados con `HMAC-SHA256` por FaceCheck (protegiendo integridad KYC); las interacciones lúdicas de 1ª persona emiten eventos de juego sin corromper registros KYC.

### 2.2 Contrato de Navegación Tipo Pez en Primera Persona (sobre `DTK_STREAM:v1.0.0`)
Cualquier persona entra al océano en primera persona desde `https://digitalterrakey.com/#juego` (y en Fase 3 en WebGL 3D) **navegando como un Pez**:
- **Identidad del jugador:**
  - Sin FaceCheck: navega como pez `anonymous_digital` (especie base en `taxonomy_fish_species`, 0 registro).
  - Con cuenta FaceCheck vinculada: navega con su propio pez `facecheck_kyc_verified` o `facecheck_master`, proyectando en vivo su estela ECG `DigitalPulseStream` al nadar.
- **Qué recibe el cliente en primera persona del stream `1 Hz` (`WS /v1/stream`):**
  1. **Corrientes `DigitalPulseStream` navegables:** vectores de corriente y estelas ECG activas de otros peces del cardumen cercano (`fish_id` truncado, especie, estado `ACTIVE/FADING/FLATLINE`, posición relativa, último pulso/comida de verificación y fragmento `2-char` en vuelo).
  2. **Anclas espaciales del sector:** boyas reales cercanas (`NOAA NDBC/DART/CO-OPS`), faros `UN/LOCODE`, ríos/lagos MCP entrando desde ciudades vecinas, arrecifes y alertas Kraken (`is_simulation` explícito).
  3. **Forja interactiva sin custodia:** mientras el jugador nada en primera persona y apunta/captura fragmentos `2-char` (`0–9` + `a–f`) de boyas, ríos MCP o pulsos `BIO_PULSE`, su navegador/WASM deriva la llave efímera localmente en RAM (`ZeroizeOnDrop`, zoom hasta `z=30` / `512 bits`) sin enviar jamás secretos al servidor.

---

## 3. Resolución Integral de los 12 Hoyos de Coherencia y Escalabilidad (`v1.0.0`)

| # | Hoyo detectado | Fase | Solución definitiva en esta arquitectura |
|---|---|---|---|
| **01** | Explosión de disco (`15.5 GB/día` en `public_pulses`) | **Fase 1B** | **Eliminado:** solo se guarda el Catálogo Estructural (`< 5 MB`); los pulsos `1 Hz` viven en un ring buffer en RAM de `60 s` y se transmiten por streaming. |
| **02** | Versionado evolutivo sin migraciones SQL pesadas | **Fase 1B** | Doble versionado limpio: `DTK_CATALOG:v1.0.0` (migraciones mínimas solo sobre las 7 tablas estructurales `< 5 MB`, verificadas con `SHA-256`) + `DTK_STREAM:v1.0.0` (envolventes de stream aditivos). |
| **03** | Identidad génesis (`Día 0, Segundo 0` + `DTK-W01`) tras reinicio | **Fase 1B** | `world_genesis` vive en el Catálogo Estructural con `genesis_unix_sec` y `beacon_pubkey_hex` inmutables (arranque *fail-closed* `ERR_BEACON_KEY_MISMATCH`); `elapsed_since_genesis_sec` es matemático y `prev_pulse_hash` / `existence_seq` resincronizan desde peers vivos o un puntero de cabeza de `256 B`. |
| **04** | Contención `Mutex<PublicStore>` bloqueando `tokio` a `1 Hz` | **Fase 1B** | El bucle `1 Hz` opera 100% en RAM lock-free / `RwLock` rápido (`InMemoryRingSink`); el Catálogo Estructural se carga en memoria al arrancar y solo escribe ante cambios administrativos infrecuentes. |
| **05** | Solo 8 boyas estáticas en `seed_default_buoys()` | **Fase 1B** | Ingestores *bulk* reales en segundo plano refrescando las boyas del catálogo y sus lecturas en RAM: **NOAA NDBC `latest_obs.txt` (~787 estaciones / 5 min)**, **NOAA CO-OPS `stations.json` (303 / 6 min)**, **USGS `all_hour.geojson` (60 s)**, **Open-Meteo Marine** (Hemisferio Sur y costas MX) y **Digitraffic AIS** (tope `MAX_BUOYS = 2048`). |
| **06** | Flooding / sesgo de entropía al abrir MCP público | **Fase 1C** | **3 colas aisladas por prioridad** (`physical_tx` protegida, `verified_tx` FaceCheck + `dtk_stream_*`, `public_mcp_tx` con *token-bucket* por `ip_window_hash` RAM) + **máximo 1 hoja `BLAKE3` por cuenca por tick** mezclada con ~1,000+ boyas oceánicas incontrolables. |
| **07** | Ausencia de servidor MCP y modelo `River` / `Lake` | **Fase 1C** | Nuevo crate `crates/digitalterrakey-mcp` montado en `digitalterrakey-server` (`POST/GET /mcp`, JSON-RPC 2.0 `2025-03-26` + SSE `1 Hz`), cauces registrados en `catalog_basins` y frecuencias `observed_hz` calculadas en vivo en RAM. |
| **08** | Geolocalización por IP pública sin guardar IPs ni PII | **Fase 1C** | Lector offline **DB-IP Lite / MaxMind GeoLite2-City `.mmdb`** en RAM (`<0.1 ms`), lista `DIGITALTERRAKEY_TRUSTED_PROXIES`, cuantización a ciudad (`~0.1°` / `Quadkey z=9`), 0 logging de IPs y verificación en `zero_retention_audit.rs`. |
| **09** | Autenticación escalable sin cuello de botella de DB | **Fase 1C** | Tokens firmados stateless (`dtk_stream_*` y `dtk_live_*`, `Ed25519`) verificables en nanosegundos en RAM + revocaciones sincronizadas desde `catalog_access_control` (`< 50 KB`). |
| **10** | Coherencia de `DigitalPulseStream`, anti-replay y 1ª persona Pez | **Fase 1C** | Ventana estricta anti-replay (`±60 s` + anillo `120 s` RAM), estado `ACTIVE/FADING/FLATLINE` en cardumen vivo RAM, separación estricta entre `consume` KYC (solo FaceCheck) y acciones de juego 1ª persona, y delta de stream listo para vista Pez en 1ª persona. |
| **11** | Integración real con el backend de FaceCheck | **Fase 1D** | Emisor asíncrono no bloqueante (*outbox*) en FaceCheck: calcula `fish_id = HMAC-SHA256(secret, user_id)` localmente y llama a `dtk_push_facecheck_pulse` en cada enrolamiento/verificación guardando sus propios `BioSnapshotReceipt` firmados. |
| **12** | Escala distribuida open-source, límites HTTP y producción 24/7 | **Fase 1C–1D** | Modo **`--mode relay`** (nodos comunitarios 0-DB que replican `DTK_CATALOG` `< 5 MB` + verifican `Ed25519` en RAM y hacen *fan-out* de `WS /v1/stream` y `SSE /mcp`), `RequestBodyLimitLayer` (`64 KiB` en `/mcp`), CORS explícito para `https://digitalterrakey.com`, `/v1/health/metrics`, `Docker Compose` + Caddy TLS para `api`/`mcp.digitalterrakey.com`, y `scripts/verify_all.sh`. |

---

## 4. Contrato del Stream `DTK_STREAM:v1.0.0` (Mapa Plano + 1ª Persona Pez + MCP)

Al conectar a `WS /v1/stream` o `GET /mcp` (SSE):
1. **Handshake inicial (`catalog_sync`):** entrega la versión y firma del Catálogo Estructural (`DTK_CATALOG:v1.0.0`, boyas, faros, especies de peces, cardúmenes, arrecifes y cauces activos).
2. **Delta cada `1 Hz` (`tick_delta`, ~2–6 KB):**
   - `world_id` (`DTK-W01`), `existence_seq` (`#000,042,819`), `elapsed_since_genesis_sec` (`Día 0, Seg 0` + contador real), `health_status`.
   - `earth_key_pulse`: `prev_pulse_hash`, `buoys_merkle_root`, `basins_merkle_root`, `tide_batch_hash`, `pulse_hash`, `signature_hex`.
   - `traveling_fragments`: fragmentos `2-char` en vuelo desde boyas físicas, ríos/lagos MCP (ciudad aproximada + `observed_hz`) y latidos FaceCheck (`BIO_PULSE`).
   - `active_school_delta`: peces activos en el sector/cardumen (`fish_id` truncado, `species_id`, `is_master`, `pulse_state`, posición de nado, amplitud ECG `DigitalPulseStream` y último pulso/verificación) para pintar tanto el **Mapa Mundo Plano** como la **Navegación Tipo Pez en 1ª Persona**.

---

## 5. Herramientas del Servidor MCP (`crates/digitalterrakey-mcp`)

- `dtk_push_pulse`: envía datos al río público anónimo (`river:public-global`, rate-limit RAM) o a un río/lago propio (`dtk_stream_*`). **Hash-and-Discard** inmediato en RAM + ciudad aproximada por MMDB (0 IP guardada).
- `dtk_push_facecheck_pulse`: recibe enrolamiento (`birth`), verificación/latido (`heartbeat`), absorción oficial (`consume`) o cierre (`pulse_end`) firmado con `HMAC-SHA256` por FaceCheck (`deny_unknown_fields`, 0 PII) → devuelve `BioSnapshotReceipt` firmado `Ed25519` con `existence_seq`.
- `dtk_register_basin`: registra un nuevo cauce estructural (`river` o `lake`) en `catalog_basins` y emite un token stateless `dtk_stream_*`.
- `dtk_get_earth_key_pulse`: devuelve la **Llave Digital de la Tierra** del segundo actual + reloj `Día 0 / Segundo 0` + `DTK-W01 · #existence_seq`.
- `dtk_get_catalog_and_live_state`: devuelve el catálogo estructural versionado (`DTK_CATALOG:v1.0.0`) + snapshot instantáneo en RAM de boyas, ríos/lagos y cardumen vivo.
- **Recursos MCP:** `dtk://genesis`, `dtk://catalog/v1`, `dtk://pulse/latest`, `dtk://basins/live`, `dtk://school/active`.

---

## 6. Fases de Implementación Ordenadas

1. **Fase 1B — Catálogo Estructural Versionado (`< 5 MB`) + Streaming Puro 0-DB + Boyas Globales Bulk:**
   - Separar `DtkCatalogStore` (7 tablas estructurales versionadas `DTK_CATALOG:v1.0.0` con migraciones `SHA-256` + `world_genesis` fail-closed) de `LiveStreamEngine` (`InMemoryRingSink`, 0 disco a `1 Hz`).
   - Implementar `existence_seq`, `elapsed_since_genesis_sec`, modo `--mode relay` verificado con `Ed25519`, e ingestores *bulk* reales (**NOAA NDBC ~787**, **CO-OPS 303**, **USGS**, **Open-Meteo Marine**).
2. **Fase 1C — Crate `digitalterrakey-mcp` + IP MMDB 0-PII + `DigitalPulseStream` + Contrato 1ª Persona Pez:**
   - Implementar `/mcp` (JSON-RPC 2.0 + SSE `1 Hz`), 3 colas aisladas por prioridad + anti-sesgo (1 hoja `BLAKE3`/cuenca/tick), tokens stateless `dtk_stream_*` / `dtk_live_*`, lector offline MMDB en RAM, estado `ACTIVE/FADING/FLATLINE` del cardumen vivo, `active_school_delta` para vista 1ª persona tipo Pez, CORS, límites HTTP y `/v1/health/metrics`.
3. **Fase 1D — Producción 24/7 + Mapa Mundo Plano + Navegación 1ª Persona Pez en `https://digitalterrakey.com` + Puente FaceCheck:**
   - `Dockerfile` + `docker-compose.yml` open-source (Faro `api`/`mcp.digitalterrakey.com` + `--profile relay`).
   - Actualizar `web/` en Hostinger por SSH (`https://digitalterrakey.com`) integrando el **Mapa Mundo Plano real (Robinson)** con las boyas reales, peces FaceCheck, letras viajeras, reloj `Día 0 / Seg 0` y la **Navegación Tipo Pez en 1ª Persona** conectada por `WSS` al stream real `1 Hz`.
   - Emisor asíncrono no bloqueante en el backend de **FaceCheck** invocando `dtk_push_facecheck_pulse` en cada enrolamiento y verificación.
4. **Fases 2 a 4:** Colectores Edge MCP por continente, nodos indexadores comunitarios opcionales (`sqlite-archive` / Parquet / IPFS), Explorador 3D completo (Figma primero), quórum umbral `FROST Ed25519` y economía `$DTK`.
