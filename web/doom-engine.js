// DigitalTerraKey — First-Person DOOM-Style Submarine Raycaster (ARCHITECT:v1.0.0)
// Pure HTML5 Canvas DDA raycaster + Z-buffered sprites + 1 Hz wave beacon + WebCrypto zero-retention forge

(() => {
  const MAP_SIZE = 16;
  // 0 = navigable ocean trench, 1 = Matrix Reef Wall, 2 = Lighthouse Port Wall, 3 = NOAA Buoy Trench, 4 = Kraken Honeypot Perimeter
  const WORLD_MAP = [
    [3,3,3,3,2,2,3,3,3,3,4,4,4,3,3,3],
    [3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,3],
    [3,0,1,1,0,0,0,2,0,0,0,4,0,1,0,3],
    [3,0,1,0,0,0,0,0,0,0,0,0,0,1,0,3],
    [2,0,0,0,0,3,0,0,0,1,1,0,0,0,0,3],
    [2,0,0,0,0,3,0,0,0,1,0,0,0,0,0,3],
    [3,0,0,1,0,0,0,0,0,0,0,0,2,0,0,4],
    [3,0,0,1,0,0,0,0,0,0,0,0,2,0,0,4],
    [3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,4],
    [3,0,2,0,0,1,1,0,0,3,0,0,0,4,0,4],
    [3,0,2,0,0,1,0,0,0,3,0,0,0,0,0,3],
    [3,0,0,0,0,0,0,0,0,0,0,1,0,0,0,3],
    [3,0,4,0,0,0,2,0,0,0,0,1,1,0,0,3],
    [3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,3],
    [3,0,0,3,0,0,0,0,1,0,0,0,0,2,0,3],
    [3,3,3,3,3,2,2,3,3,3,3,4,4,3,3,3],
  ];

  const COLORS = {
    abyss: '#020810',
    deep: '#041524',
    mid: '#072036',
    physical: '#00e5ff',
    bio: '#a855f7',
    bioTeal: '#2dd4bf',
    matrix: '#00ff9d',
    commerce: '#ffb800',
    alert: '#ff3b5c',
    ink: '#f4faff',
    muted: '#769cb5',
  };

  function shaLikeFragment(seedNum) {
    // Deterministic 2-char rule matching ARCHITECT:v1.0.0: 1 decimal digit ('0'..'9') + 1 hex alpha ('a'..'f')
    let x = (seedNum ^ 0x9e3779b9) >>> 0;
    x = Math.imul(x ^ (x >>> 16), 0x85ebca6b) >>> 0;
    x = Math.imul(x ^ (x >>> 13), 0xc2b2ae35) >>> 0;
    x = (x ^ (x >>> 16)) >>> 0;
    const digit = String(x % 10);
    const alpha = 'abcdef'[(x >>> 4) % 6];
    return digit + alpha;
  }

  function createEntities() {
    return [
      {
        id: 'NOAA-46059',
        kind: 'buoy',
        domain: 'BUOY',
        label: 'Boya NOAA Pacífico 46059',
        x: 4.6,
        y: 8.05,
        baseX: 4.6,
        baseY: 8.05,
        color: COLORS.physical,
        fragment: '4c',
        speed: 0,
        detail: 'Altura ola 2.1m, período 11s',
      },
      {
        id: 'UN-MXZLO',
        kind: 'lighthouse',
        domain: 'MARITIME_DROP',
        label: 'Faro Manzanillo (MXZLO)',
        x: 7.4,
        y: 9.0,
        baseX: 7.4,
        baseY: 9.0,
        color: COLORS.commerce,
        fragment: '8a',
        speed: 0,
        detail: 'Arribo AIS puerto UN/LOCODE sin PII',
      },
      {
        id: 'FISH-FC-91',
        kind: 'fish',
        domain: 'BIO_PULSE',
        label: 'Pez FaceCheck (HMAC 64-hex)',
        x: 5.5,
        y: 8.5,
        baseX: 5.5,
        baseY: 8.5,
        color: COLORS.bioTeal,
        fragment: '2f',
        speed: 0.45,
        phase: 0.4,
        detail: 'kyc_id_verified=true, cero biometría almacenada',
      },
      {
        id: 'FISH-FC-04',
        kind: 'fish',
        domain: 'BIO_PULSE',
        label: 'Cardumen FaceCheck (Master)',
        x: 9.5,
        y: 7.6,
        baseX: 9.5,
        baseY: 7.6,
        color: COLORS.bio,
        fragment: '9d',
        speed: 0.55,
        phase: 2.1,
        detail: 'Linaje Master > Edad, latido 1 Hz',
      },
      {
        id: 'KRAKEN-SIM-01',
        kind: 'kraken',
        domain: 'KRAKEN_ALERT',
        label: 'Alerta Kraken Honeypot (simulación)',
        x: 10.8,
        y: 8.4,
        baseX: 10.8,
        baseY: 8.4,
        color: COLORS.alert,
        fragment: '0e',
        speed: 0.3,
        phase: 1.2,
        detail: 'is_simulation=true, pico de latencia defensiva',
      },
      {
        id: 'PING-CLOUD-01',
        kind: 'reef',
        domain: 'PING_CURRENT',
        label: 'Corriente Ping (Microsoft / Cloudflare)',
        x: 8.5,
        y: 11.5,
        baseX: 8.5,
        baseY: 11.5,
        color: COLORS.matrix,
        fragment: '6b',
        speed: 0,
        detail: 'rtt_ms=28ms, corriente submarina estable',
      },
      {
        id: 'NICHE-PVR-01',
        kind: 'niche',
        domain: 'PLACE_PROBE',
        label: 'Nicho Puerto Vallarta (physical_only)',
        x: 4.5,
        y: 11.2,
        baseX: 4.5,
        baseY: 11.2,
        color: COLORS.matrix,
        fragment: '5e',
        speed: 0,
        detail: 'Negocio físico sin web/app, firma Ed25519',
      },
      {
        id: 'UN-USLAX',
        kind: 'lighthouse',
        domain: 'MARITIME_DROP',
        label: 'Faro Los Ángeles (USLAX)',
        x: 13.2,
        y: 12.2,
        baseX: 13.2,
        baseY: 12.2,
        color: COLORS.commerce,
        fragment: '1f',
        speed: 0,
        detail: 'Pulso de comercio marítimo Pacífico',
      },
    ];
  }

  class DigitalTerraKeyDoom {
    constructor(canvas, callbacks) {
      this.canvas = canvas;
      this.ctx = canvas.getContext('2d');
      this.cb = callbacks || {};

      // Player starts looking directly down the grand central reef trench toward buoy, fish, lighthouse, and Kraken
      this.player = {
        x: 1.8,
        y: 8.5,
        angle: -0.02,
        fov: Math.PI / 3,
        walkPhase: 0,
        sonarFlash: 0,
      };

      this.keys = Object.create(null);
      this.holdAction = null;
      this.entities = createEntities();
      this.tickSec = Math.floor(Date.now() / 1000);
      this.pulseCount = 0;
      this.waveRadius = 0;
      this.lockedEntity = null;
      this.fragments = [];
      this.mode = 'simulation'; // 'simulation' | 'live'
      this.ws = null;
      this.dragging = false;
      this.lastPointerX = 0;
      this.reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      this.lastFrameTime = performance.now();

      this.bindInputs();
      this.startTickLoop();
      this.loop(performance.now());
    }

    bindInputs() {
      window.addEventListener('keydown', (e) => {
        // Ignore if user is typing in an input
        if (e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA')) return;
        const k = e.key.toLowerCase();
        if (['w', 'a', 's', 'd', 'arrowup', 'arrowdown', 'arrowleft', 'arrowright', ' '].includes(k)) {
          // Only intercept movement when canvas or game section is focused/hovered or active
          if (this.isGameActive()) {
            e.preventDefault();
            if (k === ' ') {
              this.captureTargetedFragment();
              return;
            }
            this.keys[k] = true;
          }
        }
      });

      window.addEventListener('keyup', (e) => {
        this.keys[e.key.toLowerCase()] = false;
      });

      this.canvas.addEventListener('pointerdown', (e) => {
        this.canvas.focus();
        this.dragging = true;
        this.lastPointerX = e.clientX;
        this.dragMoved = false;
      });

      window.addEventListener('pointermove', (e) => {
        if (!this.dragging) return;
        const dx = e.clientX - this.lastPointerX;
        if (Math.abs(dx) > 3) this.dragMoved = true;
        this.lastPointerX = e.clientX;
        this.player.angle += dx * 0.0055;
      });

      window.addEventListener('pointerup', () => {
        if (this.dragging && !this.dragMoved) {
          this.captureTargetedFragment();
        }
        this.dragging = false;
      });
    }

    isGameActive() {
      const rect = this.canvas.getBoundingClientRect();
      const inView = rect.top < window.innerHeight && rect.bottom > 0;
      return inView;
    }

    setHoldAction(action) {
      this.holdAction = action;
    }

    startTickLoop() {
      this.refreshTickFragments();
      setInterval(() => {
        this.tickSec = Math.floor(Date.now() / 1000);
        this.pulseCount += 1;
        this.waveRadius = 0;
        if (this.mode === 'simulation') {
          this.refreshTickFragments();
        }
        if (this.cb.onTick) {
          this.cb.onTick(this.getTelemetrySnapshot());
        }
      }, 1000);
    }

    refreshTickFragments() {
      this.entities.forEach((ent, idx) => {
        ent.fragment = shaLikeFragment(this.tickSec * 31 + idx * 97 + ent.id.length * 13);
      });
    }

    connectLiveServer(wsUrl) {
      this.disconnectLiveServer();
      try {
        const ws = new WebSocket(wsUrl);
        this.ws = ws;
        ws.onopen = () => {
          this.mode = 'live';
          this.log(`WS conectado a ${wsUrl} (esperando pulsos Ed25519 1 Hz)`);
          if (this.cb.onModeChange) this.cb.onModeChange('live');
        };
        ws.onmessage = (evt) => {
          try {
            const msg = JSON.parse(evt.data);
            if (msg && msg.pulse && msg.pulse.tick_unix_sec) {
              this.tickSec = msg.pulse.tick_unix_sec;
              this.waveRadius = 0;
              const hashSeed = parseInt(String(msg.pulse.pulse_hash || '0').slice(0, 8), 16) || this.tickSec;
              this.entities.forEach((ent, idx) => {
                ent.fragment = shaLikeFragment(hashSeed + idx * 53);
              });
              if (this.cb.onTick) this.cb.onTick(this.getTelemetrySnapshot(msg.pulse.pulse_hash));
            }
          } catch (_) {
            // Keep resilient if non-JSON message arrives
          }
        };
        ws.onerror = () => {
          this.mode = 'simulation';
          this.log('Servidor local no detectado en localhost:8080; manteniendo simulación 1 Hz local.');
          if (this.cb.onModeChange) this.cb.onModeChange('simulation');
        };
        ws.onclose = () => {
          if (this.mode === 'live') {
            this.mode = 'simulation';
            this.log('Conexión WS cerrada; regresando a simulación determinista local 1 Hz.');
            if (this.cb.onModeChange) this.cb.onModeChange('simulation');
          }
        };
      } catch (_) {
        this.mode = 'simulation';
        this.log('No fue posible abrir WebSocket local; simulación local activa.');
      }
    }

    disconnectLiveServer() {
      if (this.ws) {
        try {
          this.ws.close();
        } catch (_) {}
        this.ws = null;
      }
      this.mode = 'simulation';
      if (this.cb.onModeChange) this.cb.onModeChange('simulation');
    }

    resetSession() {
      this.fragments = [];
      this.player.x = 1.8;
      this.player.y = 8.5;
      this.player.angle = -0.02;
      this.log('Zeroize completado: buffer de fragmentos y llave efímera borrados de RAM.');
      if (this.cb.onFragmentsChange) this.cb.onFragmentsChange(this.fragments, null);
      if (this.cb.onTick) this.cb.onTick(this.getTelemetrySnapshot());
    }

    triggerKrakenWave() {
      const kraken = this.entities.find((e) => e.kind === 'kraken');
      if (kraken) {
        // Bring Kraken anomaly closer to the central trench temporarily
        kraken.baseX = 6.8;
        kraken.baseY = 7.2;
        kraken.fragment = shaLikeFragment(this.tickSec * 77 + 1337);
        this.waveRadius = 0;
        this.log(`Simulacro Kraken activado (is_simulation=true) en sector central · fragmento ${kraken.fragment}`);
      }
    }

    async captureTargetedFragment() {
      this.player.sonarFlash = 1.0;
      const target = this.lockedEntity || this.findNearestEntity();
      if (!target) return;

      if (this.fragments.length >= 8) {
        this.fragments.shift();
      }

      const pick = {
        fragment: target.fragment,
        source: target.id,
        domain: target.domain,
        tick: this.tickSec,
        quadkey: this.computePseudoQuadkey(),
      };
      this.fragments.push(pick);
      this.log(`Capturado [${pick.fragment}] desde ${target.id} (${target.domain}) en tick ${pick.tick}`);

      const derivedHex = await this.deriveEphemeralKeyHex();
      if (this.cb.onFragmentsChange) {
        this.cb.onFragmentsChange(this.fragments, derivedHex);
      }
      if (this.cb.onTick) {
        this.cb.onTick(this.getTelemetrySnapshot());
      }
    }

    async deriveEphemeralKeyHex() {
      if (this.fragments.length === 0) return null;
      const payload = [
        'DIGITALTERRAKEY:ARCH:v1:FPS_DEMO',
        `tick=${this.tickSec}`,
        `qk=${this.computePseudoQuadkey()}`,
        `picks=${this.fragments.map((f) => `${f.domain}:${f.fragment}`).join(',')}`,
      ].join('|');

      if (window.crypto && window.crypto.subtle) {
        const enc = new TextEncoder().encode(payload);
        const h1 = new Uint8Array(await window.crypto.subtle.digest('SHA-256', enc));
        const enc2 = new TextEncoder().encode(payload + ':TIER_EXPANSION');
        const h2 = new Uint8Array(await window.crypto.subtle.digest('SHA-256', enc2));
        const full = new Uint8Array(64);
        full.set(h1, 0);
        full.set(h2, 32);
        const byteCount = this.fragments.length >= 8 ? 64 : this.fragments.length >= 4 ? 32 : 16;
        return Array.from(full.slice(0, byteCount))
          .map((b) => b.toString(16).padStart(2, '0'))
          .join('');
      }
      // Fallback deterministic hex if WebCrypto unavailable on non-HTTPS file preview
      let out = '';
      for (let i = 0; i < 32; i++) {
        out += shaLikeFragment(this.tickSec + i * 41 + payload.length);
      }
      return out;
    }

    findNearestEntity() {
      let best = null;
      let bestDist = Infinity;
      for (const ent of this.entities) {
        const d = Math.hypot(ent.x - this.player.x, ent.y - this.player.y);
        if (d < bestDist) {
          bestDist = d;
          best = ent;
        }
      }
      return best;
    }

    computePseudoQuadkey() {
      // Maps world coords to Puerto Vallarta / Manzanillo Pacific sector (20.65N, -105.23W)
      const lat = (19.05 + (this.player.y / MAP_SIZE) * 1.8).toFixed(5);
      const lon = (-105.55 + (this.player.x / MAP_SIZE) * 1.4).toFixed(5);
      const z = this.fragments.length >= 8 ? 30 : this.fragments.length >= 5 ? 18 : this.fragments.length >= 2 ? 12 : 6;
      return `z${z}:${lat},${lon}`;
    }

    getSecurityTier() {
      const n = this.fragments.length;
      if (n >= 8) return { code: 'T4_FACE_TO_FACE', bits: '512-bit' };
      if (n >= 5) return { code: 'T3_REEF', bits: '384-bit' };
      if (n >= 2) return { code: 'T2_COASTAL', bits: '256-bit' };
      return { code: 'T1_ORBIT', bits: '128-bit' };
    }

    getTelemetrySnapshot(pulseHash) {
      const tier = this.getSecurityTier();
      return {
        tickSec: this.tickSec,
        quadkey: this.computePseudoQuadkey(),
        tier,
        mode: this.mode,
        target: this.lockedEntity,
        pulseHash: pulseHash || `${shaLikeFragment(this.tickSec)}${shaLikeFragment(this.tickSec + 7)}${shaLikeFragment(this.tickSec + 19)}...`,
        fragmentCount: this.fragments.length,
      };
    }

    log(msg) {
      if (this.cb.onLog) this.cb.onLog(msg);
    }

    canMoveTo(nx, ny) {
      const pad = 0.24;
      const checks = [
        [nx - pad, ny - pad],
        [nx + pad, ny - pad],
        [nx - pad, ny + pad],
        [nx + pad, ny + pad],
      ];
      for (const [cx, cy] of checks) {
        const mx = Math.floor(cx);
        const my = Math.floor(cy);
        if (mx < 0 || my < 0 || mx >= MAP_SIZE || my >= MAP_SIZE) return false;
        if (WORLD_MAP[my][mx] > 0) return false;
      }
      return true;
    }

    update(dt) {
      const moveSpeed = 3.1 * dt;
      const rotSpeed = 2.15 * dt;
      let moved = false;

      const forward = this.keys['w'] || this.keys['arrowup'] || this.holdAction === 'up';
      const backward = this.keys['s'] || this.keys['arrowdown'] || this.holdAction === 'down';
      const left = this.keys['a'] || this.keys['arrowleft'] || this.holdAction === 'left';
      const right = this.keys['d'] || this.keys['arrowright'] || this.holdAction === 'right';

      if (left) this.player.angle -= rotSpeed;
      if (right) this.player.angle += rotSpeed;

      const dirX = Math.cos(this.player.angle);
      const dirY = Math.sin(this.player.angle);

      if (forward) {
        const nx = this.player.x + dirX * moveSpeed;
        const ny = this.player.y + dirY * moveSpeed;
        if (this.canMoveTo(nx, this.player.y)) {
          this.player.x = nx;
          moved = true;
        }
        if (this.canMoveTo(this.player.x, ny)) {
          this.player.y = ny;
          moved = true;
        }
      }
      if (backward) {
        const nx = this.player.x - dirX * moveSpeed;
        const ny = this.player.y - dirY * moveSpeed;
        if (this.canMoveTo(nx, this.player.y)) {
          this.player.x = nx;
          moved = true;
        }
        if (this.canMoveTo(this.player.x, ny)) {
          this.player.y = ny;
          moved = true;
        }
      }

      if (moved && !this.reducedMotion) {
        this.player.walkPhase += dt * 9.5;
      }

      if (this.player.sonarFlash > 0) {
        this.player.sonarFlash = Math.max(0, this.player.sonarFlash - dt * 2.8);
      }

      this.waveRadius = Math.min(12, this.waveRadius + dt * 5.2);

      // Animate swimming FaceCheck fish & Kraken gently along navigable water
      const t = performance.now() * 0.001;
      for (const ent of this.entities) {
        if (ent.speed > 0 && !this.reducedMotion) {
          const tx = ent.baseX + Math.cos(t * ent.speed + (ent.phase || 0)) * 0.9;
          const ty = ent.baseY + Math.sin(t * ent.speed * 0.8 + (ent.phase || 0)) * 0.7;
          if (WORLD_MAP[Math.floor(ty)] && WORLD_MAP[Math.floor(ty)][Math.floor(tx)] === 0) {
            ent.x = tx;
            ent.y = ty;
          }
        }
      }
    }

    render() {
      const ctx = this.ctx;
      const w = this.canvas.width;
      const h = this.canvas.height;
      const halfH = h / 2;
      const bob = this.reducedMotion ? 0 : Math.sin(this.player.walkPhase) * 4;

      // 1. Submarine ceiling (ocean surface glow above) and abyssal sea floor
      const ceilGrad = ctx.createLinearGradient(0, 0, 0, halfH + bob);
      ceilGrad.addColorStop(0, '#041d33');
      ceilGrad.addColorStop(1, '#020810');
      ctx.fillStyle = ceilGrad;
      ctx.fillRect(0, 0, w, halfH + bob);

      const floorGrad = ctx.createLinearGradient(0, halfH + bob, 0, h);
      floorGrad.addColorStop(0, '#020810');
      floorGrad.addColorStop(1, '#052236');
      ctx.fillStyle = floorGrad;
      ctx.fillRect(0, halfH + bob, w, h - (halfH + bob));

      // Subtle bathymetric horizontal depth rings on floor
      ctx.strokeStyle = 'rgba(0, 229, 255, 0.08)';
      ctx.lineWidth = 1;
      for (let i = 1; i <= 5; i++) {
        const y = halfH + bob + (i * i) * 7.5;
        if (y < h) {
          ctx.beginPath();
          ctx.moveTo(0, y);
          ctx.lineTo(w, y);
          ctx.stroke();
        }
      }

      // 2. DDA Raycasting for every vertical column (scaled by 2px for crisp retro DOOM 60 FPS speed)
      const stripW = 2;
      const numRays = Math.ceil(w / stripW);
      const zBuffer = new Float32Array(numRays);
      const timeSec = performance.now() * 0.001;

      for (let i = 0; i < numRays; i++) {
        const cameraX = (2 * i) / numRays - 1;
        const rayAngle = this.player.angle + Math.atan(cameraX * Math.tan(this.player.fov / 2));
        const rayDirX = Math.cos(rayAngle);
        const rayDirY = Math.sin(rayAngle);

        let mapX = Math.floor(this.player.x);
        let mapY = Math.floor(this.player.y);

        const deltaDistX = Math.abs(1 / (rayDirX || 1e-6));
        const deltaDistY = Math.abs(1 / (rayDirY || 1e-6));

        let stepX = 0;
        let stepY = 0;
        let sideDistX = 0;
        let sideDistY = 0;

        if (rayDirX < 0) {
          stepX = -1;
          sideDistX = (this.player.x - mapX) * deltaDistX;
        } else {
          stepX = 1;
          sideDistX = (mapX + 1.0 - this.player.x) * deltaDistX;
        }
        if (rayDirY < 0) {
          stepY = -1;
          sideDistY = (this.player.y - mapY) * deltaDistY;
        } else {
          stepY = 1;
          sideDistY = (mapY + 1.0 - this.player.y) * deltaDistY;
        }

        let hit = 0;
        let side = 0;
        let guard = 0;
        while (hit === 0 && guard < 36) {
          guard++;
          if (sideDistX < sideDistY) {
            sideDistX += deltaDistX;
            mapX += stepX;
            side = 0;
          } else {
            sideDistY += deltaDistY;
            mapY += stepY;
            side = 1;
          }
          if (mapX < 0 || mapY < 0 || mapX >= MAP_SIZE || mapY >= MAP_SIZE) {
            hit = 3;
            break;
          }
          if (WORLD_MAP[mapY][mapX] > 0) {
            hit = WORLD_MAP[mapY][mapX];
          }
        }

        const rawDist = side === 0 ? sideDistX - deltaDistX : sideDistY - deltaDistY;
        const perpDist = Math.max(0.15, rawDist * Math.cos(rayAngle - this.player.angle));
        zBuffer[i] = perpDist;

        const wallH = Math.min(h * 1.4, (h * 0.85) / perpDist);
        const drawStart = halfH - wallH / 2 + bob;

        // Texture coordinate on wall (0..1)
        let wallX =
          side === 0
            ? this.player.y + rawDist * rayDirY
            : this.player.x + rawDist * rayDirX;
        wallX -= Math.floor(wallX);

        // Layer-colored reef wall shading + distance fog
        const fog = Math.max(0.12, Math.min(1, 1 - perpDist / 12.5));
        const sideShade = side === 1 ? 0.72 : 1.0;
        const intensity = fog * sideShade;

        let r = 0, g = 210, b = 230;
        if (hit === 1) {
          // Matrix Reef Wall (#00ff9d)
          r = 0; g = 215; b = 135;
        } else if (hit === 2) {
          // Lighthouse Maritime Wall (#ffb800)
          r = 235; g = 165; b = 15;
        } else if (hit === 4) {
          // Kraken Honeypot Wall (#ff3b5c)
          r = 230; g = 52; b = 86;
        }

        // Ribbed panel texture lines & subtle 1 Hz wave pulse stripe
        const isSeam = wallX < 0.04 || wallX > 0.96;
        const pulseHighlight =
          Math.abs(perpDist - this.waveRadius) < 0.35 ? 1.45 : 1.0;

        const darkFactor = isSeam ? 0.35 : 0.22;
        ctx.fillStyle = `rgb(${Math.min(255, Math.round(r * intensity * darkFactor * pulseHighlight))}, ${Math.min(255, Math.round(g * intensity * darkFactor * pulseHighlight))}, ${Math.min(255, Math.round(b * intensity * darkFactor * pulseHighlight))})`;
        ctx.fillRect(i * stripW, drawStart, stripW, wallH);

        // Glowing Matrix / data vein streaks on close walls
        if (perpDist < 8 && Math.floor(wallX * 8) % 2 === 0 && !isSeam) {
          const bandOffset = ((timeSec * 0.6 + wallX * 3) % 1) * wallH;
          ctx.fillStyle = `rgba(${r}, ${g}, ${b}, ${(0.28 * intensity).toFixed(3)})`;
          ctx.fillRect(i * stripW, drawStart + bandOffset, stripW, Math.max(3, wallH * 0.08));
        }

        // Crisp top & bottom edge highlight line
        ctx.fillStyle = `rgba(${r}, ${g}, ${b}, ${(0.55 * intensity).toFixed(3)})`;
        ctx.fillRect(i * stripW, drawStart, stripW, 2);
        ctx.fillRect(i * stripW, drawStart + wallH - 2, stripW, 2);
      }

      // 3. Render Z-sorted 3D Entities (Boyas, Faros, Peces FaceCheck, Krakens, Nichos)
      const projected = this.entities
        .map((ent) => {
          const dx = ent.x - this.player.x;
          const dy = ent.y - this.player.y;
          const dist = Math.hypot(dx, dy);
          let angleTo = Math.atan2(dy, dx) - this.player.angle;
          while (angleTo > Math.PI) angleTo -= Math.PI * 2;
          while (angleTo < -Math.PI) angleTo += Math.PI * 2;
          return { ent, dist, angleTo };
        })
        .sort((a, b) => b.dist - a.dist);

      let bestLock = null;
      let bestCenterErr = 0.22;

      for (const item of projected) {
        if (Math.abs(item.angleTo) > this.player.fov * 0.75 || item.dist < 0.35) continue;

        const screenX = (0.5 + Math.tan(item.angleTo) / (2 * Math.tan(this.player.fov / 2))) * w;
        const rayIdx = Math.floor(screenX / stripW);
        if (rayIdx < 0 || rayIdx >= numRays) continue;
        if (item.dist > zBuffer[rayIdx] + 0.15) continue; // Occluded behind reef wall

        const spriteH = Math.min(h * 0.72, (h * 0.62) / item.dist);
        const spriteW = spriteH * 0.68;
        const cy = halfH + bob + (item.ent.kind === 'fish' ? Math.sin(timeSec * 3 + (item.ent.phase || 0)) * 8 : 0);
        const cx = screenX;
        const alpha = Math.max(0.25, Math.min(1, 1 - item.dist / 12));

        ctx.save();
        ctx.globalAlpha = alpha;

        // Draw entity silhouette by cyber-physical type
        if (item.ent.kind === 'buoy') {
          // Vertical NOAA oceanographic beacon + expanding signal arc
          ctx.strokeStyle = item.ent.color;
          ctx.lineWidth = Math.max(2, spriteW * 0.06);
          ctx.beginPath();
          ctx.moveTo(cx, cy - spriteH * 0.42);
          ctx.lineTo(cx, cy + spriteH * 0.35);
          ctx.stroke();

          ctx.fillStyle = '#041524';
          ctx.strokeStyle = item.ent.color;
          ctx.beginPath();
          ctx.arc(cx, cy - spriteH * 0.12, spriteW * 0.28, 0, Math.PI * 2);
          ctx.fill();
          ctx.stroke();
        } else if (item.ent.kind === 'lighthouse') {
          // Tapered UN/LOCODE lighthouse pillar with beacon crown
          ctx.fillStyle = '#072036';
          ctx.strokeStyle = item.ent.color;
          ctx.lineWidth = 2;
          ctx.beginPath();
          ctx.moveTo(cx - spriteW * 0.24, cy + spriteH * 0.38);
          ctx.lineTo(cx - spriteW * 0.13, cy - spriteH * 0.34);
          ctx.lineTo(cx + spriteW * 0.13, cy - spriteH * 0.34);
          ctx.lineTo(cx + spriteW * 0.24, cy + spriteH * 0.38);
          ctx.closePath();
          ctx.fill();
          ctx.stroke();

          ctx.fillStyle = item.ent.color;
          ctx.beginPath();
          ctx.arc(cx, cy - spriteH * 0.38, spriteW * 0.14, 0, Math.PI * 2);
          ctx.fill();
        } else if (item.ent.kind === 'fish') {
          // Sleek bioluminescent FaceCheck geometric fish
          ctx.fillStyle = '#041524';
          ctx.strokeStyle = item.ent.color;
          ctx.lineWidth = 2;
          ctx.beginPath();
          ctx.ellipse(cx, cy, spriteW * 0.34, spriteH * 0.16, 0, 0, Math.PI * 2);
          ctx.fill();
          ctx.stroke();
          // Tail fin
          ctx.beginPath();
          ctx.moveTo(cx + spriteW * 0.3, cy);
          ctx.lineTo(cx + spriteW * 0.5, cy - spriteH * 0.14);
          ctx.lineTo(cx + spriteW * 0.5, cy + spriteH * 0.14);
          ctx.closePath();
          ctx.fillStyle = item.ent.color;
          ctx.fill();
        } else if (item.ent.kind === 'kraken') {
          // Threat anomaly diamond with defensive tentacles
          ctx.strokeStyle = item.ent.color;
          ctx.lineWidth = 2;
          ctx.fillStyle = '#1b0710';
          ctx.beginPath();
          ctx.moveTo(cx, cy - spriteH * 0.36);
          ctx.lineTo(cx + spriteW * 0.34, cy);
          ctx.lineTo(cx, cy + spriteH * 0.3);
          ctx.lineTo(cx - spriteW * 0.34, cy);
          ctx.closePath();
          ctx.fill();
          ctx.stroke();
        } else {
          // Matrix Reef / Physical-only Niche crystal node
          ctx.fillStyle = '#031c17';
          ctx.strokeStyle = item.ent.color;
          ctx.lineWidth = 2;
          ctx.strokeRect(cx - spriteW * 0.26, cy - spriteH * 0.26, spriteW * 0.52, spriteH * 0.52);
          ctx.fillRect(cx - spriteW * 0.26, cy - spriteH * 0.26, spriteW * 0.52, spriteH * 0.52);
        }

        // Live 2-character hex fragment badge floating cleanly on entity
        const fontSize = Math.max(11, Math.min(20, Math.round(spriteH * 0.17)));
        ctx.font = `700 ${fontSize}px 'JetBrains Mono', monospace`;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillStyle = item.ent.color;
        ctx.fillText(item.ent.fragment, cx, cy - spriteH * 0.52);

        ctx.restore();

        // Check if player's crosshair is locked on this entity
        const err = Math.abs(item.angleTo);
        if (err < bestCenterErr && item.dist < 9.5) {
          bestCenterErr = err;
          bestLock = { ...item.ent, distanceM: Math.round(item.dist * 12) };
        }
      }

      this.lockedEntity = bestLock;

      // 4. First-person DOOM-style Submarine Scanner Viewmodel + Sonar Pulse Beam
      this.drawFirstPersonScanner(ctx, w, h, bob);

      // 5. Center Targeting Crosshair & Lock-on Readout
      this.drawReticle(ctx, w, h);

      // 6. Top-right Tactical Minimap (2D Radar + 1 Hz Wave + Player FOV)
      this.drawMinimap(ctx, w);
    }

    drawFirstPersonScanner(ctx, w, h, bob) {
      const recoil = this.player.sonarFlash * 18;
      const cx = w * 0.5;
      const baseY = h - 4 + recoil + Math.abs(bob) * 1.4;

      // Sonar pulse ring when capturing fragment
      if (this.player.sonarFlash > 0.02) {
        const radius = (1 - this.player.sonarFlash) * Math.min(w, h) * 0.42;
        ctx.save();
        ctx.strokeStyle = `rgba(0, 255, 157, ${(this.player.sonarFlash * 0.85).toFixed(3)})`;
        ctx.lineWidth = 3;
        ctx.beginPath();
        ctx.arc(cx, h * 0.5, radius, 0, Math.PI * 2);
        ctx.stroke();
        ctx.restore();
      }

      // Minimal geometric submarine scanner emitter at bottom center (DOOM weapon silhouette)
      ctx.save();
      ctx.fillStyle = '#061a2e';
      ctx.strokeStyle = '#00e5ff';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(cx - 56, baseY);
      ctx.lineTo(cx - 34, baseY - 62);
      ctx.lineTo(cx + 34, baseY - 62);
      ctx.lineTo(cx + 56, baseY);
      ctx.closePath();
      ctx.fill();
      ctx.stroke();

      // Core lens
      ctx.fillStyle = this.player.sonarFlash > 0.1 ? '#00ff9d' : '#00e5ff';
      ctx.fillRect(cx - 18, baseY - 50, 36, 10);
      ctx.restore();
    }

    drawReticle(ctx, w, h) {
      const cx = w / 2;
      const cy = h / 2;
      const locked = Boolean(this.lockedEntity);
      ctx.save();
      ctx.strokeStyle = locked ? this.lockedEntity.color : 'rgba(244, 250, 255, 0.55)';
      ctx.lineWidth = locked ? 2 : 1.5;

      const r = locked ? 18 : 12;
      ctx.beginPath();
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
      ctx.stroke();

      ctx.beginPath();
      ctx.moveTo(cx - r - 6, cy);
      ctx.lineTo(cx - r + 4, cy);
      ctx.moveTo(cx + r - 4, cy);
      ctx.lineTo(cx + r + 6, cy);
      ctx.moveTo(cx, cy - r - 6);
      ctx.lineTo(cx, cy - r + 4);
      ctx.moveTo(cx, cy + r - 4);
      ctx.lineTo(cx, cy + r + 6);
      ctx.stroke();

      if (locked) {
        const text = `${this.lockedEntity.label}  [${this.lockedEntity.fragment}]  ${this.lockedEntity.distanceM}m`;
        ctx.font = "600 12px 'JetBrains Mono', monospace";
        const tw = ctx.measureText(text).width + 20;
        ctx.fillStyle = 'rgba(2, 8, 16, 0.85)';
        ctx.strokeStyle = this.lockedEntity.color;
        ctx.lineWidth = 1;
        ctx.fillRect(cx - tw / 2, cy - 46, tw, 24);
        ctx.strokeRect(cx - tw / 2, cy - 46, tw, 24);

        ctx.fillStyle = '#f4faff';
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(text, cx, cy - 34);
      }
      ctx.restore();
    }

    drawMinimap(ctx, w) {
      const scale = 7;
      const size = MAP_SIZE * scale;
      const ox = w - size - 14;
      const oy = 14;

      ctx.save();
      ctx.fillStyle = 'rgba(2, 8, 16, 0.86)';
      ctx.strokeStyle = 'rgba(0, 229, 255, 0.45)';
      ctx.lineWidth = 1;
      ctx.fillRect(ox - 2, oy - 2, size + 4, size + 4);
      ctx.strokeRect(ox - 2, oy - 2, size + 4, size + 4);

      for (let y = 0; y < MAP_SIZE; y++) {
        for (let x = 0; x < MAP_SIZE; x++) {
          const cell = WORLD_MAP[y][x];
          if (cell > 0) {
            ctx.fillStyle =
              cell === 1
                ? 'rgba(0, 255, 157, 0.42)'
                : cell === 2
                  ? 'rgba(255, 184, 0, 0.48)'
                  : cell === 4
                    ? 'rgba(255, 59, 92, 0.5)'
                    : 'rgba(0, 229, 255, 0.35)';
            ctx.fillRect(ox + x * scale, oy + y * scale, scale - 1, scale - 1);
          }
        }
      }

      // 1 Hz expanding wave circle from buoy
      const waveR = Math.max(0, Math.min(size * 0.65, this.waveRadius * scale * 0.7));
      ctx.strokeStyle = 'rgba(0, 229, 255, 0.38)';
      ctx.beginPath();
      ctx.arc(ox + 3.5 * scale, oy + 3.5 * scale, waveR, 0, Math.PI * 2);
      ctx.stroke();

      // Entities on radar
      for (const ent of this.entities) {
        ctx.fillStyle = ent.color;
        ctx.fillRect(ox + ent.x * scale - 2, oy + ent.y * scale - 2, 4, 4);
      }

      // Player position + FOV cone
      const px = ox + this.player.x * scale;
      const py = oy + this.player.y * scale;
      ctx.strokeStyle = '#f4faff';
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.moveTo(px, py);
      ctx.lineTo(px + Math.cos(this.player.angle - 0.4) * 14, py + Math.sin(this.player.angle - 0.4) * 14);
      ctx.moveTo(px, py);
      ctx.lineTo(px + Math.cos(this.player.angle + 0.4) * 14, py + Math.sin(this.player.angle + 0.4) * 14);
      ctx.stroke();

      ctx.fillStyle = '#00ff9d';
      ctx.beginPath();
      ctx.arc(px, py, 2.5, 0, Math.PI * 2);
      ctx.fill();

      ctx.restore();
    }

    loop(now) {
      const dt = Math.max(0, Math.min(0.05, (now - this.lastFrameTime) / 1000));
      this.lastFrameTime = now;
      this.update(dt);
      this.render();
      requestAnimationFrame((t) => this.loop(t));
    }
  }

  window.DigitalTerraKeyDoom = DigitalTerraKeyDoom;
})();
