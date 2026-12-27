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
)
