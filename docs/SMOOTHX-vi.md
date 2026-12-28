# Dùng SmoothX cho công việc lập trình

Chạy `smoothx.exe --try` để xem thử bên cạnh taskbar Windows. Mở **Cài đặt → Chung → Hồ sơ → Lập trình** để bật cùng lúc thanh kép, bảng AI và danh sách dự án. Chọn **Cá nhân** để quay lại bố cục trước đó. Thoát bản chạy thử bằng `smoothx.exe --quit`.

Các ảnh dưới đây được tạo bằng `--render` với dữ liệu mẫu. Tên dự án, số token và trạng thái agent chỉ để minh họa.

| Hồ sơ | Chủ đề |
| --- | --- |
| ![Chọn hồ sơ Lập trình](images/smoothx-settings-general-vi.png) | ![Bốn chủ đề có sẵn](images/smoothx-settings-look-vi.png) |

## Tùy chỉnh màn hình

| Tính năng | Cách dùng |
| --- | --- |
| [Dual Bar](images/smoothx-bar-vi.png) | Trong **Thanh ứng dụng**, bật **Thanh kép**. Widget và nút trung tâm ở trên, ứng dụng ở dưới. Kéo từng mục để sắp xếp trong cùng một hàng. |
| Bo góc | Chỉnh **Thanh ứng dụng → Bán kính bo góc** từ 0 đến 24 px. Các thanh nhỏ sẽ tự giới hạn theo chiều cao. |
| Theme Presets | Vào **Giao diện → Chủ đề có sẵn**, chọn Aurora, Glacier, Rose hoặc Onyx. Bạn vẫn có thể chỉnh màu nhấn và độ đậm sau đó. |
| Dynamic Island | Bấm mũi tên khi nút trung tâm có nhiều hoạt động, gồm tải cập nhật, hẹn giờ, nhạc, lịch và agent. Thông báo ngắn, âm lượng, ảnh chụp và mã đăng nhập tạm thời được ưu tiên. Hiệu ứng chuyển tuân theo cài đặt chuyển động của Windows. |
| Profiles | Cá nhân, Lập trình, Chơi game, Âm nhạc, Tập trung và Tối giản lưu riêng giao diện, vị trí thanh, thứ tự widget, bo góc, cỡ icon, chế độ ẩn, khoảng trống, chế độ yên lặng và tùy chọn ẩn khi chơi game. Tài khoản, ứng dụng ghim, dữ liệu và chế độ cập nhật dùng chung. |
| Gaming Mode | Hồ sơ **Chơi game** dùng nền đặc, chuyển động êm, tắt thông báo của SmoothX và tự ẩn khi cửa sổ chạm thanh. **Chung → Tạm ẩn khi chơi game** cho phép SmoothX nhường màn hình và tạm ngừng đọc hạn mức AI cùng trạng thái T3 Code khi phát hiện game toàn màn hình. |

## Theo dõi AI và dự án

| AI Dashboard | Developer và Project Launcher |
| --- | --- |
| ![Hạn mức và các phiên đang hoạt động](images/smoothx-widget-ai-vi.png) | ![Dự án, cổng localhost và hai widget JSON](images/smoothx-widget-developer-vi.png) |

1. Trong **Cài đặt → Bảng điều khiển AI**, chọn nguồn Codex hoặc Claude Code. Bấm biểu tượng hạn mức trên thanh để xem từng tài khoản. Những tài khoản được đánh dấu ẩn sẽ không xuất hiện trong bảng.
2. Với bản ghi có hạn mức, SmoothX hiển thị tổng token nếu [Codex](https://github.com/openai/codex/blob/main/codex-rs/protocol/src/protocol.rs) cung cấp. Với [Claude Code](https://code.claude.com/docs/en/statusline), SmoothX cộng token đầu vào và đầu ra, và hiển thị chi phí USD nếu có. Đây là số liệu của phiên được ghi nhận, có thể cũ. SmoothX không suy ra chi phí từ phần trăm hạn mức.
3. Nếu dùng T3 Code, vào **Cài đặt → Thông báo → T3 Code**. Chọn **Khi cần thiết** để xem yêu cầu đang chờ hoặc **Cả khi làm xong** để xem cả agent đang chạy. Bấm tên agent để mở thread. Dấu gạch ngang cho biết thiếu nguồn dữ liệu hoặc bạn đã tắt nguồn đó.
4. Bấm **Lập trình → Cấu hình widget** để tạo và mở thư mục `%LOCALAPPDATA%\SmoothX\widgets`. Sửa [projects.toml](widgets/projects.toml) cho đúng đường dẫn máy bạn rồi bấm **Làm mới**. Mỗi dòng mở thư mục dự án. Nút bên phải mở VS Code nếu tìm thấy ứng dụng. Bấm số cổng để mở trang localhost. Bạn cần khởi động server trước.
5. Để tự viết widget, lưu [build.json](widgets/build.json) cạnh `projects.toml`. Script riêng của bạn có thể thay file JSON khi dữ liệu đổi. SmoothX chỉ đọc thẻ hiển thị, tối đa 16 widget và 8 dự án. Xem [Widget SDK v1 và ví dụ PowerShell](WIDGETS.md) để biết định dạng, giới hạn và cách bật Git cho repo tin cậy.

## Cập nhật ứng dụng và đồng bộ mã nguồn

Trong [Cài đặt → Giới thiệu → Chế độ cập nhật](images/smoothx-settings-about-vi.png), mặc định là **Chỉ thông báo**. Chọn **Tắt** để dừng kiểm tra nền. Chọn **Tự động** để tải và cài bản phát hành ổn định mới hơn từ [SmoothX Releases](https://github.com/phanhuynh2606/SmoothX/releases). SmoothX kiểm tra SHA-256 và phiên bản, trì hoãn cài khi phát hiện game hoặc cửa sổ toàn màn hình, giữ hẹn giờ khi khởi động lại và quay về bản cũ nếu bản mới không khởi động được.

Khi dự án [Smooth](https://github.com/fursonek/smooth) có thay đổi, chạy `python scripts/sync-upstream.py --check` để kiểm tra. Sau đó làm theo [hướng dẫn đồng bộ](../CONTRIBUTING.md#updating-from-smooth) để nhập thay đổi vào một nhánh riêng, xem diff và chạy test. Người dùng SmoothX nhận các thay đổi này sau khi chúng được tích hợp và phát hành trên kênh SmoothX.
