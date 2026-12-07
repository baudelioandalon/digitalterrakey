#!/usr/bin/env node
import { bundle } from '@remotion/bundler';
import { openBrowser, renderStill, selectComposition } from '@remotion/renderer';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const videoDir = path.resolve(__dirname, '..');
const chromePath = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';

const epArgIdx = process.argv.indexOf('--episode');
const episode = epArgIdx >= 0 ? process.argv[epArgIdx + 1] : null;

const timelinePath = episode
  ? path.join(videoDir, 'public', 'audio', episode, 'timeline.json')
  : path.join(videoDir, 'public', 'audio', 'timeline.json');
const stillsDir = episode
  ? path.join(videoDir, 'out', 'stills', episode)
  : path.join(videoDir, 'out', 'stills');

fs.mkdirSync(stillsDir, { recursive: true });
const timeline = JSON.parse(fs.readFileSync(timelinePath, 'utf-8'));

const legacyTargets = [
  ['01_s1_hook', 's1_hook', 0.72],
  ['02_s1_earth_heart', 's1_earth_heart', 0.72],
  ['03_s1_agenda', 's1_agenda', 0.85],
  ['04_s2_buoys', 's2_buoys', 0.55],
  ['05_s2_fish_consume', 's2_fish_consume', 0.72],
  ['06_s2_pulse_death', 's2_pulse_death', 0.82],
  ['07_s3_brands_api', 's3_brands_api', 0.65],
  ['07b_s3_symbionts', 's3_symbionts', 0.72],
  ['08_s3_two_char', 's3_two_char', 0.72],
  ['09_s3_kraken', 's3_kraken', 0.55],
  ['10_s4_wave', 's4_wave', 0.50],
  ['11_s4_zoom', 's4_zoom', 0.85],
  ['12_s5_depths_ecosystem', 's5_depths_ecosystem', 0.75],
  ['13_s5_fish_serendipity', 's5_fish_serendipity', 0.82],
  ['14_s5_share_loc', 's5_share_loc', 0.75],
  ['15_s5_mercaditos', 's5_mercaditos', 0.65],
  ['15b_s5_surveys_stats', 's5_surveys_stats', 0.85],
  ['16_s5_radar_daas', 's5_radar_daas', 0.75],
  ['17_s6_coin', 's6_coin', 0.65],
  ['18_s6_outro', 's6_outro', 0.75],
];

const ep01Targets = [
  ['01_paradox', 'ep1_s1_paradox', 0.72],
  ['02_thermodynamics', 'ep1_s1_thermodynamics', 0.68],
  ['03_earth_heart', 'ep1_s1_earth_heart', 0.76],
  ['04_miniseries', 'ep1_s1_miniseries', 0.75],
  ['05_buoys_map', 'ep1_s2_intro', 0.70],
  ['06_buoy_root', 'ep1_s2_buoy_root', 0.75],
  ['07_unlocode', 'ep1_s3_unlocode', 0.72],
  ['08_customs_hash', 'ep1_s3_customs_hash', 0.74],
  ['09_hmac_privacy', 'ep1_s4_hmac_privacy', 0.70],
  ['10_consume_rules', 'ep1_s4_consume_rules', 0.75],
  ['11_lineage_diet', 'ep1_s4_lineage_diet', 0.78],
  ['12_pulse_death', 'ep1_s4_pulse_death', 0.82],
  ['13_real_economy', 'ep1_s5_real_economy_in', 0.72],
  ['14_dtk_currency', 'ep1_s5_dtk_currency', 0.75],
  ['15_ep2_bridge', 'ep1_s5_ep2_bridge', 0.78],
];

const ep02Targets = [
  ['01_recap', 'ep2_s1_recap', 0.72],
  ['02_gdelt', 'ep2_s1_gdelt', 0.70],
  ['03_webhooks', 'ep2_s2_webhooks_get_post', 0.72],
  ['04_self_links', 'ep2_s2_self_links', 0.78],
  ['05_multi_reefs', 'ep2_s2_multi_reefs', 0.72],
  ['06_uber_pair', 'ep2_s3_uber_pair', 0.70],
  ['07_didi_mirror', 'ep2_s3_didi_mirror', 0.72],
  ['08_twochar_cut', 'ep2_s4_twochar_cut', 0.72],
  ['09_irreversible', 'ep2_s4_irreversible', 0.72],
  ['10_ping_currents', 'ep2_s5_ping_currents', 0.75],
  ['11_krakens', 'ep2_s5_krakens', 0.72],
  ['12_ep3_bridge', 'ep2_s5_ep3_bridge', 0.78],
];

