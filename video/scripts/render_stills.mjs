#!/usr/bin/env node
import { bundle } from '@remotion/bundler';
import { openBrowser, renderStill, selectComposition } from '@remotion/renderer';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const videoDir = path.resolve(__dirname, '..');
const timelinePath = path.join(videoDir, 'public', 'audio', 'timeline.json');
const stillsDir = path.join(videoDir, 'out', 'stills');
const chromePath = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';

fs.mkdirSync(stillsDir, { recursive: true });
const timeline = JSON.parse(fs.readFileSync(timelinePath, 'utf-8'));

const targets = [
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

console.log('[STILL] Bundling Remotion project once...');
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
    id: 'DigitalTerraKeyExplainer',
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
