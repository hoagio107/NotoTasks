/**
 * NotoTasks — Google Apps Script Web App Backend
 *
 * Reads & writes the exact same `notoplus_data.json` file on Google Drive
 * that NotoPlus Desktop and NotoTasks Mobile sync with (`spaces=drive`).
 */

var DRIVE_FILE_NAME = 'notoplus_data.json';
var LOCK_TIMEOUT_MS = 10000;

function doGet() {
  return HtmlService.createHtmlOutputFromFile('index')
    .setTitle('NotoTasks')
    .addMetaTag('viewport', 'width=device-width, initial-scale=1, maximum-scale=1')
    .setXFrameOptionsMode(HtmlService.XFrameOptionsMode.ALLOWALL);
}

function getActiveUserEmail_() {
  try {
    return Session.getEffectiveUser().getEmail() || Session.getActiveUser().getEmail() || '';
  } catch (_err) {
    return '';
  }
}

function findLatestDriveFile_() {
  var files = DriveApp.getFilesByName(DRIVE_FILE_NAME);
  var latest = null;
  var latestTime = 0;

  while (files.hasNext()) {
    var candidate = files.next();
    if (candidate.isTrashed()) continue;
    var modified = candidate.getLastUpdated().getTime();
    if (!latest || modified > latestTime) {
      latest = candidate;
      latestTime = modified;
    }
  }
  return latest;
}

function createEmptyPayload_() {
  return {
    schemaVersion: 2,
    tasks: [],
    projects: [],
    tags: [],
    tombstones: { tasks: {}, projects: {}, tags: {} },
    updatedAt: 0,
  };
}

/**
 * Loads the latest `notoplus_data.json` from Google Drive.
 */
function loadTasksData() {
  var lock = LockService.getUserLock();
  lock.waitLock(LOCK_TIMEOUT_MS);
  try {
    var file = findLatestDriveFile_();
    var userEmail = getActiveUserEmail_();

    if (!file) {
      return {
        ok: true,
        fileId: null,
        modifiedTimeMs: 0,
        userEmail: userEmail,
        data: createEmptyPayload_(),
      };
    }

    var raw = file.getBlob().getDataAsString('UTF-8');
    var parsed = raw ? JSON.parse(raw) : createEmptyPayload_();
    return {
      ok: true,
      fileId: file.getId(),
      modifiedTimeMs: file.getLastUpdated().getTime(),
      userEmail: userEmail,
      data: parsed,
    };
  } catch (err) {
    return {
      ok: false,
      error: String(err && err.message ? err.message : err),
    };
  } finally {
    lock.releaseLock();
  }
}

/**
 * Saves the reconciled `notoplus_data.json` payload back to Google Drive.
 * Optionally checks `expectedModifiedTimeMs` to detect concurrent edits from
 * Desktop/Mobile before writing; if a newer version exists on Drive, returns
 * `conflict: true` along with the latest remote payload so the client can merge.
 */
function saveTasksData(payloadJson, expectedModifiedTimeMs) {
  var lock = LockService.getUserLock();
  lock.waitLock(LOCK_TIMEOUT_MS);
  try {
    var parsed = JSON.parse(payloadJson);
    if (!parsed || !Array.isArray(parsed.tasks) || !Array.isArray(parsed.projects)) {
      return { ok: false, error: 'Invalid NotoTasks payload structure.' };
    }

    var file = findLatestDriveFile_();
    if (file && expectedModifiedTimeMs && expectedModifiedTimeMs > 0) {
      var currentMod = file.getLastUpdated().getTime();
      if (currentMod > expectedModifiedTimeMs + 1000) {
        var remoteRaw = file.getBlob().getDataAsString('UTF-8');
        return {
          ok: true,
          conflict: true,
          fileId: file.getId(),
          modifiedTimeMs: currentMod,
          remoteData: remoteRaw ? JSON.parse(remoteRaw) : createEmptyPayload_(),
        };
      }
    }

    var serialized = JSON.stringify(parsed, null, 2);
    if (file) {
      file.setContent(serialized);
    } else {
      file = DriveApp.createFile(DRIVE_FILE_NAME, serialized, MimeType.PLAIN_TEXT);
    }

    return {
      ok: true,
      conflict: false,
      fileId: file.getId(),
      modifiedTimeMs: file.getLastUpdated().getTime(),
      userEmail: getActiveUserEmail_(),
    };
  } catch (err) {
    return {
      ok: false,
      error: String(err && err.message ? err.message : err),
    };
  } finally {
    lock.releaseLock();
  }
}

/**
 * Lightweight metadata check to detect external updates on Drive.
 */
function getDriveSyncMeta() {
  try {
    var file = findLatestDriveFile_();
    return {
      ok: true,
      fileId: file ? file.getId() : null,
      modifiedTimeMs: file ? file.getLastUpdated().getTime() : 0,
      userEmail: getActiveUserEmail_(),
    };
  } catch (err) {
    return {
      ok: false,
      error: String(err && err.message ? err.message : err),
    };
  }
}
