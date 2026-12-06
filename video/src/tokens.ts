export const VIDEO_WIDTH = 1080;
export const VIDEO_HEIGHT = 1920;
export const VIDEO_FPS = 30;

export const COLORS = {
  bgAbyss: '#020810',
  bgDeep: '#041524',
  bgMid: '#072036',
  surfaceGlass: 'rgba(6, 24, 42, 0.84)',
  surfaceBorder: 'rgba(0, 229, 255, 0.24)',
  gridLine: 'rgba(0, 229, 255, 0.08)',
  layerPhysical: '#00E5FF',
  layerBio: '#A855F7',
  layerBioTeal: '#2DD4BF',
  layerMatrix: '#00FF9D',
  layerCommerce: '#FFB800',
  layerAlert: '#FF3B5C',
  textPrimary: '#F4FAFF',
  textSecondary: '#9EC5DC',
  textMuted: '#638BA6',
} as const;

export const FONTS = {
  display:
    "'SF Pro Display', 'Avenir Next', -apple-system, BlinkMacSystemFont, 'Helvetica Neue', sans-serif",
  body:
    "'SF Pro Text', -apple-system, BlinkMacSystemFont, 'Helvetica Neue', sans-serif",
  mono:
    "'SF Mono', 'Menlo', 'Monaco', 'Courier New', ui-monospace, monospace",
} as const;

export const SAFE_ZONE = {
  top: 108,
  headerHeight: 152,
  stageTop: 268,
  stageBottom: 1404,
  stageHeight: 1136,
  footerTop: 1418,
  footerBottom: 1618,
  footerHeight: 200,
  left: 54,
  right: 114,
  contentWidth: 1080 - 54 - 114,
} as const;

export type TransitionKind =
  | 'orbital-drop'
  | 'lighthouse-sweep'
  | 'twochar-funnel'
  | 'submarine-dive'
  | 'block-ascent'
  | 'none';
