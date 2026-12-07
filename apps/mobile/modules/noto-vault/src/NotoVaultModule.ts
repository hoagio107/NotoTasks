import { NativeModule, requireOptionalNativeModule } from 'expo';

export interface NativeVaultPickResult {
  uri: string;
  displayName: string;
}

export interface NativeImagePickResult {
  uri: string;
  name: string;
}

export interface NativeVaultEntryStat {
  name: string;
  relPath: string;
  isDir: boolean;
  mtimeMs: number;
  size: number;
}

declare class NotoVaultNativeModule extends NativeModule {
  getAppPackageName(): string;
  getDefaultVaultPath(): string;
  pickVaultDirectory(): Promise<NativeVaultPickResult | null>;
  pickImageAttachment(): Promise<NativeImagePickResult | null>;
  ensureStructure(rootUri: string): Promise<void>;
  readText(rootUri: string, relPath: string): Promise<string | null>;
  writeText(rootUri: string, relPath: string, content: string): Promise<void>;
  deleteEntry(rootUri: string, relPath: string): Promise<void>;
  createDir(rootUri: string, relPath: string): Promise<void>;
  moveEntry(rootUri: string, fromRelPath: string, toRelPath: string): Promise<void>;
  listWorkspaceEntries(rootUri: string): Promise<NativeVaultEntryStat[]>;
  importAttachment(rootUri: string, sourceUri: string, suggestedName: string): Promise<string | null>;
  resolveAttachmentUri(rootUri: string, relPath: string): Promise<string | null>;
}

export default requireOptionalNativeModule<NotoVaultNativeModule>('NotoVault');
