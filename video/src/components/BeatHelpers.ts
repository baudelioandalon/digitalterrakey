import { TIMELINE, type BeatTiming, type SceneTiming } from '../timeline.generated';
import { VIDEO_FPS } from '../tokens';

export const clamp01 = (v: number): number => Math.max(0, Math.min(1, v));

export const easeOutCubic = (t: number): number => {
  const c = clamp01(t);
  return 1 - Math.pow(1 - c, 3);
};

export const easeInOutCubic = (t: number): number => {
  const c = clamp01(t);
  return c < 0.5 ? 4 * c * c * c : 1 - Math.pow(-2 * c + 2, 3) / 2;
};

export const easeOutBack = (t: number): number => {
  const c = clamp01(t);
  const c1 = 1.70158;
  const c3 = c1 + 1;
  return 1 + c3 * Math.pow(c - 1, 3) + c1 * Math.pow(c - 1, 2);
};

export const pulse1Hz = (globalFrame: number): number => {
  const phase = (globalFrame % VIDEO_FPS) / VIDEO_FPS;
  return Math.exp(-phase * 7.5);
};

export const seededRand = (seed: number): (() => number) => {
  let a = seed >>> 0;
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
};

export interface BeatState {
  beat: BeatTiming;
  active: boolean;
  started: boolean;
  finished: boolean;
  localFrame: number;
  progress: number;
  fadeIn: number;
}

export const getBeatState = (
  globalFrame: number,
  beatId: string,
  beatsMap: Record<string, BeatTiming> = TIMELINE.beats,
): BeatState => {
  const beat = beatsMap[beatId];
  const localFrame = globalFrame - beat.startFrame;
  const started = globalFrame >= beat.startFrame;
  const finished = globalFrame >= beat.endFrame;
  const active = started && !finished;
  const progress = clamp01(localFrame / Math.max(1, beat.durationFrames));
  const fadeIn = easeOutCubic(clamp01(localFrame / 14));
  return {
    beat,
    active,
    started,
    finished,
    localFrame,
    progress,
    fadeIn,
  };
};

export const getActiveBeatForScene = (
  globalFrame: number,
  scene: SceneTiming,
  beatsMap: Record<string, BeatTiming> = TIMELINE.beats,
): { beat: BeatTiming; index: number; progress: number } => {
  let activeIndex = 0;
  for (let i = 0; i < scene.beatIds.length; i++) {
    const b = beatsMap[scene.beatIds[i]];
    if (globalFrame >= b.startFrame) {
      activeIndex = i;
    }
  }
  const beat = beatsMap[scene.beatIds[activeIndex]];
  const progress = clamp01(
    (globalFrame - beat.startFrame) / Math.max(1, beat.durationFrames),
  );
  return { beat, index: activeIndex, progress };
};

export const formatClock = (globalFrame: number): string => {
  const sec = Math.max(0, Math.floor(globalFrame / VIDEO_FPS));
  const mm = String(Math.floor(sec / 60)).padStart(2, '0');
  const ss = String(sec % 60).padStart(2, '0');
  return `${mm}:${ss}`;
};
