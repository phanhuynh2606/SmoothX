# Tích hợp SmoothX với File Explorer

Trong **Cài đặt → Chung → File Explorer**, bật hoặc tắt từng hiệu ứng. Khi Windows bật hiệu ứng trong suốt, **Kính** áp dụng chế độ đã chọn trong phần Kính của SmoothX. **Làm mờ trực tiếp** dùng Acrylic, **Hình nền** dùng Mica và **Màu đặc** trả lại khung gốc. Thanh bên lấy màu nhấn theo mức pha màu. Vùng nội dung trải hết chiều rộng cửa sổ, ngay dưới thanh công cụ. Danh sách tệp và khung xem trước giữ độ tương phản gốc của Explorer. **Ẩn hàng lệnh** cũng thu gọn các dòng của thanh bên. Muốn dùng lại các nút sắp xếp và chế độ xem, hãy tắt mục này. Chỉ áp dụng cho bố cục Explorer Windows 11 đã nhận diện. Thoát SmoothX bình thường để trả lại khung cửa sổ. Nếu SmoothX gặp sự cố, đóng rồi mở lại cửa sổ thư mục bị ảnh hưởng.

### Thanh điều hướng

SmoothX dùng Windows UI Automation để đo vị trí ba nhóm điều khiển trong Explorer khi mở cửa sổ hoặc thay đổi kích thước. Lớp viền bo tròn cho phép bấm xuyên và làm sáng vùng dưới con trỏ. Explorer tiếp tục xử lý nhập liệu, kéo thả và phím tắt. Khi ba nhóm chồng nhau hoặc không đo được, SmoothX bỏ qua lớp viền. Chế độ tương phản cao của Windows cũng tắt hiệu ứng kính. Tắt **Kính** để gỡ lớp viền ngay cả khi vẫn muốn ẩn hàng lệnh.

Khi Windhawk bật Windows 11 File Explorer Styler, SmoothX tạm dừng hai hiệu ứng khung. Chế độ chạy thử cũng bỏ qua chúng. Không thay đổi dịch vụ hay cấu hình Windhawk.

Thư mục trên Dock, menu thanh trên và tìm kiếm **Finder** mở File Explorer. Kết quả thư mục và lệnh `smoothx.exe --files "D:\Projects"` mở trực tiếp thư mục được chỉ định. Win+E giữ hành vi gốc. Danh sách ghim cũ trong `file-favorites.txt` vẫn có trong menu Dock.

## Kết quả thử trên Windows 11 build 26300

Khi SmoothX và dịch vụ Windhawk đều ngừng chạy, Explorer vẫn hiển thị một số biểu tượng từ chủ đề cũ. Hai mod Icon Resource Redirect và Windows 11 File Explorer Styler đều tắt. Cấu hình đã lưu của chúng lần lượt là macOS Regular và OS26 Liquid Glass.

| Phép thử | Kết quả |
| --- | --- |
| Đọc nguồn icon ổ dữ liệu bằng `SHGetFileInfoW` | Windows trả về `imageres.dll`. Hình trong This PC vẫn khác ảnh trích từ tài nguyên. |
| Gửi `SHCNE_ASSOCCHANGED` | Icon ổ đĩa trong This PC vẫn cũ. |
| Tra vị trí và chỉ số icon, gọi `SHUpdateImageW` và báo `SHCNE_UPDATEITEM` cho ổ đĩa | Icon ổ đĩa trở về kiểu Windows và giữ nguyên khi mở lại This PC. |
| Làm mới các thư mục đã biết và kiểm tra thanh điều hướng | Một số icon nhỏ vẫn mang kiểu macOS. Cần kiểm tra riêng sau khi Explorer khởi động lại. |

Đánh giá bằng ảnh của chính cửa sổ Explorer. Kết quả trả về từ API đọc icon có thể khác hình người dùng nhìn thấy.

## Icon Liquid Glass cho tài khoản hiện tại

Trong **Cài đặt → Chung → File Explorer**, bật **Icon thư mục cá nhân**. SmoothX lưu ảnh tĩnh trong `%LOCALAPPDATA%\SmoothX\folder-icons` và thay icon mặc định trong các tệp `desktop.ini` có sẵn của sáu thư mục cá nhân. Quick access, Home, Gallery, OneDrive, This PC, Network và ổ đĩa cố định dùng thiết lập trong Registry của tài khoản hiện tại. SmoothX lưu giá trị gốc khi thay icon OneDrive, This PC hoặc Network đã có sẵn. Tắt công tắc để hoàn nguyên các mục còn trỏ tới SmoothX.

