// @ts-check
'use strict';

/**
 * Normalize file paths for cross-platform (Windows/POSIX) matching.
 * @param {import('eslint').Rule.RuleContext} context
 * @returns {string}
 */
function getNormalizedPath(context) {
  const raw = context.filename ?? context.getFilename();
  return raw.replace(/\\/g, '/');
}

function getSourceCode(context) {
  return context.sourceCode ?? context.getSourceCode();
}

function isInMobileApp(filePath) {
  return filePath.includes('/apps/mobile/');
}

function isInUiPrimitives(filePath) {
  return filePath.includes('/apps/mobile/src/components/ui/');
}

function isInScreens(filePath) {
  return filePath.includes('/apps/mobile/src/screens/');
}

function isInAdaptersOrServices(filePath) {
  return (
    filePath.includes('/apps/mobile/src/api/') ||
    filePath.includes('/apps/mobile/src/services/') ||
    filePath.includes('/apps/mobile/src/adapters/') ||
    filePath.includes('/apps/mobile/modules/')
  );
}

function isTestFile(filePath) {
  return /\.(test|spec)\.[jt]sx?$/.test(filePath) || /\/test-/.test(filePath);
}

/**
 * Extract static string literals inside JSX className attribute.
 */
function extractStringLiterals(node) {
  const results = [];
  if (!node) return results;

  if (node.type === 'Literal' && typeof node.value === 'string') {
    results.push({ node, value: node.value });
  } else if (node.type === 'JSXExpressionContainer') {
    return extractStringLiterals(node.expression);
  } else if (node.type === 'TemplateLiteral') {
    for (const q of node.quasis) {
      if (q.value && q.value.raw) {
        results.push({ node: q, value: q.value.raw });
      }
    }
  } else if (node.type === 'ConditionalExpression') {
    results.push(...extractStringLiterals(node.consequent));
    results.push(...extractStringLiterals(node.alternate));
  } else if (node.type === 'LogicalExpression') {
    results.push(...extractStringLiterals(node.right));
  } else if (node.type === 'CallExpression') {
    for (const arg of node.arguments) {
      results.push(...extractStringLiterals(arg));
    }
  } else if (node.type === 'ArrayExpression') {
    for (const el of node.elements) {
      results.push(...extractStringLiterals(el));
    }
  }
  return results;
}

const RAW_RN_UI_ELEMENTS = new Set([
  'View',
  'Text',
  'TextInput',
  'TouchableOpacity',
  'TouchableHighlight',
  'TouchableWithoutFeedback',
  'Pressable',
  'Switch',
  'Modal',
  'ScrollView',
  'FlatList',
  'SectionList',
  'ActivityIndicator',
  'Button',
  'Image',
  'SafeAreaView',
  'KeyboardAvoidingView',
]);

const RN_ELEMENT_TO_UI_BRICK = {
  View: 'Box / Stack / Row / Surface / Card from @/components/ui',
  Text: 'AppText from @/components/ui',
  TextInput: 'AppInput from @/components/ui',
  TouchableOpacity: 'AppButton / IconButton / PressableRow from @/components/ui',
  TouchableHighlight: 'AppButton / PressableRow from @/components/ui',
  TouchableWithoutFeedback: 'PressableRow / OverlayBackdrop from @/components/ui',
  Pressable: 'AppButton / IconButton / PressableRow from @/components/ui',
  Switch: 'AppSwitch from @/components/ui',
  Modal: 'BottomSheetModal / Dialog from @/components/ui',
  ScrollView: 'Screen / ScrollArea from @/components/ui',
  FlatList: 'AppList from @/components/ui',
  SectionList: 'AppSectionList from @/components/ui',
  ActivityIndicator: 'AppSpinner from @/components/ui',
  Button: 'AppButton from @/components/ui',
  Image: 'AppImage from @/components/ui',
  SafeAreaView: 'Screen from @/components/ui',
  KeyboardAvoidingView: 'Screen / BottomSheetModal from @/components/ui',
};

// Semantic colors matching apps/mobile/tailwind.config.js
const SEMANTIC_COLORS = new Set([
  'background',
  'foreground',
  'card',
  'card-foreground',
  'popover',
  'popover-foreground',
  'primary',
  'primary-foreground',
  'secondary',
  'secondary-foreground',
  'muted',
  'muted-foreground',
  'accent',
  'accent-foreground',
  'destructive',
  'destructive-foreground',
  'success',
  'success-foreground',
  'warning',
  'warning-foreground',
  'info',
  'info-foreground',
  'border',
  'input',
  'ring',
  'transparent',
  'current',
  'inherit',
]);

