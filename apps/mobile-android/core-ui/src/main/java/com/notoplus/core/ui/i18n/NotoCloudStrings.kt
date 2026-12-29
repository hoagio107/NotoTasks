package com.notoplus.core.ui.i18n

import androidx.compose.runtime.Immutable

@Immutable
interface NotoCloudStrings {
    val cloudStorageModeLabel: String
    val cloudStorageModeDesc: String
    val cloudProviderGoogleDrive: String
    val cloudProviderPCloud: String
    val gdriveSection: String
    val gdriveSubtitle: String
    val gdriveConnect: String
    val gdriveSyncNow: String
    val gdriveDisconnect: String
    val gdriveClientNotConfigured: String
    val gtasksBridgeDesc: String
    val gtasksSignInRequiredHint: String
    val vaultOnboardingTitle: String
    val vaultOnboardingBody: String
    val vaultOnboardingMergeBtn: String
    val vaultOnboardingSeparateBtn: String
    val vaultWipeCacheToggle: String
    val vaultWipeCacheDesc: String
    val vaultWipedToast: String
    val vaultUnitTasks: String
    val vaultUnitProjects: String
    val vaultUnitHabits: String
    val vaultUnitFocus: String
    val attachmentsLabel: String
    val addAttachmentLabel: String
    val attachmentTooLargeToast: String
    val attachmentDownloadingToast: String
    val attachmentOpenFailedToast: String
    val attachmentCloudOnlyHint: String
    val attachmentAddedToast: String
}

@Immutable
private data class NotoCloudStringsData(
    override val cloudStorageModeLabel: String,
    override val cloudStorageModeDesc: String,
    override val cloudProviderGoogleDrive: String,
    override val cloudProviderPCloud: String,
    override val gdriveSection: String,
    override val gdriveSubtitle: String,
    override val gdriveConnect: String,
    override val gdriveSyncNow: String,
    override val gdriveDisconnect: String,
    override val gdriveClientNotConfigured: String,
    override val gtasksBridgeDesc: String,
    override val gtasksSignInRequiredHint: String,
    override val vaultOnboardingTitle: String,
    override val vaultOnboardingBody: String,
    override val vaultOnboardingMergeBtn: String,
    override val vaultOnboardingSeparateBtn: String,
    override val vaultWipeCacheToggle: String,
    override val vaultWipeCacheDesc: String,
    override val vaultWipedToast: String,
    override val vaultUnitTasks: String,
    override val vaultUnitProjects: String,
    override val vaultUnitHabits: String,
    override val vaultUnitFocus: String,
    override val attachmentsLabel: String,
    override val addAttachmentLabel: String,
    override val attachmentTooLargeToast: String,
    override val attachmentDownloadingToast: String,
    override val attachmentOpenFailedToast: String,
    override val attachmentCloudOnlyHint: String,
    override val attachmentAddedToast: String,
) : NotoCloudStrings

