import { COLORS, FONTS } from '../../tokens';

export const WIDE_WIDTH = 1920;
export const WIDE_HEIGHT = 1080;
export const WIDE_FPS = 30;

export { COLORS, FONTS };

export const WIDE_ZONE = {
  left: 64,
  right: 64,
  contentWidth: 1920 - 128, // 1792
  top: 28,
  headerHeight: 96,
  stageTop: 132,
  stageBottom: 916,
  stageHeight: 784,
  footerTop: 932,
  footerBottom: 1052,
  footerHeight: 120,
} as const;
