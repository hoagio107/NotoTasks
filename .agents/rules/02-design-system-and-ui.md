---
trigger: always_on
---

# Unified Design System & Strict Component UI Contract

UI in `apps/mobile` MUST be assembled strictly from standardized, reusable Design System bricks under `apps/mobile/src/components/ui/`. Ad-hoc UI authoring in screens or feature modals is prohibited.

## 1. Forbidden UI Patterns (Mechanically Blocked by ESLint)

Outside `apps/mobile/src/components/ui/**` (and provider setup in `App.tsx`):

1. **No Raw React Native Primitives** (`local-rules/forbid-native-rn-elements`):
   - NEVER import or render raw `View`, `Text`, `TextInput`, `TouchableOpacity`, `Pressable`, `TouchableHighlight`, `TouchableWithoutFeedback`, `Switch`, `Modal`, `ScrollView`, `FlatList`, `SectionList`, `ActivityIndicator`, `Button`, `Image`, `SafeAreaView`, or `KeyboardAvoidingView`.
2. **No Inline Styles or `StyleSheet.create`** (`local-rules/forbid-explicit-css`):
   - `style={...}` and `StyleSheet.create(...)` are only allowed inside `src/components/ui/` primitives when animated or platform-required.
3. **No Hardcoded Colors or Undefined Tokens** (`local-rules/strict-tailwind-tokens`, `local-rules/forbid-hardcoded-color-prop`):
   - NEVER use Tailwind palette colors (`bg-blue-600`, `text-indigo-700`, `bg-white`, `text-black`, `border-red-500`, `text-emerald-600`, etc.) or undefined tokens (`text-md`, `text-display-sm`, `border-tertiary`).
   - NEVER pass raw color hex/rgb/named strings (`color="#18181b"`, `placeholderTextColor="#9ca3af"`) in JSX props outside `src/components/ui/` and `src/constants/theme.ts`.
   - Allowed Tailwind color tokens match `apps/mobile/tailwind.config.js`: `background`, `foreground`, `card`, `card-foreground`, `popover`, `popover-foreground`, `primary`, `primary-foreground`, `secondary`, `secondary-foreground`, `muted`, `muted-foreground`, `accent`, `accent-foreground`, `destructive`, `destructive-foreground`, `success`, `success-foreground`, `warning`, `warning-foreground`, `info`, `info-foreground`, `border`, `input`, `ring`.
   - Allowed Tailwind font sizes match `apps/mobile/tailwind.config.js`: `xs`, `sm`, `base`, `lg`, `xl`, `2xl`, `3xl`, `4xl`.
4. **No Arbitrary Brackets or Ad-hoc Dimensions** (`local-rules/forbid-arbitrary-tailwind-values`, `local-rules/forbid-custom-hw-classes`):
   - NEVER write `w-[18px]`, `border-[1.5px]`, `bg-[#...]`, or scatter `w-10 h-10` / `h-14` across screens. Expose `size="xs" | "sm" | "md" | "lg"` props on UI components instead.
5. **No Ad-hoc Class Concatenation or Icons** (`local-rules/forbid-template-literal-classname`, `local-rules/forbid-ad-hoc-icon`):
   - Always use `cn(...)` instead of ``className={`... ${...}`}``.
   - Always render icons via `<AppIcon name="..." size="..." tone="..." />` instead of raw `lucide-react-native` imports in feature code.

## 2. Canonical `@/components/ui` Component Catalog

All screens and feature components compose from this unified brick API:

- **Layout & Structure**: `Screen` (SafeArea + scroll/fixed modes), `Stack`, `Row`, `Box`, `Surface`, `Card`, `Divider`, `SectionHeader`
- **Typography**: `AppText` (`variant`: `title | heading | subheading | body | caption | label`, `tone`: `default | muted | primary | destructive`)
- **Actions & Inputs**: `AppButton` (`variant`: `primary | secondary | outline | ghost | destructive`, `size`: `sm | md | lg`), `IconButton`, `Fab`, `AppInput`, `AppSwitch`, `Checkbox`, `Badge`, `Chip`
- **Overlays & Lists**: `BottomSheetModal`, `ConfirmDialog`, `PopoverMenu`, `ListItem`, `EmptyState`, `AppList`, `AppSectionList`, `AppSpinner`, `AppIcon`

## 3. UI Authoring Decision Rule

When building a new feature or screen:
1. Check `src/components/ui/index.ts` FIRST.
2. If an existing brick covers 80%+ of the requirement, add a clean semantic variant prop (`variant`, `size`, `tone`) inside `src/components/ui/` — NEVER copy-paste raw markup or create a parallel `CustomXxx` component.
3. Extract reusable domain patterns (`TaskRow`, `TimeBlockSection`, `OptionPickerSheet`, `DateCalendarGrid`) into shared feature components with typed props, zero duplicated branches, and <= 150 lines per component.