internal fun buildViCloudStrings(): NotoCloudStrings = NotoCloudStringsData(
    cloudStorageModeLabel = "Chế độ lưu trữ đám mây",
    cloudStorageModeDesc = "Chọn nơi lưu toàn bộ dữ liệu (nototasks_data.json) trên tài khoản riêng của bạn",
    cloudProviderGoogleDrive = "Google Drive",
    cloudProviderPCloud = "pCloud",
    gdriveSection = "Google Drive",
    gdriveSubtitle = "Lưu nototasks_data.json trực tiếp trên Google Drive của bạn (chỉ quyền truy cập file do app tạo)",
    gdriveConnect = "Đăng nhập Google",
    gdriveSyncNow = "Đồng bộ Drive ngay",
    gdriveDisconnect = "Ngắt kết nối Google",
    gdriveClientNotConfigured = "Bản dựng này chưa gắn sẵn Google OAuth Client ID",
    gtasksBridgeDesc = "Cầu nối API độc lập đồng bộ 2 chiều với Google Tasks / Lịch trên tài khoản của bạn",
    gtasksSignInRequiredHint = "Đăng nhập tài khoản Google để bật đồng bộ Google Tasks",
    vaultOnboardingTitle = "Dữ liệu Local trên máy này",
    vaultOnboardingBody = "Kho Local hiện có dữ liệu chưa đồng bộ. Chọn gộp bản sao vào kho riêng của tài khoản đám mây này hoặc giữ tách biệt hoàn toàn.",
    vaultOnboardingMergeBtn = "Gộp dữ liệu Local vào Cloud",
    vaultOnboardingSeparateBtn = "Giữ tách biệt (chỉ tải từ Cloud)",
    vaultWipeCacheToggle = "Xoá bản đệm cục bộ trên máy này",
    vaultWipeCacheDesc = "Khuyên bật nếu dùng chung thiết bị; dữ liệu trên Cloud và kho Local không bị ảnh hưởng",
    vaultWipedToast = "Đã đăng xuất & xoá bản đệm cục bộ",
    vaultUnitTasks = "công việc",
    vaultUnitProjects = "dự án",
    vaultUnitHabits = "thói quen",
    vaultUnitFocus = "phiên tập trung",
    attachmentsLabel = "Đính kèm",
    addAttachmentLabel = "Thêm tệp đính kèm",
    attachmentTooLargeToast = "Tệp vượt quá giới hạn 25 MB",
    attachmentDownloadingToast = "Đang tải tệp từ đám mây...",
    attachmentOpenFailedToast = "Không tìm thấy ứng dụng phù hợp để mở tệp này",
    attachmentCloudOnlyHint = "Chạm để tải",
    attachmentAddedToast = "Đã đính kèm tệp",
)

internal fun buildEnCloudStrings(): NotoCloudStrings = NotoCloudStringsData(
    cloudStorageModeLabel = "Cloud storage mode",
    cloudStorageModeDesc = "Choose where your full backup (nototasks_data.json) lives on your own account",
    cloudProviderGoogleDrive = "Google Drive",
    cloudProviderPCloud = "pCloud",
    gdriveSection = "Google Drive",
    gdriveSubtitle = "Stores nototasks_data.json directly in your own Google Drive (app-created file scope only)",
    gdriveConnect = "Sign in with Google",
    gdriveSyncNow = "Sync Drive now",
    gdriveDisconnect = "Disconnect Google",
    gdriveClientNotConfigured = "Google OAuth Client ID is not bundled in this build",
    gtasksBridgeDesc = "Independent 2-way API bridge with Google Tasks / Calendar on your own account",
    gtasksSignInRequiredHint = "Sign in with your Google account to enable Google Tasks sync",
    vaultOnboardingTitle = "Local data on this device",
    vaultOnboardingBody = "Your Local vault has unsynced items. Choose whether to copy them into this cloud account's isolated vault or keep them completely separate.",
    vaultOnboardingMergeBtn = "Merge Local into Cloud",
    vaultOnboardingSeparateBtn = "Keep Separate (Cloud only)",
    vaultWipeCacheToggle = "Wipe local cache on this device",
    vaultWipeCacheDesc = "Recommended on shared devices; your Cloud backup and Local vault stay untouched",
    vaultWipedToast = "Signed out & wiped local cache",
    vaultUnitTasks = "tasks",
    vaultUnitProjects = "projects",
    vaultUnitHabits = "habits",
    vaultUnitFocus = "focus sessions",
    attachmentsLabel = "Attachments",
    addAttachmentLabel = "Add attachment",
    attachmentTooLargeToast = "File exceeds the 25 MB limit",
    attachmentDownloadingToast = "Downloading attachment from cloud...",
    attachmentOpenFailedToast = "No app found to open this file",
    attachmentCloudOnlyHint = "Tap to download",
    attachmentAddedToast = "Attachment added",
)
