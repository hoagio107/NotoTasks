import NotoVaultModule from '@modules/noto-vault/src/NotoVaultModule';

export type MobileAppFlavor = 'nototasks' | 'notoplus';

let cachedFlavor: MobileAppFlavor | null = null;

export function getMobileAppFlavor(): MobileAppFlavor {
  if (cachedFlavor) return cachedFlavor;
  const pkg = NotoVaultModule?.getAppPackageName() ?? '';
  cachedFlavor = pkg.endsWith('.notoplus') ? 'notoplus' : 'nototasks';
  return cachedFlavor;
}
