import React, { useMemo, useRef, useState } from 'react';
import { PanResponder, View, useColorScheme } from 'react-native';
import Svg, { Circle, G, Line, Text as SvgText } from 'react-native-svg';
import { getThemeColors } from '@/constants/theme';
import { IconButton } from './Actions';
import { Row } from './Layout';
import { cn } from './utils';

export interface GraphCanvasNode {
  id: string;
  label: string;
  x: number;
  y: number;
  radius: number;
  isFocused?: boolean;
  isHighlighted?: boolean;
}

export interface GraphCanvasEdge {
  id: string;
  sourceId: string;
  targetId: string;
}

export interface GraphCanvasProps {
  width: number;
  height: number;
  nodes: ReadonlyArray<GraphCanvasNode>;
  edges: ReadonlyArray<GraphCanvasEdge>;
  showControls?: boolean;
  onPressNode?: (nodeId: string) => void;
  className?: string;
}

const MIN_SCALE = 0.55;
const MAX_SCALE = 2.4;
const ZOOM_STEP = 0.25;

/**
 * Pure SVG pan/zoom Knowledge Graph canvas (zero store coupling).
 */
export const GraphCanvas: React.FC<GraphCanvasProps> = ({
  width,
  height,
  nodes,
  edges,
  showControls = true,
  onPressNode,
  className,
}) => {
  const isDark = useColorScheme() === 'dark';
  const palette = getThemeColors(isDark);
  const [pan, setPan] = useState({ x: 0, y: 0 });
  const [scale, setScale] = useState(1);
  const panStartRef = useRef({ x: 0, y: 0 });
  const panRef = useRef(pan);
  panRef.current = pan;

  const panResponder = useMemo(
    () =>
      PanResponder.create({
        onMoveShouldSetPanResponder: (_evt, gs) => Math.abs(gs.dx) > 6 || Math.abs(gs.dy) > 6,
        onPanResponderGrant: () => {
          panStartRef.current = { ...panRef.current };
        },
        onPanResponderMove: (_evt, gs) => {
          setPan({ x: panStartRef.current.x + gs.dx, y: panStartRef.current.y + gs.dy });
        },
      }),
    [],
  );

  const nodeMap = useMemo(() => {
    const map = new Map<string, GraphCanvasNode>();
    for (const node of nodes) map.set(node.id, node);
    return map;
  }, [nodes]);

  const adjustZoom = (delta: number) => {
    setScale((prev) => Math.max(MIN_SCALE, Math.min(MAX_SCALE, Number((prev + delta).toFixed(2)))));
  };

  const resetView = () => {
    setPan({ x: 0, y: 0 });
    setScale(1);
  };

  const cx = width / 2;
  const cy = height / 2;
  const transformStr = `translate(${pan.x + cx * (1 - scale)}, ${pan.y + cy * (1 - scale)}) scale(${scale})`;

  return (
    <View
      {...panResponder.panHandlers}
      className={cn('bg-background overflow-hidden rounded-2xl border border-border/50', className)}
    >
      <Svg width={width} height={height}>
        <G transform={transformStr}>
          {edges.map((edge) => {
            const src = nodeMap.get(edge.sourceId);
            const tgt = nodeMap.get(edge.targetId);
            if (!src || !tgt) return null;
            return (
              <Line
                key={edge.id}
                x1={src.x}
                y1={src.y}
                x2={tgt.x}
                y2={tgt.y}
                stroke={palette.border}
                strokeWidth={1.4}
                strokeOpacity={0.85}
              />
            );
          })}
          {nodes.map((node) => {
            const fill = node.isFocused
              ? palette.primary
              : node.isHighlighted
                ? palette.warning
                : palette.info;
            const shortLabel = node.label.length > 18 ? `${node.label.slice(0, 17)}…` : node.label;
            return (
              <G key={node.id} onPress={() => onPressNode?.(node.id)}>
                <Circle
                  cx={node.x}
                  cy={node.y}
                  r={node.radius + 7}
                  fill="transparent"
                />
                <Circle
                  cx={node.x}
                  cy={node.y}
                  r={node.radius}
                  fill={fill}
                  stroke={palette.card}
                  strokeWidth={2}
                />
                <SvgText
                  x={node.x}
                  y={node.y + node.radius + 13}
                  fill={palette.foreground}
                  fontSize={10}
                  fontWeight={node.isFocused ? '700' : '500'}
                  textAnchor="middle"
                >
                  {shortLabel}
                </SvgText>
              </G>
            );
          })}
        </G>
      </Svg>

      {showControls ? (
        <View className="absolute bottom-2.5 right-2.5">
          <Row gap="xs">
            <IconButton icon="minus" size="xs" iconSize="xs" variant="secondary" onPress={() => adjustZoom(-ZOOM_STEP)} />
            <IconButton icon="rotate-ccw" size="xs" iconSize="xs" variant="secondary" onPress={resetView} />
            <IconButton icon="plus" size="xs" iconSize="xs" variant="secondary" onPress={() => adjustZoom(ZOOM_STEP)} />
          </Row>
        </View>
      ) : null}
    </View>
  );
};
