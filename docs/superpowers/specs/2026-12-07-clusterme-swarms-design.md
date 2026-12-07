# Integración Federada ClusterMe ↔ DigitalTerraKey (Clanes, Enjambres y Cardúmenes)

**Fecha:** 2026-12-07  
**Estado:** Diseño aprobado (Secciones 1–3)  
**Repositorios involucrados:**
- `/Users/baudelio/Documents/ChatGPT/ClusterMe` (`coordinator-rs`, `sdk`) — Gran contenedor soberano de clanes, causas, enjambres y donaciones.
- `/Users/baudelio/Documents/ChatGPT/CRIPTOKEY` (`digitalterrakey-domain`, `digitalterrakey-crypto`, `digitalterrakey-wave`, `digitalterrakey-server`, `web`) — Red `1 Hz`, aislamiento anti-sesgo, cardumen `school_id`, juego sondeador 3D y puente `Zero-PII`.
- Integración de confianza con **FaceCheck** (`facecheck_verified` / `fish_id`).

---

## 1. Principio Central y Frontera de Responsabilidades

1. **ClusterMe es el contenedor único de clanes, enjambres y causas:**
   - Ahí se crean los clanes (`cluster_id`, `link_token`, `cause`, `donation_url`), se emparejan nodos (`RegisteredNode` vía `POST /v1/nodes/pair`), se registran los servidores declarados del equipo y se verifican los creadores (`CreatorProfile` con `facecheck_verified = true`).
   - Compatible 100% con modelos gratuitos y políticas oficiales de **Apple App Store (Guideline 2.5.2 / 3.1.5)** y **Google Play** (cómputo declarativo AST/C++20 precompilado, cero PoW, cero descarga dinámica de código).
2. **DigitalTerraKey reconoce pertenencia al cardumen sin almacenar bases privadas (`Zero-PII`):**
   - La red de DigitalTerraKey solo reconoce que múltiples nodos, servidores y jugadores dispersos pertenecen al mismo **cardumen/clan (`school_id = "clusterme:<cluster_id>"`)** apoyando una causa, sin almacenar correos, IPs ni identidades civiles.
3. **Interactive First (sin Figma previo):**
   - Toda nueva interfaz del modo Clan/Equipo y HUD del juego `doom-engine.js` se prototipa y valida directamente con modelos HTML interactivos en navegador reutilizando los tokens cromáticos oficiales (`#00E5FF`, `#00FF9D`, `#FFB800`, `#A855F7`, `#020810`).

---

## 2. Sección 1 · Modelo de Enjambres (`Swarms`) y Atestaciones en ClusterMe

### 2.1 Generación híbrida del Enjambre
1. **Capa viva automática (`RegisteredNode`):**
   - Cada móvil, PC Docker o servidor emparejado que envía heartbeat a `ClusterMe` pasa por resolución geográfica efímera en RAM (`MMDB` sin guardar IPs en disco) y se agrupa por **prefijo `Quadkey` grueso (~5–20 km)**.
2. **Capa declarativa de servidores del clan:**
   - El creador verificado del clúster declara su flota/repositorio de ubicaciones capaces de apoyar al grupo (`server_tag`, `region_label`, `coarse_lat`, `coarse_lon`, `capabilities: ["relay_dtk", "sonda_http", "computo_ast"]`, `public_endpoint_opt`).

### 2.2 Endpoint Público Agregado (`GET /v1/public/clusters/{token}/swarm`)
Diseñado para soportar **clanes enormes (`50,000+` dispositivos)** en un payload compacto (~KB):
- Resumen del clan: `cluster_id`, `name`, `cause`, `link_token`, `donation_url`, `renewable`, `total_active_nodes`, `total_verified_contributions`.
- Arreglo agregado `regions[]` por celda geográfica gruesa: `{ quadkey_prefix, region_label, coarse_lat, coarse_lon, active_servers, active_devices, capabilities }`.

### 2.3 Atestación Efímera de Miembro/Nodo (`POST /v1/clusters/{id}/attestation`)
- Emite un pase corto firmado (`Ed25519` / `HMAC-SHA256`, TTL ~15 min) únicamente para nodos emparejados o usuarios autenticados en ClusterMe (`facecheck_verified` cuando aplique):
  `{ cluster_id, member_commitment_hex64, role, coarse_quadkey, issued_at_ms, exp_ms }`.
- `member_commitment_hex64` es un compromiso criptográfico de 64 caracteres hexadecimales (`Zero-PII` hacia DigitalTerraKey).

---

