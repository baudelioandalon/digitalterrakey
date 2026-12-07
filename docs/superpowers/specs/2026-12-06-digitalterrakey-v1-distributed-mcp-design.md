# DigitalTerraKey v1.0.0 (MVP) — Arquitectura de Streaming Distribuido en Tiempo Real (Cero Base de Datos en el Núcleo)

- **Estado:** Propuesta arquitectónica para revisión y aprobación
- **Versión base del protocolo:** `ARCHITECT:v1.0.0` (compatible hacia adelante con `v2.0.0` → `v4.0.0`)
- **Versión del esquema de stream:** `DTK_STREAM:v1.0.0` (versionado de eventos en lugar de migraciones SQL)
- **Licencia:** `Apache-2.0` (100% código abierto)
- **Naturaleza del núcleo:** **Motor puro de streaming ciberfísico en tiempo real — SIN base de datos en el camino crítico (`0` tablas SQLite/Postgres en producción, 100% RAM + ring buffers acotados + malla distribuida de streaming).**

---

## 1. Por qué "Cero Base de Datos, Solo Streaming" Resuelve los Mayores Hoyos de Golpe

Al eliminar la base de datos del núcleo de DigitalTerraKey y tratar todo el sistema como un **flujo oceánico vivo en RAM**:

1. **Explosión de disco eliminada (`0 bytes/día`):** con ~1,000+ boyas reales a `1 Hz`, una DB relacional acumulaba ~15.5 GB/día (~5.6 TB/año). En modo *streaming puro* el consumo de disco es **cero** y la RAM permanece constante (`< 128 MB`) gracias a *ring buffers* de tamaño fijo.
2. **Privacidad y Cero Retención por construcción física (`LFPDPPP` / `GDPR`):** no solo prometemos no guardar IPs públicas, payloads MCP, fotos, biometría, INE ni semillas privadas: **no existe ninguna base de datos donde pudieran quedar almacenados**. Todo dato entra a RAM, pasa por **Hash-and-Discard** (máximo 2 caracteres `0–9` + `a–f`) y se desvanece al terminar el segundo.
3. **Latencia sub-milisegundo a `1 Hz`:** desaparece el cuello de botella `Mutex<PublicStore>` sobre `tokio`. El tick de `1 Hz` nunca espera a disco.
4. **Escalabilidad distribuida open-source real:** cualquier nodo en cualquier país se conecta al stream firmado `Ed25519` (`WS /v1/stream`, `SSE /mcp` o malla P2P/NATS), verifica criptográficamente cada segundo en RAM y retransmite a sus propios usuarios sin administrar bases de datos ni migraciones.

---

## 2. Arquitectura del Océano en Tiempo Real (Malla Distribuida 0-DB)