const ep03Targets = [
  ['01_five_crates', 'ep3_s1_five_crates', 0.72],
  ['02_wasm_boundary', 'ep3_s1_wasm_boundary', 0.72],
  ['03_utc_heartbeat', 'ep3_s2_utc_heartbeat', 0.72],
  ['04_haversine_wave', 'ep3_s2_haversine_wave', 0.72],
  ['05_quadkey_u64', 'ep3_s3_quadkey_u64', 0.72],
  ['06_t4_face_to_face', 'ep3_s3_t4_face_to_face', 0.72],
  ['07_master_mix', 'ep3_s3_master_mix', 0.72],
  ['08_stealth_wasm', 'ep3_s4_stealth_wasm', 0.72],
  ['09_fail_closed', 'ep3_s4_fail_closed', 0.72],
  ['10_merkle_proof', 'ep3_s5_merkle_proof', 0.72],
  ['11_wallets_out', 'ep3_s5_wallets_out', 0.72],
  ['12_ep4_bridge', 'ep3_s5_ep4_bridge', 0.78],
];

const ep04Targets = [
  ['01_surface_forge', 'ep4_s1_surface_forge', 0.72],
  ['02_cables_galaxies', 'ep4_s1_cables_galaxies', 0.72],
  ['03_doom_raycaster', 'ep4_s1_doom_raycaster', 0.72],
  ['04_triple_avatar', 'ep4_s2_triple_avatar', 0.72],
  ['05_share_location', 'ep4_s2_share_location', 0.72],
  ['06_mercaditos_live', 'ep4_s3_mercaditos_live', 0.72],
  ['07_dtk_checkout', 'ep4_s3_dtk_checkout', 0.72],
  ['08_distributions_1', 'ep4_s3_six_distributions_1', 0.72],
  ['09_distributions_2', 'ep4_s3_six_distributions_2', 0.72],
  ['10_radar_niches', 'ep4_s4_radar_niches', 0.72],
  ['11_circular_economy', 'ep4_s4_circular_economy', 0.72],
  ['12_grand_finale', 'ep4_s5_grand_finale', 0.78],
];

const targetMap = {
  ep01: { targets: ep01Targets, compId: 'DigitalTerraKeyEp01' },
  ep02: { targets: ep02Targets, compId: 'DigitalTerraKeyEp02' },
  ep03: { targets: ep03Targets, compId: 'DigitalTerraKeyEp03' },
  ep04: { targets: ep04Targets, compId: 'DigitalTerraKeyEp04' },
};

const { targets, compId } = episode && targetMap[episode]
  ? targetMap[episode]
  : { targets: legacyTargets, compId: 'DigitalTerraKeyExplainer' };

console.log(`[STILL] Bundling Remotion project for ${compId}...`);
const serveUrl = await bundle({
  entryPoint: path.join(videoDir, 'src', 'index.ts'),
  publicDir: path.join(videoDir, 'public'),
});

const browser = await openBrowser('chrome', {
  browserExecutable: chromePath,
});

try {
  const composition = await selectComposition({
    serveUrl,
    id: compId,
    puppeteerInstance: browser,
  });

  for (const [name, beatId, ratio] of targets) {
    const b = timeline.beats[beatId];
    if (!b) throw new Error(`Unknown beat ${beatId}`);
    const frame = Math.round(b.startFrame + b.durationFrames * ratio);
    const outPng = path.join(stillsDir, `${name}.png`);
    await renderStill({
      composition,
      serveUrl,
      output: outPng,
      frame,
      imageFormat: 'png',
      puppeteerInstance: browser,
    });
    console.log(`[STILL] OK ${name}.png (beat=${beatId}, frame=${frame})`);
  }
} finally {
  await browser.close({ silent: false });
}

console.log(`[STILL] Done! ${targets.length} PNGs saved in ${stillsDir}`);
