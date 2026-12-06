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

const targets = episode === 'ep01' ? ep01Targets : legacyTargets;
const compId = episode === 'ep01' ? 'DigitalTerraKeyEp01' : 'DigitalTerraKeyExplainer';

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
