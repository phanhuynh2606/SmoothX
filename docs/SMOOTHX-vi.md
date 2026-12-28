# Dùng SmoothX cho công việc lập trình

Chạy `smoothx.exe --try` để xem thử bên cạnh taskbar Windows. Mở **Cài đặt → Chung → Hồ sơ → Lập trình** để bật cùng lúc thanh kép, bảng AI và danh sách dự án. Chọn **Cá nhân** để quay lại bố cục trước đó. Thoát bản chạy thử bằng `smoothx.exe --quit`.

Các ảnh dưới đây được tạo bằng `--render` với dữ liệu mẫu. Tên dự án, số token và trạng thái agent chỉ để minh họa.

| Hồ sơ | Chủ đề |
| --- | --- |
| ![Chọn hồ sơ Lập trình](images/smoothx-settings-general-vi.png) | ![Bốn chủ đề có sẵn](images/smoothx-settings-look-vi.png) |

## Giao diện Windows 11 trong SmoothX 1.0.0

[GitHub Pages](https://phanhuynh2606.github.io/SmoothX/) có demo chạy trên trình duyệt và [bảng hiệu năng](https://phanhuynh2606.github.io/SmoothX/#compare). Sáu ảnh dưới đây do bản Windows 11 dựng với dữ liệu mẫu.

| Liquid Glass khi hẹn giờ | MacBook Pro với menu ứng dụng |
| --- | --- |
| ![Thanh nổi và hẹn giờ](images/native-liquid-glass.png) | ![Thanh menu sát mép](images/native-macbook-pro.png) |
| **Control Center** | **Spotlight tìm tiếng Việt** |
| ![Âm thanh và kết nối](images/native-control-center.png) | ![Tìm ứng dụng Ghi chú](images/native-spotlight.png) |
| **Launchpad** | **Theme Editor** |
| ![Lưới ứng dụng](images/native-launchpad.png) | ![Màu và kiểu chữ](images/native-theme-editor.png) |

Trong **Cài đặt → Giao diện**, chọn mẫu để xem trước rồi bấm **Áp dụng**. SmoothX giữ bố cục ban đầu hoặc thanh kép. MacBook Pro đặt thanh menu sát mép trên. Liquid Glass dùng thanh nổi. Cổ điển (Classic) bỏ tai thỏ. Tối giản (Minimal) giữ đồng hồ, trạng thái chính và hoạt động đang diễn ra. Tùy chỉnh (Custom) dùng kích thước bạn đã lưu. Khi màn hình hẹp, ứng dụng chỉ thu gọn phần hiển thị.

- **Thanh ứng dụng** cho phép sắp xếp widget, chọn hoạt động trên tai thỏ, đặt Dock ở cạnh trái, phải hoặc dưới, tự ẩn, bật phóng to icon và chuyển giữa Control Center với cài đặt nhanh.
- **Start và tìm kiếm** gán riêng Start, Spotlight hoặc Launchpad cho nút Start, Win và Win+S. Khi chạy `--try`, Windows vẫn xử lý các phím hệ thống.
- **Hiệu ứng chuyển động** điều chỉnh độ cao, tốc độ và số lần nảy kiểu Mac khi mở ứng dụng. Có thể tắt riêng hiệu ứng nảy, chuyển trang và mở bảng. SmoothX tuân theo tùy chọn chuyển động của Windows.
- **Chỉnh giao diện** cập nhật bản xem trước ngay khi kéo. Dùng Hoàn tác, Làm lại hoặc Đặt lại nhóm hiện tại. Trong Giao diện đã lưu, nhập tên trước khi lưu, nhân bản hay đổi tên. Bấm Áp dụng để ghi cấu hình hoặc Hủy để bỏ bản nháp. Theme chỉ lưu các thuộc tính hiển thị.

Menu ứng dụng đang dùng cần hỗ trợ UI Automation. Một số ứng dụng tự vẽ menu hoặc chạy quyền cao có thể không cung cấp mục nào. Bấm tên ứng dụng để mở menu thanh của SmoothX hoặc thao tác trong cửa sổ gốc.

Live Glass dùng GaussianBlur của Windows Composition, viền phản sáng, ánh sáng theo con trỏ và bóng đổ. Đường render này không hỗ trợ DisplacementMap nên kính dùng nền mờ không biến dạng. Trong **Kính**, tắt phản chiếu theo con trỏ, chỉnh độ mờ, sắc độ, độ đục, viền và bóng. GPU yếu hoặc màn hình DPI cao có thể dùng Wallpaper hoặc Solid để giảm tải. Tắt Transparency effects của Windows sẽ buộc dùng Solid.

## Tùy chỉnh màn hình

| Tính năng | Cách dùng |
| --- | --- |
| [Dual Bar](images/smoothx-bar-vi.png) | Trong **Thanh ứng dụng**, bật **Thanh kép**. Widget và nút trung tâm ở trên, ứng dụng ở dưới. Kéo từng mục để sắp xếp trong cùng một hàng. |
| Bo góc | Chỉnh **Thanh ứng dụng → Bán kính bo góc** từ 0 đến 24 px. Các thanh nhỏ sẽ tự giới hạn theo chiều cao. |
| [Ẩn lời chào](images/smoothx-settings-bar-vi.png) | Bật **Thanh ứng dụng → Ẩn lời chào và nút trung tâm khi rảnh**. Nút sẽ xuất hiện lại khi có hoạt động. Bấm đồng hồ để mở Bảng chính, nơi chỉ còn ngày giờ ở phần tiêu đề. Tùy chọn này dùng chung cho mọi hồ sơ. |
| Theme Presets | Vào **Giao diện → Chủ đề có sẵn**, chọn Aurora, Glacier, Rose hoặc Onyx. Bạn vẫn có thể chỉnh màu nhấn và độ đậm sau đó. |
| Dynamic Island | Bấm mũi tên khi nút trung tâm có nhiều hoạt động, gồm tải cập nhật, hẹn giờ, nhạc, lịch và agent. Thông báo ngắn, âm lượng, ảnh chụp và mã đăng nhập tạm thời được ưu tiên. Hiệu ứng chuyển tuân theo cài đặt chuyển động của Windows. |
| Profiles | Cá nhân, Lập trình, Chơi game, Âm nhạc, Tập trung và Tối giản lưu riêng giao diện, vị trí thanh, thứ tự widget, bo góc, cỡ icon, chế độ ẩn, khoảng trống, chế độ yên lặng và tùy chọn ẩn khi chơi game. Tài khoản, ứng dụng ghim, dữ liệu và chế độ cập nhật dùng chung. |
| Gaming Mode | Hồ sơ **Chơi game** dùng nền đặc, chuyển động êm, tắt thông báo của SmoothX và tự ẩn khi cửa sổ chạm thanh. **Chung → Tạm ẩn khi chơi game** cho phép SmoothX nhường màn hình và tạm ngừng đọc hạn mức AI cùng trạng thái T3 Code khi phát hiện game toàn màn hình. |

## Ghi chú

![Bảng Ghi chú với dữ liệu mẫu](images/smoothx-widget-notes-vi.png)

Bật **Cài đặt → Thanh ứng dụng → Tiện ích → Ghi chú** trong hồ sơ đang dùng. Bấm biểu tượng bút trên thanh để xem danh sách. Chọn **Ghi chú mới** để viết hoặc bấm vào một ghi chú để sửa. Nhấn **Enter** để xuống dòng, **Ctrl+Enter** hoặc **Lưu** để lưu. Nút thùng rác yêu cầu xác nhận trước khi xóa.

SmoothX lưu ghi chú dùng chung giữa các hồ sơ ở `%LOCALAPPDATA%\SmoothX\notes.json` trên máy. Tắt nút chỉ ẩn tiện ích. Nếu bạn đã chép dữ liệu từ Windhawk, hai bản được chỉnh sửa độc lập.

## Theo dõi AI và dự án

| AI Dashboard | Developer và Project Launcher |
| --- | --- |
| ![Hạn mức và các phiên đang hoạt động](images/smoothx-widget-ai-vi.png) | ![Dự án, cổng localhost và hai widget JSON](images/smoothx-widget-developer-vi.png) |

Để dừng theo dõi AI trong mọi hồ sơ, vào **Cài đặt → Bảng điều khiển AI**, tắt **T3 Code**, **Claude** và **Codex**, rồi gỡ nguồn JSON hoặc URL nếu đã thêm. Trong **Thông báo → T3 Code**, chọn **Tắt** cho mục **Tác nhân AI**. Khi không còn nguồn nào, SmoothX dừng kiểm tra hạn mức định kỳ. Chỉ ẩn tiện ích trên thanh vẫn giữ các nguồn đang bật.

1. Trong **Cài đặt → Bảng điều khiển AI**, chọn nguồn Codex hoặc Claude Code. Bấm biểu tượng hạn mức trên thanh để xem từng tài khoản. Những tài khoản được đánh dấu ẩn sẽ không xuất hiện trong bảng.
2. Với bản ghi có hạn mức, SmoothX hiển thị tổng token nếu [Codex](https://github.com/openai/codex/blob/main/codex-rs/protocol/src/protocol.rs) cung cấp. Với [Claude Code](https://code.claude.com/docs/en/statusline), SmoothX cộng token đầu vào và đầu ra, và hiển thị chi phí USD nếu có. Đây là số liệu của phiên được ghi nhận, có thể cũ. SmoothX không suy ra chi phí từ phần trăm hạn mức.
3. Nếu dùng T3 Code, vào **Cài đặt → Thông báo → T3 Code**. Chọn **Khi cần thiết** để xem yêu cầu đang chờ hoặc **Cả khi làm xong** để xem cả agent đang chạy. Bấm tên agent để mở thread. Dấu gạch ngang cho biết thiếu nguồn dữ liệu hoặc bạn đã tắt nguồn đó.
4. Bấm **Lập trình → Cấu hình widget** để tạo và mở thư mục `%LOCALAPPDATA%\SmoothX\widgets`. Sửa [projects.toml](widgets/projects.toml) cho đúng đường dẫn máy bạn rồi bấm **Làm mới**. Mỗi dòng mở thư mục dự án. Nút bên phải mở VS Code nếu tìm thấy ứng dụng. Bấm số cổng để mở trang localhost. Bạn cần khởi động server trước.
5. Để tự viết widget, lưu [build.json](widgets/build.json) cạnh `projects.toml`. Script riêng của bạn có thể thay file JSON khi dữ liệu đổi. SmoothX chỉ đọc thẻ hiển thị, tối đa 16 widget và 8 dự án. Xem [Widget SDK v1 và ví dụ PowerShell](WIDGETS.md) để biết định dạng, giới hạn và cách bật Git cho repo tin cậy.

## Cập nhật ứng dụng và đồng bộ mã nguồn

Khi tải thủ công, đặt `smoothx.exe` và `SHA256SUMS.txt` của cùng bản phát hành vào một thư mục. Chạy PowerShell trong thư mục đó. Dừng nếu thiếu dòng `smoothx.exe` hoặc mã SHA-256 khác nhau.

```powershell
Get-FileHash .\smoothx.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Trong [Cài đặt → Giới thiệu → Chế độ cập nhật](images/smoothx-settings-about-vi.png), mặc định là **Chỉ thông báo**. Chọn **Tắt** để dừng kiểm tra nền. Chọn **Tự động** để tải và cài bản phát hành ổn định mới hơn từ [SmoothX Releases](https://github.com/phanhuynh2606/SmoothX/releases). SmoothX kiểm tra SHA-256 và phiên bản, trì hoãn cài khi phát hiện game hoặc cửa sổ toàn màn hình, giữ hẹn giờ khi khởi động lại và quay về bản cũ nếu bản mới không khởi động được.

Khi dự án [Smooth](https://github.com/fursonek/smooth) có thay đổi, chạy `python scripts/sync-upstream.py --check` để kiểm tra. Sau đó làm theo [hướng dẫn đồng bộ](../CONTRIBUTING.md#updating-from-smooth) để nhập thay đổi vào một nhánh riêng, xem diff và chạy test. Người dùng SmoothX nhận các thay đổi này sau khi chúng được tích hợp và phát hành trên kênh SmoothX.
