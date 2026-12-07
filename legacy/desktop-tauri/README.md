# NotoPlus Legacy Desktop (Tauri v2 + React)

> **TRẠNG THÁI: LEGACY / ĐÓNG BĂNG (FROZEN)**

Thư mục này lưu giữ phiên bản NotoPlus Desktop chạy trên Tauri v2 + React + BlockNote cũ, được di dời từ `apps/desktop` sang `legacy/desktop-tauri`.

- **Không thêm tính năng mới** vào đây; mọi phát triển Desktop mới diễn ra tại `apps/desktop-rust` (GPUI + `gpui-component`) và các crate dùng chung trong `crates/`.
- Chỉ dùng để đối chiếu bố cục UI 1:1, màu sắc, phím tắt, nhãn `vi`/`en` và sửa lỗi khẩn cấp cho bản cũ (nếu có).
- `legacy/desktop-tauri/src-tauri` đã được loại khỏi `Cargo.toml` workspace Rust chính để tránh kéo theo cây phụ thuộc Tauri v2 trong các lệnh `cargo check/clippy/test`.

## Lệnh chạy tham chiếu
```powershell
pnpm legacy:desktop
```
