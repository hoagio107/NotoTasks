import { Linking } from 'react-native';
import AsyncStorage from '@react-native-async-storage/async-storage';
import type {
  IVaultStorageAdapter,
  VaultEntryStat,
  VaultLocationInfo,
} from '@notoplus/notes';
import NotoVaultModule from '@modules/noto-vault/src/NotoVaultModule';

const VAULT_LOCATION_KEY = 'notoplus_mobile_vault_location_v1';
const FALLBACK_PREFIX = 'notoplus_vault_mem_';

interface SavedVaultPrefs {
  uri: string;
  displayName: string;
  isExternalSaf: boolean;
}

async function resolveActiveVault(): Promise<VaultLocationInfo> {
  const raw = await AsyncStorage.getItem(VAULT_LOCATION_KEY);
  if (raw) {
    try {
      const parsed = JSON.parse(raw) as SavedVaultPrefs;
      if (parsed.uri) return parsed;
    } catch (err) {
      console.warn('[vaultStorageAdapter] Invalid saved vault pref, resetting to default:', err);
    }
  }
  const defaultPath = NotoVaultModule?.getDefaultVaultPath() || 'internal://NotoVault';
  return {
    uri: defaultPath,
    displayName: 'NotoVault (Internal)',
    isExternalSaf: false,
  };
}

export async function openExternalUrl(url: string): Promise<void> {
  try {
    await Linking.openURL(url);
  } catch (err) {
    console.warn('[vaultStorageAdapter] Failed to open external URL:', err);
  }
}

export async function pickImageForVault(): Promise<{ uri: string; name: string } | null> {
  if (!NotoVaultModule) return null;
  try {
    return await NotoVaultModule.pickImageAttachment();
  } catch (err) {
    console.warn('[vaultStorageAdapter] pickImageAttachment failed:', err);
    return null;
  }
}

export const mobileVaultStorageAdapter: IVaultStorageAdapter = {
  getVaultInfo: () => resolveActiveVault(),

  async pickExternalVault(): Promise<VaultLocationInfo | null> {
    if (!NotoVaultModule) return null;
    const picked = await NotoVaultModule.pickVaultDirectory();
    if (!picked?.uri) return null;
    const info: VaultLocationInfo = {
      uri: picked.uri,
      displayName: picked.displayName || 'FolderSync Vault',
      isExternalSaf: picked.uri.startsWith('content://'),
    };
    await AsyncStorage.setItem(VAULT_LOCATION_KEY, JSON.stringify(info));
    return info;
  },

  async resetToInternalVault(): Promise<VaultLocationInfo> {
    await AsyncStorage.removeItem(VAULT_LOCATION_KEY);
    return resolveActiveVault();
  },

  async ensureStructure(): Promise<void> {
    if (!NotoVaultModule) return;
    const { uri } = await resolveActiveVault();
    await NotoVaultModule.ensureStructure(uri);
  },

  async readText(relPath: string): Promise<string | null> {
    if (!NotoVaultModule) {
      return AsyncStorage.getItem(`${FALLBACK_PREFIX}${relPath}`);
    }
    const { uri } = await resolveActiveVault();
    return NotoVaultModule.readText(uri, relPath);
  },

  async writeText(relPath: string, content: string): Promise<void> {
    if (!NotoVaultModule) {
      await AsyncStorage.setItem(`${FALLBACK_PREFIX}${relPath}`, content);
      return;
    }
    const { uri } = await resolveActiveVault();
    await NotoVaultModule.writeText(uri, relPath, content);
  },

  async deleteEntry(relPath: string, isDir: boolean): Promise<void> {
    if (!NotoVaultModule) {
      if (isDir) {
        const keys = await AsyncStorage.getAllKeys();
        const toRemove = keys.filter((k) => k.startsWith(`${FALLBACK_PREFIX}${relPath}/`));
        if (toRemove.length > 0) await AsyncStorage.multiRemove(toRemove);
      } else {
        await AsyncStorage.removeItem(`${FALLBACK_PREFIX}${relPath}`);
      }
      return;
    }
    const { uri } = await resolveActiveVault();
    await NotoVaultModule.deleteEntry(uri, relPath);
  },

  async createDir(relPath: string): Promise<void> {
    if (!NotoVaultModule) return;
    const { uri } = await resolveActiveVault();
    await NotoVaultModule.createDir(uri, relPath);
  },

  async moveEntry(fromRelPath: string, toRelPath: string): Promise<void> {
    if (!NotoVaultModule) {
      const content = await AsyncStorage.getItem(`${FALLBACK_PREFIX}${fromRelPath}`);
      if (content !== null) {
        await AsyncStorage.setItem(`${FALLBACK_PREFIX}${toRelPath}`, content);
        await AsyncStorage.removeItem(`${FALLBACK_PREFIX}${fromRelPath}`);
      }
      return;
    }
    const { uri } = await resolveActiveVault();
    await NotoVaultModule.moveEntry(uri, fromRelPath, toRelPath);
  },

  async listWorkspaceEntries(): Promise<VaultEntryStat[]> {
    if (!NotoVaultModule) {
      const keys = await AsyncStorage.getAllKeys();
      const wsPrefix = `${FALLBACK_PREFIX}Workspace/`;
      return keys
        .filter((k) => k.startsWith(wsPrefix))
        .map((k) => {
          const relPath = k.slice(wsPrefix.length);
          const name = relPath.split('/').pop() ?? relPath;
          return { name, relPath, isDir: false, mtimeMs: Date.now(), size: 0 };
        });
    }
    const { uri } = await resolveActiveVault();
    return NotoVaultModule.listWorkspaceEntries(uri);
  },

  async importAttachment(sourceUri: string, suggestedName: string): Promise<string | null> {
    if (!NotoVaultModule) return sourceUri;
    const { uri } = await resolveActiveVault();
    return NotoVaultModule.importAttachment(uri, sourceUri, suggestedName);
  },

  async resolveAttachmentUri(relPath: string): Promise<string | null> {
    if (!NotoVaultModule) return relPath;
    const { uri } = await resolveActiveVault();
    return NotoVaultModule.resolveAttachmentUri(uri, relPath);
  },
};
