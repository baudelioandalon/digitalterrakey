import React, { useId } from 'react';

interface P4EspejoMarkProps {
  x?: number;
  y?: number;
  size?: number;
  eyeColor?: string;
  bodyColor?: string;
  opacity?: number;
}

/**
 * Vector inline SVG <g> for placing the official DigitalTerraKey P4 Espejo brand mark
 * inside Remotion SVG stages without extra network/asset decode overhead.
 */
export const P4EspejoSvgGroup: React.FC<P4EspejoMarkProps> = ({
  x = 0,
  y = 0,
  size = 160,
  eyeColor = '#00FF9D',
  bodyColor = '#F8FAFC',
  opacity = 1,
}) => {
  const uid = useId().replace(/[^a-zA-Z0-9_-]/g, '');
  const maskId = `dtk-p4-mask-${uid}`;
  const s = size / 1000;

  return (
    <g
      transform={`translate(${x - size / 2}, ${y - size / 2}) scale(${s})`}
      opacity={opacity}
    >
      <defs>
        <mask id={maskId}>
          <rect width="1000" height="1000" fill="#FFFFFF" />
          <g transform="translate(616, 418) rotate(6)">
            <path
              d="M 0 0 L -24 38.83"
              stroke="#000000"
              strokeWidth={12}
              strokeLinecap="butt"
            />
            <path
              d="M -31.68 0 L -55.68 38.83"
              stroke="#000000"
              strokeWidth={7.4}
              strokeLinecap="butt"
            />
          </g>
        </mask>
      </defs>
      <g mask={`url(#${maskId})`}>
        <path
          d="M 794 568 C 806 478, 734 374, 588 338 L 558 282 L 514 334 C 344 342, 212 446, 208 598 C 206 676, 262 738, 354 742 C 314 702, 296 652, 314 596 C 348 492, 486 468, 596 526 C 676 568, 744 618, 794 568 Z"
          fill={bodyColor}
        />
        <path
          d="M 378 714 C 346 634, 374 546, 466 518 C 418 572, 416 644, 458 702 C 430 718, 402 722, 378 714 Z"
          fill={bodyColor}
        />
      </g>
      <g transform="translate(698, 502) rotate(14)">
        <path d="M -23.04 0 L 0 -14.24 L 23.04 0 L 0 14.24 Z" fill={eyeColor} />
      </g>
    </g>
  );
};
