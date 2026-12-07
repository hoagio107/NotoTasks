import React from 'react';
import { Box, type BoxProps } from './Box';

export interface ColorBoxProps extends BoxProps {
  bgColor?: string;
  textColor?: string;
  borderColor?: string;
  customStyle?: React.CSSProperties;
}

export const ColorBox = React.forwardRef<HTMLDivElement, ColorBoxProps>(
  ({ bgColor, textColor, borderColor, customStyle, style, ...props }, ref) => {
      const combinedStyle: React.CSSProperties & Record<string, unknown> = {
        ...style,
        ...(customStyle as React.CSSProperties),
      };

      if (bgColor) {
        combinedStyle['--colorbox-bg'] = bgColor;
        combinedStyle.backgroundColor = bgColor.startsWith('#') 
          ? 'color-mix(in srgb, var(--colorbox-bg) 70%, var(--foreground))' 
          : bgColor;
      }

      if (textColor) {
        combinedStyle['--colorbox-text'] = textColor;
        combinedStyle.color = textColor.startsWith('#') 
          ? 'color-mix(in srgb, var(--colorbox-text) 70%, var(--foreground))' 
          : textColor;
      }

      if (borderColor) {
        combinedStyle.borderColor = borderColor;
      }

        return (
            <Box ref={ref} style={combinedStyle} {...props} />
    );
  }
);
ColorBox.displayName = 'ColorBox';