```mermaid
flowchart LR
    subgraph PHYS["Fuentes Físicas Reales (RAM Refresh)"]
        NDBC["NOAA NDBC Bulk\n(~787 boyas / 5 min)"]
        COOPS["NOAA CO-OPS\n(303 mareógrafos / 6 min)"]
        USGS["USGS Sísmica\n(global / 60 s)"]
        METEO["Open-Meteo Marine +\nDigitraffic AIS / 6 Faros"]
    end

    subgraph INPUTS["Entradas Vivas al MCP Público (POST /mcp)"]
        RIVERS["Ríos MCP (alta Hz)\nMMDB local en RAM -> ciudad (0 IP guardada)"]
        LAKES["Lagos MCP (periódicos)\nFrecuencia propia + estado"]
        FC["Backend FaceCheck\nCada enrolamiento/latido -> HMAC 64-hex (0 PII)"]
    end

    subgraph CORE["DigitalTerraKey Stream Core — 0 DB / 100% RAM (1 Hz UTC)"]
        Q["3 Colas por Prioridad\n1. physical_tx (protegida)\n2. verified_tx (FaceCheck + dtk_stream_*)\n3. public_mcp_tx (rate-limit por ip_hash RAM)"]
        HAD["Hash-and-Discard RAM\n(max 2 chars 0-9 + a-f, 0 payload retenido)"]
        RING["Ring Buffers Acotados en RAM\n• Catálogo vivo boyas (<=2048)\n• Ventana 60 s de pulsos 1 Hz\n• Cuencas activas (TTL 15 min)\n• Cardumen vivo FaceCheck (TTL activo)\n• Anti-replay HMAC (TTL 5 min)"]
        SIGN["Motor 1 Hz (DTK-W01 · #existence_seq)\nBLAKE3 Buoy Root + BLAKE3 Basin Root\n-> Firma Ed25519 (Llave Digital de la Tierra)"]
    end

    subgraph MESH["Malla de Streaming Distribuido (Fan-Out Open Source)"]
        EDGE["Nodos Relay / Edge Comunitarios (0 DB)\nVerifican Ed25519 en RAM y retransmiten"]
        WEB["Mapa Mundo Plano en Vivo\n(https://digitalterrakey.com vía WSS)"]
        MCP_OUT["Clientes Agentes IA / Apps\n(SSE GET /mcp + Tools JSON-RPC)"]
        CON["Consumidores con su propia DB (Opcional)\n• FaceCheck guarda sus recibos firmados\n• Indexadores comunitarios graban épocas si desean"]
    end

    NDBC & COOPS & USGS & METEO --> Q
    RIVERS & LAKES & FC --> Q
    Q --> HAD --> RING --> SIGN
    SIGN --> EDGE
    EDGE --> WEB & MCP_OUT & CON
```

---

## 3. Los 12 Hoyos de Coherencia del Modelo "Solo Streaming" y su Solución Exacta (`v1.0.0`)

Eliminar la base de datos resuelve disco y migraciones, pero abre **hoyos específicos de un sistema sin estado** que debemos resolver limpiamente desde `v1.0.0`:

| # | Hoyo real sin base de datos | Fase | Solución exacta en DigitalTerraKey `v1.0.0` |
|---|---|---|---|
| **01** | **¿Cómo sobrevive `Día 0, Segundo 0` y el `Número de Existencia` a un reinicio sin DB?** | **Fase 1B** | **Génesis matemático + Sync desde peers:** `world_id = "DTK-W01"`, `DIGITALTERRAKEY_GENESIS_UNIX_SEC` (constante inmutable del instante cero) y `DIGITALTERRAKEY_BEACON_SEED_HEX` (llave fija). Así `elapsed_since_genesis_sec = now_utc - genesis_unix_sec` **nunca se reinicia a 0**. Para encadenar `prev_pulse_hash` y `existence_seq` tras un reinicio, el nodo consulta al arrancar a sus peers/relays vivos (`GET /v1/beacon/latest`) o, si todos arrancan desde frío, un archivo de estado mínimo de **256 bytes** (`last_head.json`, único puntero efímero opcional sin historial ni datos de usuarios). |
| **02** | **¿Cómo autenticar API Keys (`dtk_live_*`) y tokens de Ríos/Lagos (`dtk_stream_*`) sin DB?** | **Fase 1C** | **Tokens Criptográficos Stateless (auto-verificables en RAM):** en lugar de guardar llaves en SQLite, `dtk_stream_*` y `dtk_live_*` son tokens firmados con `Ed25519` (formato compacto `dtk1.<payload_b64>.<sig_b64>`) que contienen `{ sub, basin_id, kind, scopes, rpm, exp_unix }`. Cualquier nodo DTK o relay los verifica en **nanosegundos en RAM** con la clave pública del emisor y una lista compacta en RAM/env de revocaciones si hiciera falta. **Cero consultas a DB.** |
| **03** | **¿Dónde vive el historial largo de un Pez FaceCheck (`born_at`, dieta `h/d/s/m`, absorciones `Master > Edad`) si DTK no tiene DB?** | **Fase 1C–1D** | **Separación limpia de responsabilidades (Stateful Consumer / Stateless Stream):** DigitalTerraKey solo mantiene en RAM el **cardumen activo** (peces que latieron en las últimas `24 h` para pintarlos nadando en el mapa) y emite en cada evento un **`BioSnapshotReceipt` firmado `Ed25519`** con el `existence_seq` exacto. **FaceCheck** (que ya tiene su propia DB de cuentas) guarda sus recibos firmados y envía en cada pulso el resumen anónimo firmado (`is_master`, `born_unix_sec`, `recent_counts`) cuando quiera proyectar su tamaño/dieta en el mapa vivo. |
| **04** | **¿Cómo detectar `ACTIVE → FADING → FLATLINE` de `DigitalPulseStream` sin historial de meses en DTK?** | **Fase 1C** | En el stream vivo de DTK, la transición visual en el mapa usa una ventana RAM configurable (`ACTIVE` si latió recientemente, `FADING` al enfriarse su frecuencia, `FLATLINE` al expirar la ventana o al recibir evento explícito `pulse_end` firmado por FaceCheck). La continuidad patrimonial a largo plazo (meses/años) la evalúa **FaceCheck o un nodo Indexador Comunitario** verificando la última marca firmada `Ed25519` emitida por DTK. |
| **05** | **Anti-replay de FaceCheck en RAM si el nodo reinicia** | **Fase 1B** | Ventana temporal estricta (`±60 s` respecto a `now_utc`) + anillo `seen_hashes` en RAM de `120 s` (TTL automático) + en despliegues con múltiples nodos, los pulsos FaceCheck llevan `nonce` firmado y se deduplican por `event_hash` en la capa de entrada antes de emitir el recibo. |
| **06** | **Anti-sesgo y DoS en el MCP público abierto (`POST /mcp`)** | **Fase 1C** | **3 colas aisladas en RAM** (`physical_tx` reservada para boyas reales, `verified_tx` para FaceCheck + `dtk_stream_*`, `public_mcp_tx` con *token bucket* por `ip_window_hash` en RAM) + **máximo 1 hoja `BLAKE3` por cuenca (`basin_id`) por segundo**, mezclada con ~1,000+ boyas oceánicas físicas incontrolables. |
| **07** | **Catálogo global real de ~1,000+ boyas en RAM (no solo 8 fijas)** | **Fase 1B** | Ingestores *bulk* en segundo plano refrescando un `Arc<RwLock<BuoyCatalog>>` acotado (`MAX_BUOYS = 2048`): NOAA NDBC `latest_obs.txt` (~787 estaciones en 1 GET cada 5 min), NOAA CO-OPS `stations.json` (303 / 6 min), USGS `all_hour.geojson` (60 s), Open-Meteo Marine (Hemisferio Sur y costas MX) y Digitraffic AIS / 6 Faros `UN/LOCODE`. |
| **08** | **Geolocalización por IP pública para Ríos/Lagos MCP sin guardar IPs** | **Fase 1C** | Base offline **DB-IP Lite / MaxMind GeoLite2-City `.mmdb`** mapeada en RAM (`<0.1 ms`), lista `DIGITALTERRAKEY_TRUSTED_PROXIES`, cuantización a centroide de ciudad (`~0.1°` / `Quadkey z=9`), prohibición de loguear IPs en `tracing`, y prueba en `zero_retention_audit.rs`. |
| **09** | **Versionado evolutivo del sistema sin migraciones SQL (`v1.0.0 → v4.0.0`)** | **Fase 1B** | **Versionado de Envolventes de Stream (`StreamEnvelope<T>`):** cada mensaje JSON/binario en `WS /v1/stream`, `SSE /mcp` y la malla P2P declara `stream_schema: "DTK_STREAM:v1.0.0"`, `architect_version: "ARCHITECT:v1.0.0"` y `world_id: "DTK-W01"`. Nuevos campos en `v1.1.0` son estrictamente aditivos; cambios mayores abren tópico/canal `/v2/stream` en paralelo sin romper clientes `v1`. |
| **10** | **Escalar a miles de espectadores simultáneos en `https://digitalterrakey.com`** | **Fase 1D** | **Nodos Relay sin DB (`--mode relay --upstream wss://api.digitalterrakey.com/v1/stream`):** un único nodo Faro emite `1` stream a `1 Hz`; `N` nodos Relay open-source (o Cloudflare/VPS regionales) verifican cada firma `Ed25519` en RAM y hacen *fan-out* a decenas de miles de navegadores y agentes MCP. |
| **11** | **¿Qué pasa con el SQLite actual de `storage.rs` y los 52 tests existentes?** | **Fase 1B** | Se abstrae detrás de `trait TelemetrySink`: implementación principal **`InMemoryRingSink` (0 DB, default de producción)** con ring buffers acotados (`60 s` pulsos, `1,000` recibos recientes en RAM, `2,048` boyas, `512` cuencas activas, `2,048` peces vivos) + adaptador **`OptionalArchiveSink` (feature opt-in `sqlite-archive`)** para quienes deseen correr un nodo indexador/archivo comunitario aparte. |
| **12** | **Límites HTTP, CORS, observabilidad y CI reproducible** | **Fase 1C** | `RequestBodyLimitLayer` (`64 KiB` en `/mcp`), CORS explícito para `https://digitalterrakey.com`, `/v1/health/metrics` (jitter `1 Hz`, profundidad de las 3 colas, RAM usada, boyas vivas, ríos/lagos y peces activos) + `scripts/verify_all.sh` local reproducible. |

