import { execFileSync, spawn } from 'node:child_process';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const APP_ID = 'com.hoagio107.mobile';
const MAIN_ACTIVITY = `${APP_ID}/.MainActivity`;
const METRO_PORT = 8081;
const METRO_POLL_INTERVAL_MS = 500;
const METRO_READY_TIMEOUT_MS = 60000;
const ADB_REVERSE_HEARTBEAT_MS = 5000;

const mobileRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const androidDir = path.join(mobileRoot, 'android');
const requireFromMobile = createRequire(path.join(mobileRoot, 'package.json'));

function resolveAndroidSdk() {
  const candidates = [
    process.env.ANDROID_HOME,
    process.env.ANDROID_SDK_ROOT,
    path.join(process.env.LOCALAPPDATA ?? '', 'Android', 'Sdk'),
  ].filter(Boolean);

  for (const dir of candidates) {
    if (dir && fs.existsSync(dir)) return dir;
  }
  return null;
}

function resolveJdk17() {
  const bases = [
    'C:\\Program Files\\Microsoft',
    'C:\\Program Files\\Eclipse Adoptium',
    'C:\\Program Files\\Java',
  ];
  for (const base of bases) {
    if (!fs.existsSync(base)) continue;
    const match = fs
      .readdirSync(base)
      .find((entry) => entry.toLowerCase().includes('jdk-17'));
    if (match) return path.join(base, match);
  }
  return process.env.JAVA_HOME ?? null;
}

function prependEnvPath(envObj, dirs) {
  const validDirs = dirs.filter((d) => d && fs.existsSync(d));
  if (validDirs.length === 0) return;
  const pathKey = Object.keys(envObj).find((k) => k.toLowerCase() === 'path') ?? 'PATH';
  const current = envObj[pathKey] ?? '';
  envObj[pathKey] = [...validDirs, current].filter(Boolean).join(path.delimiter);
}

const sdkDir = resolveAndroidSdk();
const jdkDir = resolveJdk17();

const env = { ...process.env };
const extraPaths = [];
if (sdkDir) {
  env.ANDROID_HOME = sdkDir;
  env.ANDROID_SDK_ROOT = sdkDir;
  extraPaths.push(
    path.join(sdkDir, 'platform-tools'),
    path.join(sdkDir, 'emulator'),
    path.join(sdkDir, 'cmdline-tools', 'latest', 'bin'),
  );
}

if (jdkDir && fs.existsSync(jdkDir)) {
  env.JAVA_HOME = jdkDir;
  extraPaths.push(path.join(jdkDir, 'bin'));
}
prependEnvPath(env, extraPaths);

function getAdbPath() {
  if (!sdkDir) return null;
  const adbPath = path.join(
    sdkDir,
    'platform-tools',
    process.platform === 'win32' ? 'adb.exe' : 'adb',
  );
  return fs.existsSync(adbPath) ? adbPath : null;
}

const MUMU_DEFAULT_ENDPOINTS = ['127.0.0.1:16384', '127.0.0.1:7555'];
const ADB_CONNECT_TIMEOUT_MS = 2500;

function getConnectedSerials() {
  const adbPath = getAdbPath();
  if (!adbPath) return [];
  try {
    const out = execFileSync(adbPath, ['devices'], { env, encoding: 'utf8' });
    return out
      .split(/\r?\n/)
      .slice(1)
      .map((line) => line.trim())
      .filter((line) => line.length > 0 && /\bdevice$/.test(line))
      .map((line) => line.split(/\s+/)[0]);
  } catch (err) {
    console.warn('[NotoTasks Android] Failed to list ADB devices:', err);
    return [];
  }
}

function tryAutoConnectMuMu() {
  const adbPath = getAdbPath();
  if (!adbPath) return [];
  for (const endpoint of MUMU_DEFAULT_ENDPOINTS) {
    try {
      const out = execFileSync(adbPath, ['connect', endpoint], {
        env,
        encoding: 'utf8',
        timeout: ADB_CONNECT_TIMEOUT_MS,
        stdio: 'pipe',
      });
      if (out.includes('connected to') || out.includes('already connected')) {
        console.log(`[NotoTasks Android] Đã kết nối giả lập tại ${endpoint}`);
        break;
      }
    } catch {
      // Ignore unreachable MuMu endpoint and try the next candidate port.
    }
  }
  return getConnectedSerials();
}

