# NotoTasks — Google Apps Script Web App

Phiên bản Web App gọn nhẹ của **NotoTasks**, chạy trực tiếp trên **Google Apps Script** và đọc/ghi đồng bộ hai chiều với chính file `notoplus_data.json` trên Google Drive (dùng chung dữ liệu với **NotoPlus Desktop** và **NotoTasks Mobile**).

## 1. Build gói triển khai cho Apps Script

Chạy từ thư mục gốc `e:\NotoTasks`:

```powershell
pnpm gas:build
```

Sau khi build xong, thư mục `apps/gas-web/dist/gas/` sẽ chứa đúng 3 file sẵn sàng triển khai:
- `Code.gs` — Backend Google Apps Script (đọc/ghi `notoplus_data.json` an toàn bằng `LockService` + phát hiện xung đột).
- `index.html` — Toàn bộ ứng dụng React + Tailwind + `@notoplus/tasks` (lịch Âm/Dương, lặp định kỳ, phân tích tiếng Việt thông minh) được đóng gói gọn vào 1 file duy nhất.
- `appsscript.json` — Cấu hình quyền Drive & triển khai Web App (`Only myself`).

## 2. Đẩy lên Google Apps Script

### Cách A — Copy/Paste trực tiếp (Nhanh nhất, ~1 phút)
1. Mở [script.google.com](https://script.google.com) → bấm **Dự án mới (New project)** → đặt tên `NotoTasks Web`.
2. Dán nội dung file `apps/gas-web/dist/gas/Code.gs` vào file `Code.gs`.
3. Bấm dấu **+** bên cạnh mục *Tệp (Files)* → chọn **HTML** → đặt tên chính xác là `index` (tạo ra `index.html`) → dán toàn bộ nội dung `apps/gas-web/dist/gas/index.html` vào.
4. (Tuỳ chọn) Mở **Cài đặt dự án (Project Settings)** → bật **Hiển thị tệp kê khai "appsscript.json"** → dán nội dung `apps/gas-web/dist/gas/appsscript.json`.
5. Bấm **Triển khai (Deploy)** → **Triển khai mới (New deployment)** → chọn loại **Ứng dụng web (Web app)**:
   - **Thực thi dưới tư cách (Execute as)**: `Tôi (Me)`
   - **Người có quyền truy cập (Who has access)**: `Chỉ mình tôi (Only myself)`
6. Bấm **Triển khai**, cấp quyền Google Drive 1 lần duy nhất → nhận link Web App và lưu bookmark để dùng ở mọi thiết bị!

### Cách B — Đẩy tự động bằng `clasp` CLI
```powershell
npm i -g @google/clasp
clasp login
cd apps/gas-web/dist/gas
clasp create --type webapp --title "NotoTasks Web"
clasp push
clasp deploy --description "NotoTasks v1"
```

## 3. Xem thử nhanh trên máy tính (Local Preview)
```powershell
pnpm gas:dev
```
Khi chạy ở `localhost`, app tự chuyển sang chế độ xem thử cục bộ (`localStorage`); khi chạy trên Google Apps Script, app tự động đồng bộ trực tiếp với `notoplus_data.json` trên Google Drive.
