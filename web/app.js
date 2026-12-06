// DigitalTerraKey — Landing Page Interactive Controller
// Drives the 1 Hz Hero Beacon Visualization, Layer Inspector Workbench, and DOOM Submarine HUD

(() => {
  const LAYERS = [
    {
      id: 'layer-1',
      code: 'Capa 01: superficie física',
      title: 'Boyas oceánicas, clima, sismos y Faros UN/LOCODE',
      summary:
        'Ancla el sistema a fenómenos físicos reales imposibles de falsificar o controlar por un servidor central: oleaje y mareas NOAA NDBC/CO-OPS, clima Open-Meteo, actividad sísmica USGS y tráfico marítimo abierto Digitraffic AIS en 6 puertos UN/LOCODE (MXZLO, MXVER, USLAX, NLRTM, SGSIN, FIHEL).',
      specs: [
        ['Fuentes activas', 'NOAA NDBC, NOAA CO-OPS, Open-Meteo, USGS, Digitraffic AIS'],
        ['Identificadores portuarios', 'MXZLO, MXVER, USLAX, NLRTM, SGSIN, FIHEL'],
        ['Resiliencia', 'Circuit breakers con backoff exponencial y timestamps monotónicos'],
        ['Regla de privacidad', 'Atraques marítimos y aduanales sin PII ni carga comercial confidencial'],
      ],
    },
    {
      id: 'layer-2',
      code: 'Capa 02: marea digital y corrientes',
      title: 'Noticias globales, latencia HTTP Ping y Arrecifes',
      summary:
        'Convierte el pulso vivo del internet público en mareas y corrientes medibles. Mide latencias HTTP responsables (rtt_ms) hacia nodos de gran escala (Microsoft, Disney, Cloudflare, Wikimedia): a mayor latencia, mayor altura de marea o intensidad de corriente submarina, y mapea arrecifes digitales por tipo de agua (salada, dulce, estuarios).',
      specs: [
        ['Flujo de eventos', 'GDELT, Wikimedia SSE, feeds RSS/Atom y cuentas geográficas'],
        ['Sondas de corriente', 'rtt_ms en tiempo real sobre infraestructura global de internet'],
        ['Clasificación marina', 'Arrecifes: agua salada (web abierta), dulce (intranets), estuarios (APIs)'],
        ['Radar comercial', 'Detección automática de negocios físicos sin web/app (physical_only)'],
      ],
    },
    {
      id: 'layer-3',
      code: 'Capa 03: defensa activa',
      title: 'Honeypots defensivos y Alertas Kraken',
      summary:
        'Integra sensores señuelo defensivos en sinergia con FaceCheck y detectores de caídas masivas de internet. Cada anomalía o simulacro de ataque (etiquetado estrictamente con is_simulation: true) dispara alertas digitales en vivo (KrakenAlert) e inyecta entropía defensiva al núcleo.',
      specs: [
        ['Servicio defensivo', 'Honeypots integrados con alertas digitales en tiempo real'],
        ['Etiquetado ético', 'Toda simulación de caída masiva marca is_simulation: true'],
        ['Rutas del protocolo', 'POST /v1/threat/honeypot, POST /v1/threat/kraken/simulate, GET /v1/threat/alerts'],
        ['Dominio criptográfico', 'DIGITALTERRAKEY:ARCH:v1:KRAKEN_ALERT (truncado a 2 caracteres)'],
      ],
    },
    {
      id: 'layer-4',
      code: 'Capa 04: telemetría cero-PII',
      title: 'Peces FaceCheck: latidos, absorciones y KYC sin identidad',
      summary:
        'Recibe pulsos humanos reales verificados por FaceCheck mediante firmas HMAC-SHA256 en tiempo constante y ventana anti-replay. Los usuarios viven como peces pseudonimizados (fish_id de 64 hex): jamás se guarda rostro, biometría, nombre ni clave INE. El linaje aplica la regla determinista Master > Edad.',
      specs: [
        ['Verificación', 'HMAC-SHA256 en tiempo constante + tabla anti-replay + ventana temporal'],
        ['Política LFPDPPP / GDPR', 'Rechaza explícitamente cualquier campo PII o biométrico entrante'],
        ['Identidad verificada', 'Atributo booleano kyc_id_verified sin almacenar documento INE'],
        ['Consultas públicas', 'GET /v1/fish/{fish_id}/snapshots y /profile (absorciones y dieta)'],
      ],
    },
    {
      id: 'layer-5',
      code: 'Capa 05: núcleo Rust y WASM',
      title: 'Faro Ed25519 a 1 Hz, Merkle BLAKE3 y Zoom hasta 512 bits',
      summary:
        'Compilado en Rust con 3 crates puros compatibles con wasm32-unknown-unknown para ejecutarse directo en el navegador sin custodiar secretos. Extrae máximo 2 caracteres (0-9 + a-f) por evento (>96.8% de truncamiento irreversible), encadena cada tick con Ed25519 y aplica paro automático fail-closed (503 ENTROPY_HALTED) si cae la entropía.',
      specs: [
        ['Crates WASM puros', 'digitalterrakey-domain, digitalterrakey-crypto, digitalterrakey-wave'],
        ['Criptografía', 'SHA3-256, BLAKE3 Merkle, Ed25519 verify_strict, Argon2id, HKDF, BIP-39/32, SLIP-0010'],
        ['Precisión espacial', 'Quadkey Morton u64 hasta zoom z=30 (escala milimétrica cara a cara)'],
        ['Garantía de memoria', 'ZeroizeOnDrop en claves/sesiones y 0 secretos en las 14 tablas SQLite WAL'],
      ],
    },
    {
      id: 'layer-6',
      code: 'Capa 06: API DaaS y juego 3D',
      title: 'API OpenAPI 3.1, Mapa de Calor y Sondeador Submarino',
      summary:
        'Expone el motor mediante 29 rutas REST OpenAPI 3.1 y stream WebSocket a 1 Hz (WS /v1/stream). Permite emitir API Keys comerciales por alcance (dtk_live_*, guardadas solo como SHA-256), consultar mapas de calor anonimizados y rankings de plazas (por ejemplo Top 5 plazas de Puerto Vallarta), y entrar en primera persona a forjar llaves.',
      specs: [
        ['Streaming en vivo', 'WS /v1/stream (1 Hz UTC) + /.well-known/digitalterrakey.json'],
        ['Inteligencia DaaS', 'GET /v1/insights/heatmap, /top-places, /v1/ping/currents y /v1/reefs'],
        ['Credenciales comerciales', 'POST /v1/data/api-keys con scopes aislados y clave de administrador'],
        ['Hoja de ruta abierta', 'Fase 1 Core lista · Fase 2 Superficie · Fase 3 Profundidades 3D · Fase 4 Criptomoneda'],
      ],
    },
  ];

  // 1. Hero 1 Hz Live Geospatial Wave Visualizer
  function initHeroBeacon() {
    const canvas = document.getElementById('heroWaveCanvas');
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    const nodes = [
      { name: 'NOAA-46059', x: 0.19, y: 0.44, color: '#00e5ff' },
      { name: 'MXZLO', x: 0.28, y: 0.62, color: '#ffb800' },
      { name: 'USLAX', x: 0.22, y: 0.36, color: '#ffb800' },
      { name: 'NLRTM', x: 0.53, y: 0.31, color: '#ffb800' },
      { name: 'SGSIN', x: 0.77, y: 0.61, color: '#00ff9d' },
      { name: 'FIHEL', x: 0.58, y: 0.22, color: '#00e5ff' },
      { name: 'FACECHECK', x: 0.33, y: 0.54, color: '#2dd4bf' },
      { name: 'KRAKEN-HP', x: 0.68, y: 0.43, color: '#ff3b5c' },
    ];

    let waveT = 0;
    let tickSec = Math.floor(Date.now() / 1000);

    const tickEl = document.getElementById('heroTickValue');
    const fragEl = document.getElementById('heroFragmentValue');
    const merkleEl = document.getElementById('heroMerkleValue');

    function updateReadout() {
      tickSec = Math.floor(Date.now() / 1000);
      const d = String((tickSec * 17) % 10);
      const a = 'abcdef'[(tickSec * 7) % 6];
      const d2 = String((tickSec * 29 + 3) % 10);
      const a2 = 'abcdef'[(tickSec * 11 + 2) % 6];
      if (tickEl) tickEl.textContent = String(tickSec);
      if (fragEl) fragEl.textContent = `${d}${a} / ${d2}${a2}`;
      if (merkleEl) merkleEl.textContent = `${d}${a}${d2}${a2}9f3c...ed25519`;
    }

    updateReadout();
    setInterval(() => {
      waveT = 0;
      updateReadout();
    }, 1000);

    function draw() {
      const w = canvas.width;
      const h = canvas.height;
      ctx.fillStyle = '#020810';
      ctx.fillRect(0, 0, w, h);

      // Subtle latitude / longitude grid
      ctx.strokeStyle = 'rgba(0, 229, 255, 0.08)';
      ctx.lineWidth = 1;
      for (let gx = 1; gx < 8; gx++) {
        ctx.beginPath();
        ctx.moveTo((w / 8) * gx, 0);
        ctx.lineTo((w / 8) * gx, h);
        ctx.stroke();
      }
      for (let gy = 1; gy < 5; gy++) {
        ctx.beginPath();
        ctx.moveTo(0, (h / 5) * gy);
        ctx.lineTo(w, (h / 5) * gy);
        ctx.stroke();
      }

      // Connect active ping current lines between major hubs
      ctx.strokeStyle = 'rgba(0, 255, 157, 0.16)';
      ctx.beginPath();
      for (let i = 0; i < nodes.length - 1; i++) {
        ctx.moveTo(nodes[i].x * w, nodes[i].y * h);
        ctx.lineTo(nodes[i + 1].x * w, nodes[i + 1].y * h);
      }
      ctx.stroke();

      // Expanding 1 Hz waves around each anchor node
      nodes.forEach((n, idx) => {
        const nx = n.x * w;
        const ny = n.y * h;
        const r = reduced ? 16 : ((waveT + idx * 0.14) % 1) * 58;
        const alpha = reduced ? 0.45 : Math.max(0, 1 - r / 58) * 0.65;

        ctx.strokeStyle = n.color;
        ctx.globalAlpha = alpha;
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.arc(nx, ny, r, 0, Math.PI * 2);
        ctx.stroke();

        ctx.globalAlpha = 1;
        ctx.fillStyle = n.color;
        ctx.beginPath();
        ctx.arc(nx, ny, 4, 0, Math.PI * 2);
        ctx.fill();

        ctx.font = "500 10px 'JetBrains Mono', monospace";
        ctx.fillStyle = '#9ec5dc';
        ctx.fillText(n.name, nx + 8, ny + 3);
      });

      if (!reduced) {
        waveT += 0.014;
        requestAnimationFrame(draw);
      }
    }

    draw();
  }

  // 2. Interactive Architecture Layer Workbench
  function initLayersWorkbench() {
    const tabs = document.querySelectorAll('.layer-tab');
    const titleEl = document.getElementById('layerDetailTitle');
    const codeEl = document.getElementById('layerDetailCode');
    const summaryEl = document.getElementById('layerDetailSummary');
    const tableBody = document.getElementById('layerSpecBody');

    function renderLayer(index) {
      const layer = LAYERS[index] || LAYERS[0];
      tabs.forEach((btn, idx) => {
        btn.setAttribute('aria-selected', idx === index ? 'true' : 'false');
      });
      if (titleEl) titleEl.textContent = layer.title;
      if (codeEl) codeEl.textContent = layer.code;
      if (summaryEl) summaryEl.textContent = layer.summary;
      if (tableBody) {
        tableBody.innerHTML = '';
        for (const [k, v] of layer.specs) {
          const tr = document.createElement('tr');
          const th = document.createElement('th');
          th.scope = 'row';
          th.textContent = k;
          const td = document.createElement('td');
          td.textContent = v;
          tr.appendChild(th);
          tr.appendChild(td);
          tableBody.appendChild(tr);
        }
      }
    }

    tabs.forEach((btn, idx) => {
      btn.addEventListener('click', () => renderLayer(idx));
    });

    renderLayer(0);
  }

  // 3. DOOM First-Person Submarine Demo Wiring
  function initDoomDemo() {
    const canvas = document.getElementById('doomCanvas');
    if (!canvas || !window.DigitalTerraKeyDoom) return;

    const hudTick = document.getElementById('hudTick');
    const hudTier = document.getElementById('hudTier');
    const hudQuadkey = document.getElementById('hudQuadkey');
    const hudMode = document.getElementById('hudMode');
    const keyOutput = document.getElementById('derivedKeyOutput');
    const logEl = document.getElementById('doomEventLog');
    const slots = document.querySelectorAll('.frag-slot');

    function appendLog(line) {
      if (!logEl) return;
      const row = document.createElement('div');
      row.textContent = `> ${line}`;
      logEl.prepend(row);
      while (logEl.children.length > 8) {
        logEl.removeChild(logEl.lastChild);
      }
    }

    const game = new window.DigitalTerraKeyDoom(canvas, {
      onTick(snap) {
        if (hudTick) hudTick.textContent = String(snap.tickSec);
        if (hudTier) hudTier.textContent = `${snap.tier.code} (${snap.tier.bits})`;
        if (hudQuadkey) hudQuadkey.textContent = snap.quadkey;
      },
      onModeChange(mode) {
        if (hudMode) hudMode.textContent = mode === 'live' ? 'WS localhost:8080' : 'Simulación 1 Hz';
      },
      onLog: appendLog,
      onFragmentsChange(fragments, derivedHex) {
        slots.forEach((slot, i) => {
          if (fragments[i]) {
            slot.textContent = fragments[i].fragment;
            slot.classList.add('filled');
          } else {
            slot.textContent = '--';
            slot.classList.remove('filled');
          }
        });
        if (keyOutput) {
          keyOutput.textContent = derivedHex
            ? derivedHex
            : 'Apunta a una boya, faro, pez FaceCheck o Kraken y presiona Espacio o “Capturar fragmento” para derivar tu llave efímera en RAM (cero retención).';
        }
      },
    });

    const btnCapture = document.getElementById('btnCaptureFragment');
    const btnKraken = document.getElementById('btnSimulateKraken');
    const btnZeroize = document.getElementById('btnZeroizeKey');
    const btnConnect = document.getElementById('btnConnectLocal');

    if (btnCapture) btnCapture.addEventListener('click', () => game.captureTargetedFragment());
    if (btnKraken) btnKraken.addEventListener('click', () => game.triggerKrakenWave());
    if (btnZeroize) btnZeroize.addEventListener('click', () => game.resetSession());
    if (btnConnect) {
      btnConnect.addEventListener('click', () => {
        if (game.mode === 'live') {
          game.disconnectLiveServer();
          btnConnect.textContent = 'Conectar WS localhost:8080';
        } else {
          game.connectLiveServer('ws://127.0.0.1:8080/v1/stream');
          btnConnect.textContent = 'Volver a simulación 1 Hz';
        }
      });
    }

    // On-screen directional buttons for mouse & touch players
    document.querySelectorAll('[data-move]').forEach((btn) => {
      const action = btn.getAttribute('data-move');
      const start = (e) => {
        e.preventDefault();
        game.setHoldAction(action);
      };
      const stop = () => game.setHoldAction(null);
      btn.addEventListener('pointerdown', start);
      btn.addEventListener('pointerup', stop);
      btn.addEventListener('pointerleave', stop);
      btn.addEventListener('pointercancel', stop);
    });

    appendLog('Inmersión lista: usa W A S D o flechas para navegar el arrecife, y Espacio o clic para capturar fragmentos de 2 caracteres.');
  }

  document.addEventListener('DOMContentLoaded', () => {
    initHeroBeacon();
    initLayersWorkbench();
    initDoomDemo();
  });
})();