---

## 4. Contrato del Stream Versionado (`DTK_STREAM:v1.0.0`)

Cada tick emitido a `1 Hz` por `WS /v1/stream`, `GET /mcp` (SSE) y relays distribuidos viaja como un paquete compacto, auto-verificable y sin estado:

```json
{
  "stream_schema": "DTK_STREAM:v1.0.0",
  "architect_version": "ARCHITECT:v1.0.0",
  "world_id": "DTK-W01",
  "genesis_unix_sec": 1796600000,
  "existence_seq": 42819,
  "elapsed_since_genesis_sec": 42819,
  "tick_unix_sec": 1796642819,
  "health_status": "healthy",
  "earth_key_pulse": {
    "prev_pulse_hash": "8a3c...",
    "buoys_merkle_root": "4f9e...",
    "basins_merkle_root": "2b7d...",
    "tide_batch_hash": "9c1a...",
    "pulse_hash": "7c4f...",
    "signature_hex": "d201..."
  },
  "delta": {
    "active_buoys_count": 787,
    "active_basins_count": 18,
    "active_fish_count": 64,
    "global_observed_hz": 31.4,
    "traveling_fragments": [
      { "kind": "buoy", "id": "46059", "lat": 38.05, "lon": -129.97, "frag": "4c" },
      { "kind": "river", "id": "river:mx-pvr", "lat": 20.6, "lon": -103.4, "frag": "7b", "hz": 2.4 },
      { "kind": "fish", "id": "fc_9f3a...4d7e", "lat": 19.6, "lon": -107.2, "frag": "9a", "state": "ACTIVE", "master": true }
    ]
  }
}
```

- **Tráfico minúsculo:** cada frame `1 Hz` pesa solo ~2–6 KB en JSON (o <1 KB comprimido) porque las coordenadas de las ~1,000 boyas se envían una sola vez al conectar (`snapshot` inicial) y cada segundo solo viajan los **deltas** (ondas, letras viajeras `2-char`, ríos/lagos activos, peces que latieron y la **Llave Digital de la Tierra** firmada!).

---

## 5. Contrato del Servidor MCP (`crates/digitalterrakey-mcp` — 0 DB)

Montado nativamente en `digitalterrakey-server` bajo `/mcp` (`POST` JSON-RPC 2.0 + `GET` SSE `1 Hz`):