// Font sizes defined in apps/mobile/tailwind.config.js
const ALLOWED_FONT_SIZES = new Set(['xs', 'sm', 'base', 'lg', 'xl', '2xl', '3xl', '4xl']);
const ALLOWED_TEXT_ALIGN_OR_MISC = new Set([
  'left',
  'center',
  'right',
  'justify',
  'wrap',
  'nowrap',
  'balance',
  'pretty',
  'ellipsis',
  'clip',
]);

const HARDCODED_PALETTES = new Set([
  'white',
  'black',
  'slate',
  'gray',
  'zinc',
  'neutral',
  'stone',
  'red',
  'orange',
  'amber',
  'yellow',
  'lime',
  'green',
  'emerald',
  'teal',
  'cyan',
  'sky',
  'blue',
  'indigo',
  'violet',
  'purple',
  'fuchsia',
  'pink',
  'rose',
  'tertiary',
]);

function stripStateModifiers(token) {
  const parts = token.split(':');
  return parts[parts.length - 1];
}

function stripOpacity(colorToken) {
  const slashIdx = colorToken.indexOf('/');
  return slashIdx >= 0 ? colorToken.slice(0, slashIdx) : colorToken;
}

const FIXED_DIMENSION_REGEX = /^(?:w|h|size|min-w|min-h|max-w|max-h)-(.+)$/;
const ALLOWED_DIMENSION_SUFFIXES = new Set([
  'full',
  'auto',
  'screen',
  'px',
  '0',
  '0.5',
  '1/2',
  '1/3',
  '2/3',
  '1/4',
  '3/4',
  'fit',
  'min',
  'max',
]);

const PLATFORM_IMPORTS = new Set([
  '@react-native-async-storage/async-storage',
  '@react-native-google-signin/google-signin',
  'expo-notifications',
  'expo-file-system',
  'expo-sqlite',
  'expo-secure-store',
]);

const COLOR_PROP_NAMES = new Set([
  'color',
  'backgroundColor',
  'borderColor',
  'placeholderTextColor',
  'selectionColor',
  'tintColor',
  'thumbColor',
  'trackColor',
  'underlineColorAndroid',
]);

