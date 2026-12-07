import type { VI_STRINGS } from './vi';

type WidenLiteral<T> = T extends string
  ? string
  : T extends (...args: infer A) => infer R
    ? (...args: A) => WidenLiteral<R>
    : T extends readonly (infer U)[]
      ? readonly WidenLiteral<U>[]
      : T extends object
        ? { readonly [K in keyof T]: WidenLiteral<T[K]> }
        : T;

export type AppStrings = WidenLiteral<typeof VI_STRINGS>;

export interface ILocaleStorageAdapter {
  getItem: (key: string) => Promise<string | null>;
  setItem: (key: string, value: string) => Promise<void>;
}