| Herramienta / Recurso | Autenticación (100% Stateless RAM) | Función en tiempo real |
|---|---|---|
| `dtk_push_pulse` | Anónimo al río `river:public-global` (rate-limit RAM) o token firmado `dtk_stream_*` | Aplica **Hash-and-Discard** en RAM, resuelve ciudad aproximada por MMDB local (0 IP guardada), actualiza `observed_hz` de la cuenca en RAM e inyecta el fragmento 2-char al próximo tick `1 Hz`. |
| `dtk_push_facecheck_pulse` | Firma `HMAC-SHA256` FaceCheck + `deny_unknown_fields` (0 PII) | Enrolamiento (`birth`), latido (`heartbeat`), absorción (`consume`) o fin (`pulse_end`) → actualiza el pez vivo en RAM y devuelve `BioSnapshotReceipt` firmado `Ed25519` con `existence_seq`. |
| `dtk_issue_stream_token` | Registro público gratuito (con rate-limit anti-abuso) | Emite un token stateless firmado `dtk_stream_*` para abrir un `river` o `lake` propio sin guardar tablas de usuarios. |
| `dtk_get_earth_key_pulse` | Público | Devuelve el último pulso `1 Hz` firmado de la Llave Digital de la Tierra + `world_id` + reloj `Día 0, Segundo 0`. |
| `dtk_get_live_map_snapshot` | Público | Entrega el catálogo vivo en RAM de boyas reales + ríos/lagos activos + cardumen FaceCheck activo para hidratar `https://digitalterrakey.com` al instante. |
| `SSE GET /mcp` | Público | Suscripción continua `1 Hz` (`notifications/resources/updated`) para agentes de IA y nodos relay. |

---

## 6. Fases de Implementación Limpias (MVP `v1.0.0` → Malla Global)

1. **Fase 1B — Núcleo Pure-Streaming 0-DB + Génesis `Día 0` + Boyas Globales Bulk:**
   - Reemplazar la dependencia rígida de SQLite en el camino crítico por `trait TelemetrySink` con **`InMemoryRingSink` (0 DB, default)** y mover SQLite a feature opcional `sqlite-archive`.
   - Agregar `WorldGenesis` (`DTK-W01`, `genesis_unix_sec`, `existence_seq`, `elapsed_since_genesis_sec`) y modo `--mode relay` con verificación `Ed25519` en RAM.
   - Implementar conectores *bulk* reales en `digitalterrakey-ingestors` para **NOAA NDBC (`latest_obs.txt` ~787 boyas)**, **NOAA CO-OPS (`stations.json` 303)**, **USGS (`all_hour.geojson`)** y **Open-Meteo Marine** hacia un catálogo dinámico en RAM (`<= 2048` boyas).
   - Actualizar tests de integración + `zero_retention_audit` + `scripts/verify_all.sh`.
2. **Fase 1C — Crate `digitalterrakey-mcp` (Ríos/Lagos + IP Pública MMDB 0-PII + FaceCheck):**
   - Implementar `crates/digitalterrakey-mcp` (`/mcp` Streamable HTTP + SSE `1 Hz`), tokens stateless `dtk_stream_*` / `dtk_live_*`, 3 colas aisladas por prioridad + anti-sesgo (1 hoja `BLAKE3`/cuenca/tick), lector offline MMDB en RAM, estado vivo `ACTIVE/FADING/FLATLINE` en el cardumen RAM, CORS, límites de body y `/v1/health/metrics`.
3. **Fase 1D — Producción 24/7 + Mapa Vivo en `https://digitalterrakey.com` + Puente FaceCheck:**
   - Empaquetado `Dockerfile` + `docker-compose.yml` open-source (Faro `api`/`mcp.digitalterrakey.com` + perfil `--profile relay` para nodos comunitarios con 0 DB).
   - Publicar en `https://digitalterrakey.com` (Hostinger por SSH) el Mapa Mundo Plano real (Robinson, boyas reales, peces FaceCheck, letras viajeras 2-char, reloj `Día 0 / Seg 0` y Número de Existencia) conectado en vivo por `WSS` al stream `1 Hz`.
   - Emisor asíncrono no bloqueante en el backend de **FaceCheck** llamando a `dtk_push_facecheck_pulse` en cada enrolamiento.
4. **Fases 2 a 4 — Evolución sobre `DTK_STREAM:v2.0.0` → `v4.0.0`:**
   - Colectores Edge MCP distribuidos por continente, nodos indexadores comunitarios opcionales (si alguien desea archivar historia en Parquet/IPFS), Explorador Submarino 3D, quórum umbral `FROST Ed25519` y economía `$DTK`.