## 3. Sección 2 · Protocolo `1 Hz`, Anti-Sesgo y Contadores en DigitalTerraKey

### 3.1 Doble Nivel de Pertenencia en el Anillo RAM (`ring_stream.rs`, `60 s`, `0-DB`)
- **`supporter` (`attested = false`):** jugador que ingresa un `link_token` público de ClusterMe; navega visualmente con ese cardumen y ubica sus nodos aliados, con **peso `0`** en métricas oficiales y votaciones.
- **`attested_member` (`attested = true`):** jugador o servidor que presenta el pase firmado de ClusterMe (validado en tiempo constante con `subtle::ConstantTimeEq`), habilitado para aportar métricas oficiales del clan, sondeos `SignedPlaceBeacon` y actividad ligada a la causa / `$DTK`.
- Todos los payloads de red aplican `#[serde(deny_unknown_fields)]`.

### 3.2 Aislamiento Anti-Sesgo ante Clanes Enormes (`ARCHITECT:v1.0.0`)
- Un clan de `50,000+` nodos jamás puede ahogar sensores físicos ni manipular `BuoyRoot`:
  - Cola aislada independiente de las colas físicas (`NOAA / CO-OPS / Open-Meteo / USGS / AIS`) y de `FaceCheck`.
  - Límite estricto de entropía: máximo **1 hoja agregada `BLAKE3` (`TwoCharFragment`) por `(cluster_id, cuenca/región)` por cada tick de `1 Hz`**.

### 3.3 Streaming `1 Hz` Filtrado por Cámara (`/v1/stream`)
- `clan_swarms_delta`: resumen agregado por clan activo (`cluster_id`, `live_attested`, `live_supporters`, `regions_online`, `total_verified_contributions`).
- `active_school_delta`: filtrado espacialmente por ventana/`Quadkey` cercano a la cámara del jugador para evitar enviar decenas de miles de entradas por segundo.

### 3.4 Puente Cacheado Anti-SSRF (`GET /v1/clans/clusterme/{token}`)
- `digitalterrakey-server` resuelve únicamente contra la URL base configurada de `ClusterMe` (*allowlist* estricta, sin URLs arbitrarias del cliente) con caché efímera en RAM (`~30 s`).

### 3.5 Modelo de Contadores: Presencia Viva vs. Aporte Transaccional en Lote
Para evitar inflación por reconexiones o F5 y evitar contención de bloqueos en base de datos:
1. **Conteo Vivo del Cardumen (`live_attested` / `live_supporters`) — Dedupado en RAM con TTL:**
   - Indexado por `member_commitment_hex64` (o `fish_id`), con `TTL ~90 s` renovado en cada latido. **1 identidad/nodo = máximo 1 en vivo**, aunque abra múltiples pestañas o reconecte repetidamente.
2. **Aporte Acumulado Transaccional (`total_verified_contributions`) — Idempotente por evento y vaciado en lote:**
   - Incrementa `+1` únicamente ante **eventos únicos firmados con nonce/tick irrepetible** (ej. `chunk_completed`, pulso FaceCheck válido o sondeo `SignedPlaceBeacon` anti-replay), consolidados en un único *batch* cada `15–30 s` sin bloquear transacciones por conexión individual.

---

## 4. Sección 3 · Experiencia en Juego (`doom-engine.js`), Interactive First y Pruebas

1. **Flujo Interactivo Web / Juego 3D:**
   - **Panel Clan ClusterMe:** ingreso por `link_token` o selector de causas activas + opción de vincular pase atestado ClusterMe/FaceCheck.
   - **Escena 3D y Mapa:** nodos del enjambre representados como balizas aliadas por región gruesa, cardumen nadando con color del clan, telemetría del grupo en tiempo real y enlace directo hacia su página de causa/donación en `clusterme.com.mx`.
   - **Validación visual:** prototipo HTML interactivo revisado directo en navegador antes de integrarlo al portal de producción.
2. **Estrategia de Verificación:**
   - **`ClusterMe` (`coordinator-rs`):** tests para `/v1/public/clusters/{token}/swarm` (agregado `quadkey_prefix`, cero IPs) y firma/caducidad de atestaciones.
   - **`CRIPTOKEY` (`digitalterrakey-server`):** tests de verificación en tiempo constante, deduplicación `live_attested` ante reconexiones múltiples, cap anti-sesgo de 1 hoja por `(cluster_id, cuenca)` por tick bajo ráfagas de `1,000+` eventos, contadores idempotentes y auditoría `Zero Retention` en SQLite WAL.
