import type { VideoTimeline } from '../timeline.generated';

export type ShortVisualKind =
  | 'prng-trap'
  | 'earth-heart'
  | 'buoy-merkle'
  | 'maritime-drop'
  | 'tide-twochar'
  | 'reef-symbiont'
  | 'facecheck-barrier'
  | 'fish-consume'
  | 'pulse-ecg'
  | 'quadkey-ladder'
  | 'mcp-relay'
  | 'worlds-dtk';

export interface ShortVisualMeta {
  shortId: string;
  number: number;
  totalShorts: number;
  actLabel: string;
  title: string;
  hookBadge: string;
  accent: string;
  depth: number;
  visualKind: ShortVisualKind;
  keyNodes: string[];
  metricLabel: string;
  metricValue: string;
  nextHint: string;
}

export type ShortCompositionProps = {
  shortId: string;
  timeline?: VideoTimeline;
  visual?: ShortVisualMeta;
};