const HEX_OR_RGB_COLOR_REGEX = /^(#[0-9a-fA-F]{3,8}|rgba?\(|hsla?\()/;
const NAMED_AD_HOC_COLORS = new Set([
  'white',
  'black',
  'red',
  'blue',
  'green',
  'yellow',
  'orange',
  'purple',
  'pink',
  'gray',
  'grey',
]);

const NON_UI_ROOT_EXCLUSIONS = new Set(['App.tsx']);

function isInsideUiAllowedZone(filePath) {
  if (!isInMobileApp(filePath)) return true;
  if (isInUiPrimitives(filePath)) return true;
  if (isTestFile(filePath)) return true;
  const baseName = filePath.split('/').pop() || '';
  return NON_UI_ROOT_EXCLUSIONS.has(baseName);
}

/** @type {Record<string, import('eslint').Rule.RuleModule>} */
module.exports = {
  /**
   * 1. Ban raw React Native UI primitives outside src/components/ui/.
   */
  'forbid-native-rn-elements': {
    meta: {
      type: 'problem',
      docs: {
        description:
          'Enforce unified Design System UI bricks instead of raw react-native UI primitives in screens and feature components.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (isInsideUiAllowedZone(filePath)) return {};

      const rnImportedLocals = new Set();

      return {
        ImportDeclaration(node) {
          const src = node.source.value;
          if (src !== 'react-native' && src !== 'react-native-safe-area-context') return;
          for (const spec of node.specifiers) {
            if (spec.type === 'ImportSpecifier') {
              const importedName = spec.imported.name;
              if (RAW_RN_UI_ELEMENTS.has(importedName)) {
                rnImportedLocals.add(spec.local.name);
                context.report({
                  node: spec,
                  message: `Do not import raw <${importedName}> outside src/components/ui/. Use ${RN_ELEMENT_TO_UI_BRICK[importedName] || 'a shared UI component'}.`,
                });
              }
            }
          }
        },
        JSXOpeningElement(node) {
          if (node.name.type === 'JSXIdentifier' && RAW_RN_UI_ELEMENTS.has(node.name.name)) {
            if (!rnImportedLocals.has(node.name.name)) return;
            const name = node.name.name;
            context.report({
              node: node.name,
              message: `Raw <${name}> is forbidden outside src/components/ui/. Use ${RN_ELEMENT_TO_UI_BRICK[name]}.`,
            });
          }
        },
      };
    },
  },

  /**
   * 2. Ban inline style={{...}} and StyleSheet.create(...) outside src/components/ui/.
   */
  'forbid-explicit-css': {
    meta: {
      type: 'problem',
      docs: {
        description:
          'Disallow inline style objects and StyleSheet.create outside src/components/ui/ to keep styling unified via UI primitives & design tokens.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (!isInMobileApp(filePath) || isInUiPrimitives(filePath) || isTestFile(filePath)) {
        return {};
      }

      return {
        JSXAttribute(node) {
          if (node.name && node.name.name === 'style') {
            context.report({
              node,
              message:
                'Inline `style` prop is forbidden outside src/components/ui/. Move visual styling into a reusable @/components/ui component or semantic Tailwind token.',
            });
          }
        },
        CallExpression(node) {
          if (
            node.callee.type === 'MemberExpression' &&
            node.callee.object.type === 'Identifier' &&
            node.callee.object.name === 'StyleSheet' &&
            node.callee.property.type === 'Identifier' &&
            node.callee.property.name === 'create'
          ) {
            context.report({
              node,
              message:
                'StyleSheet.create is forbidden outside src/components/ui/. Define styles inside Design System primitives.',
            });
          }
        },
      };
    },
  },

  /**
   * 3. Enforce Tailwind semantic color & typography tokens from tailwind.config.js.
   */
  'strict-tailwind-tokens': {
    meta: {
      type: 'problem',
      docs: {
        description:
          'Disallow hardcoded color classes (indigo-*, blue-*, white, black, etc.) and undefined tokens (text-md, tertiary, display-sm) in className.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (!isInMobileApp(filePath) || isTestFile(filePath)) return {};

      return {
        JSXAttribute(node) {
          if (!node.name || node.name.name !== 'className' || !node.value) return;
          const entries = extractStringLiterals(node.value);

          for (const entry of entries) {
            const tokens = entry.value.trim().split(/\s+/).filter(Boolean);
            for (const rawToken of tokens) {
              const core = stripStateModifiers(rawToken);
              // Arbitrary values `[...]` are handled by `forbid-arbitrary-tailwind-values`
              if (core.includes('[') || core.includes(']')) continue;

              // Validate bg-*, border-*, ring-*, fill-*, stroke-*
              const colorPrefixMatch = core.match(/^(bg|border|ring|fill|stroke)-(.+)$/);
              if (colorPrefixMatch) {
                const prefix = colorPrefixMatch[1];
                const rest = stripOpacity(colorPrefixMatch[2]);
                const basePalette = rest.split('-')[0];

                if (HARDCODED_PALETTES.has(basePalette)) {
                  context.report({
                    node: entry.node,
                    message: `Hardcoded/undefined Tailwind color class "${rawToken}" is forbidden. Use semantic tokens from tailwind.config.js (e.g., ${prefix}-primary, ${prefix}-secondary, ${prefix}-muted, ${prefix}-destructive, ${prefix}-card, ${prefix}-border).`,
                  });
                }
                continue;
              }

              // Validate text-* (covers both color and fontSize)
              if (core.startsWith('text-')) {
                const rest = stripOpacity(core.slice(5));
                const basePalette = rest.split('-')[0];

                if (
                  ALLOWED_FONT_SIZES.has(rest) ||
                  ALLOWED_TEXT_ALIGN_OR_MISC.has(rest) ||
                  SEMANTIC_COLORS.has(rest)
                ) {
                  continue;
                }

                if (
                  HARDCODED_PALETTES.has(basePalette) ||
                  rest === 'md' ||
                  rest.startsWith('display-') ||
                  rest === 'tertiary'
                ) {
                  context.report({
                    node: entry.node,
                    message: `Invalid or hardcoded text utility "${rawToken}". Allowed sizes: xs|sm|base|lg|xl|2xl|3xl|4xl; allowed colors: foreground|muted-foreground|primary|primary-foreground|secondary-foreground|destructive|accent-foreground.`,
                  });
                }
              }
            }
          }
        },
      };
    },
  },

  /**
   * 4. Forbid arbitrary bracket values [...] in Tailwind className.
   */
  'forbid-arbitrary-tailwind-values': {
    meta: {
      type: 'problem',
      docs: {
        description: 'Disallow Tailwind arbitrary bracket classes such as w-[120px] or bg-[#fff].',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (!isInMobileApp(filePath) || isTestFile(filePath)) return {};

      return {
        JSXAttribute(node) {
          if (!node.name || node.name.name !== 'className' || !node.value) return;
          const entries = extractStringLiterals(node.value);
          for (const entry of entries) {
            const tokens = entry.value.trim().split(/\s+/).filter(Boolean);
            for (const token of tokens) {
              if (/\[[^\]]+\]/.test(token)) {
                context.report({
                  node: entry.node,
                  message: `Arbitrary Tailwind value "${token}" is forbidden. Add a semantic token to tailwind.config.js or encapsulate sizing in src/components/ui/.`,
                });
              }
            }
          }
        },
      };
    },
  },

  /**
   * 5. Forbid ad-hoc fixed width/height classes outside src/components/ui/.
   */
  'forbid-custom-hw-classes': {
    meta: {
      type: 'problem',
      docs: {
        description:
          'Disallow hardcoded w-<n>/h-<n>/size-<n>/min-h-<n> utilities outside src/components/ui/; expose size variants on UI components instead.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (isInsideUiAllowedZone(filePath)) return {};

      return {
        JSXAttribute(node) {
          if (!node.name || node.name.name !== 'className' || !node.value) return;
          const entries = extractStringLiterals(node.value);
          for (const entry of entries) {
            const tokens = entry.value.trim().split(/\s+/).filter(Boolean);
            for (const rawToken of tokens) {
              const core = stripStateModifiers(rawToken);
              if (core.includes('[')) continue;
              const match = core.match(FIXED_DIMENSION_REGEX);
              if (!match) continue;
              const suffix = match[1];
              if (!ALLOWED_DIMENSION_SUFFIXES.has(suffix)) {
                context.report({
                  node: entry.node,
                  message: `Fixed dimension utility "${rawToken}" should not be duplicated in feature screens/components. Encapsulate component sizes as variants in src/components/ui/.`,
                });
              }
            }
          }
        },
      };
    },
  },

  /**
   * 6. Forbid template literals or + concatenation in className.
   */
  'forbid-template-literal-classname': {
    meta: {
      type: 'suggestion',
      docs: {
        description: 'Disallow template literal interpolation in className; use cn() helper.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (!isInMobileApp(filePath) || isTestFile(filePath)) return {};

      function containsDynamicConcat(expr) {
        if (!expr) return false;
        if (expr.type === 'TemplateLiteral' && expr.expressions.length > 0) return true;
        if (expr.type === 'BinaryExpression' && expr.operator === '+') return true;
        return false;
      }

      return {
        JSXAttribute(node) {
          if (!node.name || node.name.name !== 'className' || !node.value) return;
          if (node.value.type === 'JSXExpressionContainer') {
            if (containsDynamicConcat(node.value.expression)) {
              context.report({
                node: node.value,
                message:
                  'Do not build className with template literals or string `+`. Use `cn(...)` or component variant props.',
              });
            }
          }
        },
      };
    },
  },

  /**
   * 7. Forbid direct lucide-react-native icon imports outside src/components/ui/.
   */
  'forbid-ad-hoc-icon': {
    meta: {
      type: 'suggestion',
      docs: {
        description:
          'Use centralized <AppIcon name="..." /> from @/components/ui instead of importing raw lucide-react-native icons across screens.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (isInsideUiAllowedZone(filePath)) return {};

      return {
        ImportDeclaration(node) {
          if (node.source.value === 'lucide-react-native') {
            context.report({
              node,
              message:
                'Direct import from `lucide-react-native` outside src/components/ui/ creates inconsistent icon sizes and colors. Use `<AppIcon />` or `src/components/ui/` icons instead.',
            });
          }
        },
      };
    },
  },

  /**
   * 8. Forbid hardcoded hex/rgb/named color props outside src/components/ui/ and theme constants.
   */
  'forbid-hardcoded-color-prop': {
    meta: {
      type: 'problem',
      docs: {
        description: 'Disallow hex/rgb/named color strings in JSX props outside theme & UI layer.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (
        !isInMobileApp(filePath) ||
        isInUiPrimitives(filePath) ||
        filePath.includes('/src/constants/theme') ||
        isTestFile(filePath)
      ) {
        return {};
      }

      return {
        JSXAttribute(node) {
          if (!node.name || !COLOR_PROP_NAMES.has(node.name.name) || !node.value) return;
          const entries = extractStringLiterals(node.value);
          for (const entry of entries) {
            const v = entry.value.trim().toLowerCase();
            if (HEX_OR_RGB_COLOR_REGEX.test(v) || NAMED_AD_HOC_COLORS.has(v)) {
              context.report({
                node: entry.node,
                message: `Hardcoded color "${entry.value}" in prop \`${node.name.name}\` is forbidden. Use theme tokens or @/components/ui tone props.`,
              });
            }
          }
        },
      };
    },
  },

  /**
   * 9. Enforce screen isolation: screens cannot import other screens.
   */
  'forbid-cross-screen-import': {
    meta: {
      type: 'problem',
      docs: {
        description: 'Screens must be independent entry points and never import from each other.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (!isInMobileApp(filePath)) return {};

      return {
        ImportDeclaration(node) {
          const src = String(node.source.value || '');
          // App.tsx may import screens; feature components and other screens may not.
          const isRootApp = filePath.endsWith('/apps/mobile/App.tsx');
          if (isRootApp) return;

          if (/screens\/.+Screen/.test(src) || (isInScreens(filePath) && /^\.\//.test(src))) {
            context.report({
              node,
              message: `Cross-screen import "${src}" violates screen isolation. Extract shared UI into src/components/ or logic into src/hooks/.`,
            });
          }
        },
      };
    },
  },

  /**
   * 10. UI primitives in src/components/ui/ must remain pure (no store/service/api imports).
   */
  'forbid-ui-store-coupling': {
    meta: {
      type: 'problem',
      docs: {
        description: 'UI bricks in src/components/ui/ must stay pure presentational and never import stores, services, or API adapters.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (!isInUiPrimitives(filePath)) return {};

      return {
        ImportDeclaration(node) {
          const src = String(node.source.value || '');
          if (
            src === '@notoplus/tasks' ||
            src === '@notoplus/core' ||
            src === 'zustand' ||
            /\/(stores|services|api|adapters)\//.test(src)
          ) {
            context.report({
              node,
              message: `UI primitive cannot depend on store/service/api "${src}". Pass data and callbacks via props.`,
            });
          }
        },
      };
    },
  },

  /**
   * 11. Platform & SDK APIs (AsyncStorage, GoogleSignin, NativeModules, fetch) belong strictly in adapters/services.
   */
  'forbid-platform-api-outside-adapters': {
    meta: {
      type: 'problem',
      docs: {
        description:
          'Restrict AsyncStorage, GoogleSignin, NativeModules, and raw fetch calls to src/api/, src/services/, src/adapters/, or modules/.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (
        !isInMobileApp(filePath) ||
        isInAdaptersOrServices(filePath) ||
        isTestFile(filePath)
      ) {
        return {};
      }

      return {
        ImportDeclaration(node) {
          const src = String(node.source.value || '');
          if (PLATFORM_IMPORTS.has(src)) {
            context.report({
              node,
              message: `Platform SDK "${src}" must not be imported here. Wrap it inside src/api/ or src/services/.`,
            });
          }
          if (src === 'react-native') {
            for (const spec of node.specifiers) {
              if (
                spec.type === 'ImportSpecifier' &&
                (spec.imported.name === 'NativeModules' || spec.imported.name === 'Linking')
              ) {
                context.report({
                  node: spec,
                  message: `React Native platform bridge \`${spec.imported.name}\` belongs in src/api/ or src/services/.`,
                });
              }
            }
          }
        },
        CallExpression(node) {
          if (node.callee.type === 'Identifier' && node.callee.name === 'fetch') {
            context.report({
              node,
              message: 'Direct `fetch()` is forbidden in UI/hooks. Place network requests in src/services/ or packages/core.',
            });
          }
        },
      };
    },
  },

  /**
   * 12. Prevent full-store Zustand subscriptions (`useTasksStore()` without selector).
   */
  'forbid-unscoped-store-subscription': {
    meta: {
      type: 'problem',
      docs: {
        description:
          'Disallow calling Zustand store hooks with 0 arguments; pass a granular selector to prevent whole-tree re-renders.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (isTestFile(filePath)) return {};

      return {
        CallExpression(node) {
          if (
            node.callee.type === 'Identifier' &&
            /^use[A-Z]\w*Store$/.test(node.callee.name) &&
            node.arguments.length === 0
          ) {
            context.report({
              node,
              message: `Calling \`${node.callee.name}()\` without a selector subscribes the component to ALL store state changes. Pass a selector: \`${node.callee.name}(s => s.field)\` or use \`useShallow\`.`,
            });
          }
        },
      };
    },
  },

  /**
   * 13. Ban ad-hoc ID generation outside canonical idUtils.
   */
  'forbid-ad-hoc-id-generation': {
    meta: {
      type: 'problem',
      docs: {
        description: 'Use canonical generateId() instead of ad-hoc Date.now()/Math.random() ID strings.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (filePath.endsWith('/idUtils.ts') || isTestFile(filePath)) return {};

      const sc = getSourceCode(context);
      return {
        CallExpression(node) {
          // Catch Math.random().toString(...) regardless of chained .slice/.substr
          if (
            node.callee.type === 'MemberExpression' &&
            node.callee.property.type === 'Identifier' &&
            node.callee.property.name === 'toString' &&
            node.callee.object.type === 'CallExpression' &&
            node.callee.object.callee.type === 'MemberExpression' &&
            node.callee.object.callee.object.type === 'Identifier' &&
            node.callee.object.callee.object.name === 'Math' &&
            node.callee.object.callee.property.type === 'Identifier' &&
            node.callee.object.callee.property.name === 'random'
          ) {
            context.report({
              node,
              message:
                'Ad-hoc `Math.random().toString(...)` ID generation is forbidden. Import `generateId` from `@notoplus/core` (or `@notoplus/tasks`).',
            });
          }
        },
        Property(node) {
          if (
            node.key.type === 'Identifier' &&
            /^(id|.*Id)$/.test(node.key.name) &&
            node.value
          ) {
            const text = sc.getText(node.value);
            if (text.includes('Date.now()') && (text.includes('toString') || text.includes('`'))) {
              context.report({
                node: node.value,
                message:
                  'Ad-hoc `Date.now()` ID generation is forbidden. Use canonical `generateId()`.',
              });
            }
          }
        },
        VariableDeclarator(node) {
          if (
            node.id.type === 'Identifier' &&
            /(^id$|Id$)/.test(node.id.name) &&
            node.init
          ) {
            const text = sc.getText(node.init);
            if (text.includes('Date.now()') && (text.includes('toString') || text.includes('`'))) {
              context.report({
                node,
                message:
                  'Ad-hoc timestamp ID generation is forbidden. Use canonical `generateId()`.',
              });
            }
          }
        },
      };
    },
  },

  /**
   * 14. Ban duplicated `.setHours(0, 0, 0, 0)` startOfDay logic outside canonical dateUtils.
   */
  'forbid-ad-hoc-date-normalization': {
    meta: {
      type: 'suggestion',
      docs: {
        description:
          'Disallow scattered `.setHours(0, 0, 0, 0)` normalization outside canonical dateUtils; prevents timezone/duplication drift.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (filePath.includes('/dateUtils.ts') || isTestFile(filePath)) return {};

      return {
        CallExpression(node) {
          if (
            node.callee.type === 'MemberExpression' &&
            node.callee.property.type === 'Identifier' &&
            node.callee.property.name === 'setHours' &&
            node.arguments.length >= 3 &&
            node.arguments.slice(0, 4).every((a) => a.type === 'Literal' && a.value === 0)
          ) {
            context.report({
              node,
              message:
                'Repeated `.setHours(0, 0, 0, 0)` logic causes drift across screens/stores. Use a canonical `startOfDay(...)` helper in `dateUtils.ts`.',
            });
          }
        },
      };
    },
  },

  /**
   * 15. Disallow deep relative imports climbing >= 2 parent directories (`../../`).
   */
  'forbid-deep-relative-imports': {
    meta: {
      type: 'suggestion',
      docs: {
        description: 'Disallow fragile deep relative imports (`../../...`); use `@/*` alias or barrel exports.',
      },
      schema: [],
    },
    create(context) {
      return {
        ImportDeclaration(node) {
          const src = String(node.source.value || '');
          if (src.startsWith('../../')) {
            context.report({
              node,
              message: `Deep relative import "${src}" is fragile. Configure/use \`@/*\` path aliases or shallow module barrels.`,
            });
          }
        },
      };
    },
  },

  /**
   * 16. Cap React component/hook function size to <= 150 lines.
   */
  'max-component-lines': {
    meta: {
      type: 'suggestion',
      docs: {
        description: 'Keep React components and hooks focused (<= 150 lines). Split large screens/modals into subcomponents.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (!isInMobileApp(filePath) || isTestFile(filePath)) return {};
      const MAX_LINES = 150;

      function checkFn(node, name) {
        if (!name || !/^(?:[A-Z]|use[A-Z])/.test(name)) return;
        const lines = node.loc.end.line - node.loc.start.line + 1;
        if (lines > MAX_LINES) {
          context.report({
            node,
            message: `Component/hook \`${name}\` spans ${lines} lines (max ${MAX_LINES}). Extract subcomponents or custom hooks.`,
          });
        }
      }

      return {
        FunctionDeclaration(node) {
          if (node.id) checkFn(node, node.id.name);
        },
        VariableDeclarator(node) {
          if (
            node.id.type === 'Identifier' &&
            node.init &&
            (node.init.type === 'ArrowFunctionExpression' || node.init.type === 'FunctionExpression')
          ) {
            checkFn(node.init, node.id.name);
          }
        },
      };
    },
  },

  /**
   * 17. Forbid silent/empty catch blocks (even with commented-out console logs).
   */
  'forbid-empty-catch': {
    meta: {
      type: 'problem',
      docs: {
        description: 'Do not swallow errors silently in catch blocks; handle, rethrow, or surface error state.',
      },
      schema: [],
    },
    create(context) {
      return {
        CatchClause(node) {
          const bodyStatements = node.body.body;
          if (!bodyStatements || bodyStatements.length === 0) {
            context.report({
              node,
              message:
                'Empty/commented-out catch block silently drops errors. Handle, rethrow, or report via error state/logger.',
            });
          }
        },
      };
    },
  },

  /**
   * 18. Enforce semantic naming on local boolean variables/states.
   */
  'enforce-boolean-naming': {
    meta: {
      type: 'suggestion',
      docs: {
        description: 'Boolean variables and flags should start with is/has/can/should/show/enable/allow/disable.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (isTestFile(filePath)) return {};
      const PREFIX_REGEX = /^(is|has|can|should|show|enable|allow|disable|did|will|use)[A-Z_]/;

      return {
        VariableDeclarator(node) {
          if (node.id.type !== 'Identifier') return;
          const isExplicitBoolType =
            node.id.typeAnnotation &&
            node.id.typeAnnotation.typeAnnotation &&
            node.id.typeAnnotation.typeAnnotation.type === 'TSBooleanKeyword';
          const isBoolLiteralInit = node.init && node.init.type === 'Literal' && typeof node.init.value === 'boolean';

          if ((isExplicitBoolType || isBoolLiteralInit) && !PREFIX_REGEX.test(node.id.name)) {
            context.report({
              node: node.id,
              message: `Boolean identifier \`${node.id.name}\` should start with \`is\`, \`has\`, \`can\`, \`should\`, \`show\`, or \`enable\`.`,
            });
          }
        },
      };
    },
  },

  /**
   * 19. Disallow magic numeric timeouts directly inside setTimeout/setInterval.
   */
  'forbid-magic-timeout': {
    meta: {
      type: 'suggestion',
      docs: {
        description: 'Use named *_MS constants instead of magic numeric literals in setTimeout/setInterval.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (isTestFile(filePath)) return {};

      return {
        CallExpression(node) {
          if (
            node.callee.type === 'Identifier' &&
            (node.callee.name === 'setTimeout' || node.callee.name === 'setInterval') &&
            node.arguments.length >= 2 &&
            node.arguments[1].type === 'Literal' &&
            typeof node.arguments[1].value === 'number' &&
            node.arguments[1].value > 0
          ) {
            context.report({
              node: node.arguments[1],
              message: `Magic timeout \`${node.arguments[1].value}ms\` should be extracted to a named constant (e.g. \`SYNC_DEBOUNCE_MS\`).`,
            });
          }
        },
      };
    },
  },

  /**
   * 20. Prevent suppressing local architecture/UI rules and require `-- reason` on any eslint-disable.
   */
  'require-eslint-disable-description': {
    meta: {
      type: 'problem',
      docs: {
        description:
          'Never suppress local-rules/*, and include an explanatory `-- reason` for any eslint-disable comment.',
      },
      schema: [],
    },
    create(context) {
      const sc = getSourceCode(context);
      return {
        Program() {
          for (const comment of sc.getAllComments()) {
            const text = comment.value.trim();
            if (!text.startsWith('eslint-disable')) continue;
            if (text.includes('local-rules/')) {
              context.report({
                loc: comment.loc,
                message: 'Suppressing `local-rules/*` architecture/UI rules is forbidden. Fix the underlying design violation instead.',
              });
              continue;
            }
            if (!/\s--\s+\S+/.test(text)) {
              context.report({
                loc: comment.loc,
                message: 'Every `eslint-disable` directive must include an explanation after `--` (e.g. `// eslint-disable-next-line rule -- why`).',
              });
            }
          }
        },
      };
    },
  },

  /**
   * 21. Require scope/owner on TODO/FIXME comments so tech debt stays transparent.
   */
  'forbid-contextless-todo': {
    meta: {
      type: 'suggestion',
      docs: {
        description: 'Require context/scope in TODO/FIXME comments: `TODO(scope): explanation`.',
      },
      schema: [],
    },
    create(context) {
      const sc = getSourceCode(context);
      return {
        Program() {
          for (const comment of sc.getAllComments()) {
            const match = comment.value.match(/\b(TODO|FIXME|HACK|XXX)\b(.*)/i);
            if (!match) continue;
            if (!/^(TODO|FIXME|HACK|XXX)\([a-z0-9_-]+\):\s+\S+/i.test(comment.value.trim())) {
              context.report({
                loc: comment.loc,
                message: `Contextless ${match[1].toUpperCase()} comment. Format as \`${match[1].toUpperCase()}(scope): clear reason & next action\`.`,
              });
            }
          }
        },
      };
    },
  },

  /**
   * 22. Warn on hardcoded user-facing JSX strings to prevent mixed EN/VI text drift.
   */
  'require-i18n-strings': {
    meta: {
      type: 'suggestion',
      docs: {
        description:
          'Avoid scattered hardcoded English/Vietnamese UI copy in JSX; centralize labels in i18n/strings dictionary.',
      },
      schema: [],
    },
    create(context) {
      const filePath = getNormalizedPath(context);
      if (
        !isInMobileApp(filePath) ||
        isInUiPrimitives(filePath) ||
        filePath.includes('/src/constants/') ||
        filePath.includes('/src/i18n/') ||
        isTestFile(filePath)
      ) {
        return {};
      }

      const UI_TEXT_PROPS = new Set(['placeholder', 'title', 'label', 'emptyText']);

      return {
        JSXText(node) {
          const text = node.value.replace(/\s+/g, ' ').trim();
          // Ignore single punctuation/numbers/icons like "•" or "123"
          if (!text || !/[A-Za-zÀ-ỹ]{2,}/.test(text)) return;
          context.report({
            node,
            message: `Hardcoded UI copy "${text.slice(0, 32)}" mixes/fragments copy across screens. Move strings to a centralized dictionary (src/i18n/ or src/constants/strings.ts).`,
          });
        },
        JSXAttribute(node) {
          if (!node.name || !UI_TEXT_PROPS.has(node.name.name) || !node.value) return;
          if (node.value.type === 'Literal' && typeof node.value.value === 'string') {
            const text = node.value.value.trim();
            if (/[A-Za-zÀ-ỹ]{2,}/.test(text)) {
              context.report({
                node: node.value,
                message: `Hardcoded prop string \`${node.name.name}="${text.slice(0, 32)}"\`. Centralize copy in src/i18n/ or src/constants/strings.ts.`,
              });
            }
          }
        },
      };
    },
  },
};
