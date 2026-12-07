import { createRequire } from 'node:module';
import js from '@eslint/js';
import tseslint from 'typescript-eslint';
import reactPlugin from 'eslint-plugin-react';
import reactHooks from 'eslint-plugin-react-hooks';
import sonarjs from 'eslint-plugin-sonarjs';
import globals from 'globals';

const require = createRequire(import.meta.url);
const localRules = require('./eslint-local-rules.cjs');

export default [
  {
    ignores: [
      '**/node_modules/**',
      '**/.expo/**',
      '**/.tmp-export/**',
      '**/dist/**',
      '**/dist-gas/**',
      '**/build/**',
      '**/target/**',
      '**/android/**',
      '**/ios/**',
      '**/*.d.ts',
      '**/*.config.js',
      '**/*.config.cjs',
      '**/*.config.ts',
      '**/.eslintrc.*',
      'eslint.config.js',
      'eslint-local-rules.cjs',
      // Third-party vendored packages & Legacy Tauri Desktop
      'vendor/**',
      'legacy/**',
      'apps/mobile/scripts/**',
      'apps/gas-web/gas/**',
    ],
  },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  {
    files: [
      'packages/core/**/*.{ts,tsx,js,mjs}',
      'packages/tasks/**/*.{ts,tsx,js,mjs}',
      'packages/notes/**/*.{ts,tsx,js,mjs}',
      'packages/editor/**/*.{ts,tsx}',
      'apps/mobile/**/*.{ts,tsx}',
      'apps/gas-web/src/**/*.{ts,tsx}',
    ],
    languageOptions: {
      ecmaVersion: 2022,
      sourceType: 'module',
      globals: {
        ...globals.es2022,
        ...globals.node,
      },
    },
    plugins: {
      sonarjs,
      'local-rules': {
        rules: localRules,
      },
    },
    rules: {
      // Transparency & Strict TypeScript
      '@typescript-eslint/no-explicit-any': 'error',
      '@typescript-eslint/no-non-null-assertion': 'warn',
      '@typescript-eslint/consistent-type-imports': ['error', { prefer: 'type-imports' }],
      '@typescript-eslint/no-unused-vars': [
        'error',
        { argsIgnorePattern: '^_', varsIgnorePattern: '^_', caughtErrorsIgnorePattern: '^_' },
      ],
      'no-console': ['warn', { allow: ['warn', 'error'] }],

      // Maintainability & Zero Duplication
      'max-lines': ['warn', { max: 300, skipBlankLines: true, skipComments: true }],
      complexity: ['warn', { max: 15 }],
      'sonarjs/cognitive-complexity': ['warn', 15],
      'sonarjs/no-duplicate-string': ['warn', { threshold: 4 }],
      'sonarjs/no-identical-functions': 'error',
      'sonarjs/no-identical-expressions': 'error',
      'sonarjs/no-identical-conditions': 'error',
      'sonarjs/no-duplicated-branches': 'error',
      'sonarjs/no-all-duplicated-branches': 'error',
      'sonarjs/no-redundant-boolean': 'warn',
      'sonarjs/no-redundant-jump': 'warn',

      // Universal Single-Source-of-Truth & Transparency Local Rules
      'local-rules/forbid-ad-hoc-id-generation': 'error',
      'local-rules/forbid-empty-catch': 'error',
      'local-rules/require-eslint-disable-description': 'error',
      'local-rules/forbid-ad-hoc-date-normalization': 'warn',
      'local-rules/forbid-deep-relative-imports': 'warn',
      'local-rules/forbid-magic-timeout': 'warn',
      'local-rules/enforce-boolean-naming': 'warn',
      'local-rules/forbid-contextless-todo': 'warn',
    },
  },
  // Pure Domain & Core Layer Isolation (Zero React Native / Expo / UI coupling)
  {
    files: [
      'packages/core/**/*.{ts,tsx}',
      'packages/tasks/**/*.{ts,tsx}',
      'packages/notes/**/*.{ts,tsx}',
    ],
    rules: {
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            {
              group: [
                'react',
                'react-native',
                'react-native/*',
                'expo',
                'expo-*',
                'nativewind',
                'lucide-react-native',
                '@react-native-async-storage/*',
              ],
              message:
                'Packages (@notoplus/core, @notoplus/tasks) must stay framework/platform-agnostic. Inject platform capabilities via interfaces (e.g. IStorageAdapter).',
            },
          ],
        },
      ],
    },
  },
  // Mobile App Presentation, Separation & Design System Enforcement
  {
    files: ['apps/mobile/**/*.{ts,tsx}'],
    languageOptions: {
      parserOptions: {
        ecmaFeatures: { jsx: true },
      },
      globals: {
        ...globals.browser,
        __DEV__: 'readonly',
      },
    },
    plugins: {
      react: reactPlugin,
      'react-hooks': reactHooks,
    },
    settings: {
      react: { version: 'detect' },
    },
    rules: {
      'react/jsx-no-useless-fragment': 'warn',
      'react/no-array-index-key': 'warn',
      'react-hooks/rules-of-hooks': 'error',
      'react-hooks/exhaustive-deps': 'warn',

      // Strict Layer Separation & Store Discipline
      'local-rules/forbid-cross-screen-import': 'error',
      'local-rules/forbid-ui-store-coupling': 'error',
      'local-rules/forbid-platform-api-outside-adapters': 'error',
      'local-rules/forbid-unscoped-store-subscription': 'error',

      // Unified UI Brick & Design Token Integrity
      'local-rules/forbid-native-rn-elements': 'error',
      'local-rules/forbid-explicit-css': 'error',
      'local-rules/strict-tailwind-tokens': 'error',
      'local-rules/forbid-arbitrary-tailwind-values': 'error',
      'local-rules/forbid-custom-hw-classes': 'error',
      'local-rules/forbid-hardcoded-color-prop': 'error',
      'local-rules/forbid-template-literal-classname': 'warn',
      'local-rules/forbid-ad-hoc-icon': 'warn',

      // AI-Codegen Readability & i18n Consistency
      'local-rules/max-component-lines': 'warn',
      'local-rules/require-i18n-strings': 'warn',
    },
  },
  // Editor Package & GAS Web App React + Store Discipline
  {
    files: [
      'packages/editor/**/*.{ts,tsx}',
      'apps/gas-web/src/**/*.{ts,tsx}',
    ],
    languageOptions: {
      parserOptions: {
        ecmaFeatures: { jsx: true },
      },
      globals: {
        ...globals.browser,
      },
    },
    plugins: {
      react: reactPlugin,
      'react-hooks': reactHooks,
    },
    settings: {
      react: { version: 'detect' },
    },
    rules: {
      'react-hooks/rules-of-hooks': 'error',
      'react-hooks/exhaustive-deps': 'warn',
      'local-rules/forbid-unscoped-store-subscription': 'error',
    },
  },
  // Test scripts: allow console output and mock helpers
  {
    files: ['**/test-*.{ts,js,mjs}', '**/*.test.{ts,tsx}', '**/*.spec.{ts,tsx}'],
    rules: {
      'no-console': 'off',
      'max-lines': 'off',
      'sonarjs/no-duplicate-string': 'off',
      '@typescript-eslint/no-explicit-any': 'warn',
    },
  },
];