function isAppInstalled(adbPath, serial) {
  try {
    const out = execFileSync(adbPath, ['-s', serial, 'shell', 'pm', 'path', APP_ID], {
      env,
      encoding: 'utf8',
      stdio: 'pipe',
    });
    return out.includes('package:');
  } catch {
    return false;
  }
}

async function isMetroRunning(port) {
  try {
    const res = await fetch(`http://127.0.0.1:${port}/status`);
    const text = await res.text();
    return text.includes('packager-status:running');
  } catch {
    return false;
  }
}

function isEmulatorWithoutAvdConsole(serial) {
  if (serial.startsWith('127.0.0.1:') || serial.startsWith('localhost:')) return true;
  if (!serial.startsWith('emulator-')) return false;
  const adbPath = getAdbPath();
  if (!adbPath) return false;
  try {
    execFileSync(adbPath, ['-s', serial, 'emu', 'avd', 'name'], { env, stdio: 'ignore' });
    return false;
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    console.info(
      `[NotoTasks Android] Thiết bị ${serial} là giả lập ngoài Google AVD (${msg.split('\n')[0]}).`,
    );
    return true;
  }
}

function reverseMetroOnAllSerials(adbPath) {
  const activeSerials = getConnectedSerials();
  const targets = activeSerials.length > 0 ? activeSerials : tryAutoConnectMuMu();
  for (const target of targets) {
    try {
      execFileSync(adbPath, ['-s', target, 'reverse', `tcp:${METRO_PORT}`, `tcp:${METRO_PORT}`], {
        env,
        stdio: 'pipe',
      });
    } catch (err) {
      console.debug('[NotoTasks Android] Reverse skip:', err instanceof Error ? err.message : err);
    }
  }
}

function runGradleAssembleDebug() {
  return new Promise((resolve) => {
    const child =
      process.platform === 'win32'
        ? spawn('cmd.exe', ['/c', 'gradlew.bat', 'assembleDebug'], {
            cwd: androidDir,
            env,
            stdio: 'inherit',
          })
        : spawn('./gradlew', ['assembleDebug'], {
            cwd: androidDir,
            env,
            stdio: 'inherit',
          });
    child.on('exit', (code) => resolve(code ?? 1));
  });
}

async function waitForMetroReady(port) {
  const deadline = Date.now() + METRO_READY_TIMEOUT_MS;
  while (Date.now() < deadline) {
    try {
      const res = await fetch(`http://127.0.0.1:${port}/status`);
      const text = await res.text();
      if (text.includes('packager-status:running')) return true;
    } catch (err) {
      console.debug('[NotoTasks Android] Waiting for Metro...', err instanceof Error ? err.message : err);
    }
    await new Promise((resolve) => setTimeout(resolve, METRO_POLL_INTERVAL_MS));
  }
  return false;
}