Để dùng bộ icon riêng, đặt các tệp ICO trong `%LOCALAPPDATA%\SmoothX\folder-icons\custom` rồi khởi động lại SmoothX. Mỗi tệp tối đa 1 MiB, dùng tên `home`, `gallery`, `cloud`, `desktop`, `downloads`, `documents`, `pictures`, `music`, `videos`, `pc`, `disk` hoặc `network` với đuôi `.ico`. Nên có ảnh 16 px cho thanh bên và 48 px cho Quick access. Đổi tên thư mục `custom` rồi mở lại SmoothX để trở về bộ tích hợp. Thay đổi này chỉ áp dụng cho tài khoản hiện tại.

Icon ổ đĩa áp dụng theo ký tự ổ đĩa. Icon này có thể che ký hiệu ổ khóa của Windows. Trạng thái mã hóa không thay đổi. OneDrive có thể đặt lại icon sau khi cập nhật.

## Thư mục màu xanh trên toàn máy

Công tắc **Thư mục màu xanh** đổi icon mặc định cho mọi tài khoản. Windows yêu cầu xác nhận UAC cho thao tác bật và tắt. Chỉ tiến trình cập nhật icon chạy với quyền quản trị, sau đó thoát. Lựa chọn vẫn giữ sau khi đóng SmoothX.

SmoothX đặt một tệp `folder-blue.ico` trong thư mục `SmoothX` dưới Program Files. Hai giá trị `3` và `4` của `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons` trỏ tới tệp này. Nếu có bộ icon khác, SmoothX từ chối ghi đè. Khi hoàn nguyên, SmoothX chỉ gỡ các giá trị còn trỏ tới icon của mình và chỉ xóa tệp còn nguyên nội dung. Không sửa các thư mục dự án hay icon riêng.

Các thư mục đặc biệt và thư mục có ảnh thu nhỏ có thể dùng hình khác. Nếu Windows vẫn hiện icon đã lưu trong bộ nhớ đệm, hãy đóng rồi mở lại cửa sổ thư mục. Nếu cần, đăng xuất rồi đăng nhập lại sau khi lưu công việc.

## Icon xanh theo thư mục

Bật **Menu đổi icon thư mục** trong phần File Explorer. Bấm phải một thư mục trong Explorer → **Hiển thị thêm tùy chọn** → **SmoothX · Thay đổi biểu tượng…**. Kiểm tra đường dẫn trong hộp xác nhận. Cùng lệnh đó sẽ đề nghị hoàn nguyên nếu icon đã được áp dụng. SmoothX đăng ký lệnh cho tài khoản hiện tại và gỡ khi tắt tùy chọn hoặc thoát bình thường. Không đăng ký khi chạy thử hay dùng hồ sơ di động. Icon vẫn tồn tại khi thoát SmoothX. Hai tệp ẩn `desktop.ini` và `.smoothx-folder.ico` nằm ngay trong thư mục nên có thể được đồng bộ hoặc đưa vào Git. Windows dùng thuộc tính chỉ đọc của thư mục để nhận diện tùy chỉnh. SmoothX ghi lại trạng thái ban đầu trong `desktop.ini`.

Chỉ dùng chức năng này cho các thư mục muốn tùy chỉnh. SmoothX bỏ qua thư mục gốc, liên kết, thư mục hệ thống và các thư mục đã có một trong hai tệp trên. Khi hoàn tác, cả hai tệp phải còn khớp nội dung SmoothX đã tạo. Thử trên Windows 11 build 26300 ở 100% DPI cho thấy [SHChangeNotify](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shchangenotify) với SHCNE_UPDATEITEM đã đủ để đổi qua lại giữa icon vàng và xanh.

## Kiểm tra

- `cargo test -p smooth-shell folder_icon` kiểm tra thiết lập icon, giữ thay đổi của người dùng và khôi phục thuộc tính thư mục.
- Đặt `SMOOTHX_EXPLORER_TEST_HWND` thành HWND của một cửa sổ Explorer chỉ dùng để thử, chạy `cargo test -p smooth-shell live_explorer_roundtrip -- --ignored` để kiểm tra khung kính, vùng ẩn lệnh và hoàn tác. Chụp ảnh cả ba trạng thái để kiểm tra trực quan.
- Cần kiểm tra thêm DPI 150%, nhiều màn hình, đổi tab và các bản Windows khác trước khi bật ẩn hàng lệnh mặc định.
