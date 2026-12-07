import { Appearance } from 'react-native';

export type SemanticTone =
  | 'default'
  | 'muted'
  | 'primary'
  | 'onPrimary'
  | 'destructive'
  | 'success'
  | 'warning'
  | 'info'
  | 'accent';

export interface ThemePalette {
  readonly background: string;
  readonly foreground: string;
  readonly card: string;
  readonly primary: string;
  readonly primaryForeground: string;
  readonly secondary: string;
  readonly muted: string;
  readonly mutedForeground: string;
  readonly border: string;
  readonly destructive: string;
  readonly success: string;
  readonly warning: string;
  readonly info: string;
  readonly accent: string;
}

export const LIGHT_THEME_COLORS: ThemePalette = {
  background: '#f5f6f8',
  foreground: '#171a24',
  card: '#ffffff',
  primary: '#4772fa',
  primaryForeground: '#ffffff',
  secondary: '#edeff3',
  muted: '#edeef2',
  mutedForeground: '#6b7280',
  border: '#e4e7ed',
  destructive: '#e5484d',
  success: '#2aa86b',
  warning: '#ee8f07',
  info: '#1d82f5',
  accent: '#2353eb',
};

export const DARK_THEME_COLORS: ThemePalette = {
  background: '#121317',
  foreground: '#eff1f5',
  card: '#1b1d24',
  primary: '#5b84ff',
  primaryForeground: '#ffffff',
  secondary: '#252833',
  muted: '#232630',
  mutedForeground: '#8f96a8',
  border: '#2c303d',
  destructive: '#ef5b5b',
  success: '#32ce84',
  warning: '#f9a825',
  info: '#4fa3ff',
  accent: '#8eabff',
};

export function isSystemDarkScheme(): boolean {
  return Appearance.getColorScheme() === 'dark';
}

export function getThemeColors(isDark = isSystemDarkScheme()): ThemePalette {
  return isDark ? DARK_THEME_COLORS : LIGHT_THEME_COLORS;
}

export function getToneHexColors(isDark = isSystemDarkScheme()): Record<SemanticTone, string> {
  const palette = getThemeColors(isDark);
  return {
    default: palette.foreground,
    muted: palette.mutedForeground,
    primary: palette.primary,
    onPrimary: palette.primaryForeground,
    destructive: palette.destructive,
    success: palette.success,
    warning: palette.warning,
    info: palette.info,
    accent: palette.accent,
  };
}

export const THEME_COLORS: ThemePalette = {
  get background() { return getThemeColors().background; },
  get foreground() { return getThemeColors().foreground; },
  get card() { return getThemeColors().card; },
  get primary() { return getThemeColors().primary; },
  get primaryForeground() { return getThemeColors().primaryForeground; },
  get secondary() { return getThemeColors().secondary; },
  get muted() { return getThemeColors().muted; },
  get mutedForeground() { return getThemeColors().mutedForeground; },
  get border() { return getThemeColors().border; },
  get destructive() { return getThemeColors().destructive; },
  get success() { return getThemeColors().success; },
  get warning() { return getThemeColors().warning; },
  get info() { return getThemeColors().info; },
  get accent() { return getThemeColors().accent; },
};

export const TONE_HEX_COLOR: Record<SemanticTone, string> = {
  get default() { return getToneHexColors().default; },
  get muted() { return getToneHexColors().muted; },
  get primary() { return getToneHexColors().primary; },
  get onPrimary() { return getToneHexColors().onPrimary; },
  get destructive() { return getToneHexColors().destructive; },
  get success() { return getToneHexColors().success; },
  get warning() { return getToneHexColors().warning; },
  get info() { return getToneHexColors().info; },
  get accent() { return getToneHexColors().accent; },
};

export const PRIORITY_URGENT_COLOR = '#9333ea';

export const COLOR_SWATCH_PALETTE = [
  '#3b82f6',
  '#6366f1',
  '#8b5cf6',
  '#ec4899',
  '#ef4444',
  '#f97316',
  '#f59e0b',
  '#10b981',
  '#14b8a6',
  '#06b6d4',
  '#84cc16',
  '#71717a',
] as const;

const NAMED_COLOR_HEX: Record<string, string> = {
  red: '#ef4444',
  orange: '#f97316',
  amber: '#f59e0b',
  yellow: '#eab308',
  lime: '#84cc16',
  green: '#22c55e',
  emerald: '#10b981',
  teal: '#14b8a6',
  cyan: '#06b6d4',
  sky: '#0ea5e9',
  blue: '#3b82f6',
  indigo: '#6366f1',
  violet: '#8b5cf6',
  purple: '#a855f7',
  fuchsia: '#d946ef',
  pink: '#ec4899',
  rose: '#f43f5e',
};

export function resolveProjectColor(colorClass?: string): string {
  if (!colorClass) return getThemeColors().info;
  if (colorClass.startsWith('#') || colorClass.startsWith('rgb')) return colorClass;
  const match = Object.keys(NAMED_COLOR_HEX).find((key) => colorClass.includes(key));
  return match ? NAMED_COLOR_HEX[match] : getThemeColors().info;
}
