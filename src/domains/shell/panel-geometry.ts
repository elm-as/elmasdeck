export interface PanelGeometry {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface PanelLimits {
  minWidth: number;
  minHeight: number;
  viewportWidth: number;
  viewportHeight: number;
}

export interface PanelDelta {
  dx: number;
  dy: number;
}

const EDGE_MARGIN = 8;
export const TOP_BAR_HEIGHT = 44;

function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), Math.max(min, max));
}

/**
 * Initial placement: bottom-right corner, shrunk to fit the viewport.
 */
export function placeBottomRight(width: number, height: number, limits: PanelLimits): PanelGeometry {
  const fittedWidth = Math.min(width, limits.viewportWidth - 40);
  const fittedHeight = Math.min(height, limits.viewportHeight - TOP_BAR_HEIGHT - 30);
  return {
    x: limits.viewportWidth - fittedWidth - 20,
    y: limits.viewportHeight - fittedHeight - 20,
    width: fittedWidth,
    height: fittedHeight,
  };
}

/**
 * Translates a panel while keeping its title bar reachable inside the window.
 */
export function movePanel(origin: PanelGeometry, delta: PanelDelta, limits: PanelLimits): PanelGeometry {
  return {
    ...origin,
    x: clamp(origin.x + delta.dx, EDGE_MARGIN, limits.viewportWidth - origin.width - EDGE_MARGIN),
    y: clamp(origin.y + delta.dy, TOP_BAR_HEIGHT, limits.viewportHeight - 60),
  };
}

/**
 * Resizes from the bottom-left grip: the right edge stays fixed, the panel grows left and down.
 */
export function resizePanel(origin: PanelGeometry, delta: PanelDelta, limits: PanelLimits): PanelGeometry {
  const rightEdge = origin.x + origin.width;
  const width = clamp(origin.width - delta.dx, limits.minWidth, rightEdge - EDGE_MARGIN);
  const height = clamp(origin.height + delta.dy, limits.minHeight, limits.viewportHeight - origin.y - EDGE_MARGIN);
  return { x: rightEdge - width, y: origin.y, width, height };
}