async function runDirectThirdPartyEmulator(serial, isFastMode = false) {
  const adbPath = getAdbPath();
  if (!adbPath) {
    console.error('[NotoTasks Android] Không tìm thấy adb.exe trong Android SDK.');
    process.exit(1);
  }

  const shouldBuildAndInstall = !isFastMode || !isAppInstalled(adbPath, serial);
  if (shouldBuildAndInstall) {
    if (isFastMode) {
      console.log(`[NotoTasks Android] Chưa thấy ${APP_ID} trên ${serial}, đang build & cài đặt lần đầu...`);
    } else {
      console.log(`[NotoTasks Android] Đang build APK Debug & cài trực tiếp lên ${serial}...`);
    }
    const buildCode = await runGradleAssembleDebug();
    if (buildCode !== 0) {
      process.exit(buildCode);
    }

    const debugApkPath = path.join(
      androidDir,
      'app',
      'build',
      'outputs',
      'apk',
      'debug',
      'app-debug.apk',
    );
    execFileSync(adbPath, ['-s', serial, 'install', '-r', debugApkPath], {
      env,
      stdio: 'inherit',
    });
  } else {
    console.log(`[NotoTasks Android] Chế độ bật nhanh (--fast): bỏ qua Gradle build trên ${serial}.`);
  }

  reverseMetroOnAllSerials(adbPath);

  if (await isMetroRunning(METRO_PORT)) {
    console.log(`[NotoTasks Android] Metro đang chạy sẵn ở cổng ${METRO_PORT}, đang mở ${MAIN_ACTIVITY}...`);
    execFileSync(adbPath, ['-s', serial, 'shell', 'am', 'start', '-S', '-n', MAIN_ACTIVITY], {
      env,
      stdio: 'inherit',
    });
    return;
  }

  const expoCliPath = requireFromMobile.resolve('expo/bin/cli');
  const metroChild = spawn(process.execPath, [expoCliPath, 'start', '--port', String(METRO_PORT)], {
    cwd: mobileRoot,
    env,
    stdio: 'inherit',
  });

  const reverseTimer = setInterval(() => reverseMetroOnAllSerials(adbPath), ADB_REVERSE_HEARTBEAT_MS);
  reverseTimer.unref();

  metroChild.on('exit', (code) => {
    clearInterval(reverseTimer);
    process.exit(code ?? 0);
  });

  const isMetroReady = await waitForMetroReady(METRO_PORT);
  if (isMetroReady) {
    reverseMetroOnAllSerials(adbPath);
    execFileSync(adbPath, ['-s', serial, 'shell', 'am', 'start', '-S', '-n', MAIN_ACTIVITY], {
      env,
      stdio: 'inherit',
    });
  } else {
    console.warn('[NotoTasks Android] Metro chưa phản hồi kịp; bạn hãy tự mở NotoTasks trên giả lập.');
  }
}

const extraArgs = process.argv.slice(2);
const isFastMode = extraArgs.includes('--fast') || extraArgs.includes('--no-build');
const isHelpFlag = extraArgs.includes('--help') || extraArgs.includes('-h');

let serials = getConnectedSerials();
if (serials.length === 0 && !isHelpFlag) {
  serials = tryAutoConnectMuMu();
}
const preferredSerial = serials.find((s) => s.startsWith('emulator-')) ?? serials[0];

if (preferredSerial && !isHelpFlag && (isFastMode || serials.some(isEmulatorWithoutAvdConsole))) {
  void runDirectThirdPartyEmulator(preferredSerial, isFastMode);
} else if (serials.length > 0 || isHelpFlag) {
  if (serials.length > 0) {
    console.log(`[NotoTasks Android] Đã kết nối thiết bị (${serials.length}). Đang build & cài đặt...`);
  }
  const expoCliPath = requireFromMobile.resolve('expo/bin/cli');
  const child = spawn(process.execPath, [expoCliPath, 'run:android', ...extraArgs], {
    cwd: mobileRoot,
    env,
    stdio: 'inherit',
  });
  child.on('exit', (code) => process.exit(code ?? 0));
} else {
  console.log('────────────────────────────────────────────────────────────────────────');
  console.log('[NotoTasks Android] Chưa phát hiện điện thoại Android hoặc máy ảo (AVD).');
  console.log('  • Để chạy trực tiếp lên máy thật: Cắm cáp USB, bật "USB Debugging" rồi chạy lại `pnpm android`.');
  console.log('  • Hoặc dùng máy ảo nhẹ (MuMu / LDPlayer / Emulator) kết nối qua ADB.');
  console.log('  -> Đang tự động build sẵn file cài đặt APK Debug cho bạn...');
  console.log('────────────────────────────────────────────────────────────────────────');

  void runGradleAssembleDebug().then((code) => {
    if (code === 0) {
      const apkPath = path.join(androidDir, 'app', 'build', 'outputs', 'apk', 'debug', 'app-debug.apk');
      console.log('\n✅ Build APK thành công!');
      console.log(`📦 File APK sẵn sàng chép sang điện thoại cài đặt tại:\n   ${apkPath}`);
    }
    process.exit(code);
  });
}
