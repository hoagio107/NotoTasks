# Kế Hoạch Chặng Tiếp Theo — NotoPlus Pure Rust Desktop (Sau Phase 0–5)

Tài liệu này tổng hợp lộ trình hành động tiếp theo cho **NotoPlus Pure Rust Desktop** ([apps/desktop-rust](file:///e:/NotoTasks/apps/desktop-rust)) và **NotoPlus Widget** ([apps/widget-rust](file:///e:/NotoTasks/apps/widget-rust)) sau khi **Core v1 (Phase 0–5)** đã hoàn tất và qua kiểm toán.

---

## 0. Hiện Trạng Nền Tảng (Core v1 Đã Hoàn Tất)

- **Workspace Rust chuẩn Arke**: 6 shared crates (`notoplus-{platform,domain,storage,auth,sync,editor-core}`) + 2 native apps (`apps/desktop-rust`, `apps/widget-rust`), giữ ổn định `gpui-pre = "=0.3.14"` & `gpui-component = "=0.11.0"` cho `rustc 1.98.1`.
- **Kiểm chứng tự động**:
  - `cargo fmt --all -- --check`: Pass (`0` diff).
  - `cargo clippy --workspace --all-targets -- -D warnings`: Pass (`0` lỗi).
  - `cargo test --workspace`: **61/61** unit tests xanh (bao gồm stress test 600 blocks, Android schema v2 lossless + tombstones, chặn path traversal tệp đính kèm, mock Drive `trash_file`, `source_checks`).
  - `pnpm test:tasks`, `pnpm typecheck`, `pnpm lint:strict`: Pass (`0` lỗi).
- **Thành phẩm đóng gói hiện có tại `dist/`**:
  - `dist/notoplus-rust-win64/notoplus-desktop.exe` (**22.87 MB**)
  - `dist/notoplus-rust-win64/notoplus-widget.exe` (**15.94 MB**)
  - `dist/NotoPlus-Rust-v2.0.0-win64-portable.zip` (**17.43 MB**) + `dist/SHA256SUMS.txt`

---

## 1. Chặng 1: Nghiệm Thu Thực Tế & Phát Hành Chính Thức Core v1

> **Mục tiêu**: Xác minh 100% ổn định trên dữ liệu thật & thói quen sử dụng hàng ngày trước khi thay thế hoàn toàn bản Tauri cũ ([legacy/desktop-tauri](file:///e:/NotoTasks/legacy/desktop-tauri)).

### 1.1. Checklist Kiểm Thử Người Dùng Thực Tế (UAT)
1. **Sao lưu Vault trước khi thử nghiệm**:
   - Tạo bản sao dự phòng thư mục Vault thật (`task/tasks.json`, `Workspace/`, `diary/`, `attachments/`) trước khi đăng nhập lần đầu.
2. **Xác thực Google OAuth2 PKCE & Offline Readiness**:
   - Chạy `dist/notoplus-rust-win64/notoplus-desktop.exe`.
   - Nhập OAuth Client ID/Secret → Đăng nhập trên trình duyệt → xác nhận mở được Workspace và token lưu trong Windows Credential Manager.
   - Ngắt mạng → khởi động lại app → kiểm tra mở Tasks/Notes/Diary offline mượt mà.
3. **Đồng bộ thủ công 2 chiều (`Ctrl+Shift+S`) & Tương thích Android**:
   - Tạo/sửa/xóa 1 task thường, 1 task lặp Âm lịch, 1 ghi chú `.md`, 1 bài Diary.
   - Bấm **Đồng bộ (`Ctrl+Shift+S`)** → kiểm tra `SyncReport`, sau đó đồng bộ trên app Android (`apps/mobile`) để xác nhận:
     - Không phát sinh task trùng lặp.
     - Tombstones `gt:*` & `rec:*` khớp hoàn toàn.
     - Đổi tên/xóa ghi chú `.md` phản ánh đúng qua `notoplus_vault_manifest.json`.
4. **Cộng tác song song Desktop ↔ Widget Rust**:
   - Bấm **Mở Widget** trong Desktop → kiểm tra `notoplus-widget.exe` khởi chạy ngay từ cùng thư mục.
   - Thêm/hoàn thành 1 task trên Widget → xác nhận Desktop tự cập nhật qua `WorkspaceWatcher` và tăng số thay đổi chưa đồng bộ (`DirtyTracker`).
5. **Nhập liệu Tiếng Việt & Block Editor E4**:
   - Thử Unikey/EVKey (cả Telex & VNI) trên `Paragraph`, `Heading`, `CheckItem`, `Table`, `Code`, `Math`.
   - Kiểm tra `Enter` tách block, `Backspace` ở đầu block rỗng gộp block, `Tab`/`Shift+Tab` đổi thụt lề danh sách, kéo-thả sắp xếp lại block, kéo-thả di chuyển note vào thư mục, lọc `#tag`, xem ảnh & mở tệp đính kèm, khóa/mở Diary Argon2id PIN, và kiểm tra auto-save sau 1.6s + đóng cửa sổ đột ngột.

### 1.2. Build Bộ Cài Đặt Windows (`setup.exe`)
1. Cài đặt **NSIS (`makensis`)** và thêm vào `PATH` (tại máy build hiện chưa có `makensis`).
2. Chạy lại script đóng gói tại [package-desktop-rust.ps1](file:///e:/NotoTasks/scripts/package-desktop-rust.ps1):
   ```powershell
   .\scripts\package-desktop-rust.ps1 -Version "2.0.0"
   ```
3. Kiểm tra thành phẩm `dist/NotoPlus-Rust-v2.0.0-setup.exe` (được biên dịch từ [notoplus.nsi](file:///e:/NotoTasks/installer/notoplus.nsi)):
   - Cài đặt sạch vào `%LOCALAPPDATA%\Programs\NotoPlus`, kiểm tra shortcut Desktop / Start Menu, mở app từ shortcut, và thử trình gỡ cài đặt (`Uninstall.exe`) đảm bảo **không xóa dữ liệu Vault của người dùng**.

### 1.3. Tiêu Chí Chốt Chặng 1 (Sign-off)
- Chạy ổn định 1–2 tuần thực tế không gặp crash, mất chữ Telex/VNI, hay trùng task sau đồng bộ Google.
- Sau khi xác nhận ổn định, cập nhật README/workspace scripts chính thức ưu tiên `apps/desktop-rust` (giữ `legacy/desktop-tauri` ở chế độ tham khảo lưu trữ hoặc dọn bỏ nếu không cần đối chiếu nữa).

---

## 2. Chặng 2: Phase v2 — Các Tính Năng Mở Rộng Nâng Cao

> **Nguyên tắc kiến trúc**: Tận dụng biến thể `BlockKind::RawCustom { tag, payload }` sẵn có trong [notoplus-editor-core](file:///e:/NotoTasks/crates/notoplus-editor-core/src/model.rs) để mọi khối mở rộng v2 hoạt động như plugin độc lập, bảo toàn lossless khi đồng bộ và **tuyệt đối không dùng WebView/Node.js**.

### 2.1. Milestone v2.1 — Knowledge Graph (`[[WikiLink]]` Canvas)
- **Phạm vi lõi (`crates/notoplus-storage` + `crates/notoplus-editor-core`)**:
  - Xây dựng graph extractor đọc toàn bộ nodes (`NoteDocument`), cạnh `[[WikiLink]]` (từ SQLite `note_backlinks`) và trọng số liên kết/tag chung.
  - Cài đặt thuật toán bố trí lực đẩy 2D thuần Rust (Fruchterman-Reingold / Barnes-Hut nhẹ) chạy tách khỏi UI thread.
- **Giao diện GPUI (`apps/desktop-rust/src/views/notes/graph.rs`)**:
  - Canvas GPUI vẽ node + cạnh liên kết ở 60–120 FPS, hỗ trợ kéo node, pan/zoom bằng chuột, lọc theo thư mục hoặc `#tag`.
  - Hover vào 1 node làm nổi bật các node hàng xóm; click node nhảy thẳng sang mở ghi chú tương ứng.

### 2.2. Milestone v2.2 — Custom Blocks Thuần Rust (`Mermaid`, `Chart`, `QR`, `Barcode`)
Mọi block lưu dưới dạng fenced block / `RawCustom` chuẩn Markdown để tương thích ngược với Core v1 và Mobile:
1. **`QRBlock` & `BarcodeBlock`**:
   - Biên dịch trực tiếp chuỗi dữ liệu sang SVG cache (tương tự [math_svg.rs](file:///e:/NotoTasks/crates/notoplus-editor-core/src/math_svg.rs)) dùng crate nhẹ thuần Rust (`qrcode` / `barcoders`, kiểm duyệt license qua [deny.toml](file:///e:/NotoTasks/deny.toml)).
   - Hỗ trợ slash command `/qr`, `/barcode` và nút sao chép/xuất ảnh SVG.
2. **`ChartBlock`**:
   - Parse dữ liệu bảng/JSON/YAML đơn giản (`bar`, `line`, `pie`) và vẽ biểu đồ vector GPUI trực tiếp theo semantic palette (`NotoPalette` Dark/Light).
3. **`MermaidBlock`**:
   - Subset parser thuần Rust cho `flowchart` (`TD`/`LR`) và `sequenceDiagram` → dựng sơ đồ SVG cache theo hash nội dung + hiển thị trình sửa mã nguồn khi focus block.

### 2.3. Milestone v2.3 — Native Whiteboard Block
- **Lõi dữ liệu (`crates/notoplus-editor-core`)**:
  - Cấu trúc scene vector gọn (`Stroke { points, color_token, width }`, `Shape { Rect, Arrow, Text }`), tuần tự hóa JSON trong `BlockKind::RawCustom { tag: "whiteboard", payload }`.
  - Tích hợp lệnh vẽ/xóa nét vào `EditorTransaction` để dùng chung `Ctrl+Z` / `Ctrl+Y`.
- **Canvas GPUI (`apps/desktop-rust/src/editor/blocks/whiteboard_block.rs`)**:
  - Vẽ nét vector mượt bằng GPUI `PathBuilder`, công cụ bút/tẩy/hình chữ nhật/mũi tên, pan/zoom cục bộ trong khung block.

---

## 3. Ràng Buộc Kỹ Thuật Bắt Buộc Khi Thực Hiện Chặng 2

1. Tuân thủ tuyệt đối [04-rust-standards.md](file:///e:/NotoTasks/.agents/rules/04-rust-standards.md): không `mod.rs`, không `#[path]`, không `#[allow(...)]`, không `std::sync` lock, Win32 API cô lập 100% trong `crates/notoplus-platform`, mọi crate mới phải qua `deny.toml`.
2. Giữ nguyên cơ chế **Local-First & Manual-Only Sync** (`Ctrl+Shift+S`).
3. Mọi thay đổi xong phải vượt qua đầy đủ:
   - `cargo fmt --all -- --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
   - `pnpm test:tasks` & `pnpm typecheck` & `pnpm lint:strict`
