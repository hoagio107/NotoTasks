/* eslint-disable */
const fs = require('fs');
const path = require('path');

function replaceInFile(filePath, replacements) {
    const fullPath = path.resolve(__dirname, '../../src', filePath);
    if (!fs.existsSync(fullPath)) return;
    let content = fs.readFileSync(fullPath, 'utf8');
    for (const [search, replace] of replacements) {
        content = content.split(search).join(replace);
    }
    fs.writeFileSync(fullPath, content);
}

replaceInFile('components/settings/asset-library/AssetLibraryGrid.tsx', [
    ['loading="lazy"', ''],
    ['(file: unknown)', '(file: any)'],
    ['(file as unknown', '(file as any']
]);

replaceInFile('components/settings/asset-library/useAssetLibraryState.ts', [
    ['(f: unknown)', '(f: any)']
]);

replaceInFile('components/settings/CustomStyleModal.tsx', [
    ['updateForm({ type: e })', 'updateForm({ type: e || undefined })']
]);

replaceInFile('components/settings/CustomStyleParagraphFormat.tsx', [
    ['updateForm({ textAlign: val })', 'updateForm({ textAlign: val || undefined })'],
    ['updateForm({ heading: val })', 'updateForm({ heading: val || undefined })'],
    ['updateForm({ listStyle: val })', 'updateForm({ listStyle: val || undefined })']
]);

replaceInFile('components/settings/CustomStyleTextFormat.tsx', [
    ['updateForm({ fontFamily: val })', 'updateForm({ fontFamily: val || undefined })'],
    ['updateForm({ fontWeight: val })', 'updateForm({ fontWeight: val || undefined })'],
    ['updateForm({ textTransform: val })', 'updateForm({ textTransform: val || undefined })']
]);

replaceInFile('components/settings/FontManagerModal.tsx', [
    ['onFontLoaded(file as unknown as File)', 'onFontLoaded(file as any as File)'],
    ['(font: unknown)', '(font: any)']
]);

replaceInFile('components/settings/SettingsAppearanceTab.tsx', [
    ['onValueChange={(val) => handleThemeChange', 'onValueChange={(val: any) => handleThemeChange'],
    ['onValueChange={(val) => updateSettings', 'onValueChange={(val: any) => updateSettings'],
    ['onValueChange={handleThemeChange}', 'onValueChange={(val: any) => handleThemeChange(val)}']
]);

replaceInFile('components/settings/SettingsGeneralTab.tsx', [
    ['onValueChange={(val) => updateSettings', 'onValueChange={(val: any) => updateSettings']
]);

replaceInFile('components/sidebar/FolderTreeContextMenu.tsx', [
    ['// @ts-expect-error', '']
]);
