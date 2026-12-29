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

- **Thanh ứng dụng** cho phép sắp xếp widget, chọn hoạt động trên tai thỏ, đặt Dock ở cạnh trái, phải hoặc dưới, bật phóng to icon và chuyển giữa Control Center với cài đặt nhanh.
- Trong **Thanh ứng dụng → Tự động ẩn**, chọn riêng cho **Thanh menu** và **Dock**. Để giữ thanh trên và tự ẩn Dock, chọn **Luôn hiện** ở hàng Thanh menu và **Tự động ẩn** ở hàng Dock. Chọn **Khi vướng cửa sổ** nếu chỉ muốn ẩn khi cửa sổ chạm thanh. Đưa chuột tới cạnh tương ứng để hiện lại.
- **Start và tìm kiếm** gán riêng Start, Spotlight hoặc Launchpad cho nút Start, Win và Win+S. Khi chạy `--try`, Windows vẫn xử lý các phím hệ thống.
- **Hiệu ứng chuyển động** điều chỉnh độ cao, tốc độ và số lần nảy kiểu Mac khi mở ứng dụng. Có thể tắt riêng hiệu ứng nảy, chuyển trang và mở bảng. SmoothX tuân theo tùy chọn chuyển động của Windows.
- **Chỉnh giao diện** cập nhật bản xem trước ngay khi kéo. Dùng Hoàn tác, Làm lại hoặc Đặt lại nhóm hiện tại. Trong Giao diện đã lưu, nhập tên trước khi lưu, nhân bản hay đổi tên. Bấm Áp dụng để ghi cấu hình hoặc Hủy để bỏ bản nháp. Theme chỉ lưu các thuộc tính hiển thị.

Menu ứng dụng đang dùng cần hỗ trợ UI Automation. Một số ứng dụng tự vẽ menu hoặc chạy quyền cao có thể không cung cấp mục nào. Bấm tên ứng dụng để mở menu thanh của SmoothX hoặc thao tác trong cửa sổ gốc.

Live Glass dùng GaussianBlur của Windows Composition, viền phản sáng, ánh sáng theo con trỏ và bóng đổ. Đường render này không hỗ trợ DisplacementMap nên kính dùng nền mờ không biến dạng. Trong **Kính**, tắt phản chiếu theo con trỏ, chỉnh độ mờ, sắc độ, độ đục, viền và bóng. GPU yếu hoặc màn hình DPI cao có thể dùng Wallpaper hoặc Solid để giảm tải. Tắt Transparency effects của Windows sẽ buộc dùng Solid.

## Widget desktop và Custom trong bản dựng thử

Các lựa chọn sau có trong mã nguồn sau bản 1.0.0. Chạy `target\release\smoothx.exe --try` sau khi biên dịch để thử bên cạnh taskbar Windows.

1. Bấm chuột phải lên thanh SmoothX và chọn **Widget desktop**, hoặc vào **Cài đặt → Widget desktop**. Mỗi màn hình đang chạy thanh SmoothX có một thư viện riêng.
2. Chọn **S**, **M** hoặc **L** để thêm đồng hồ, lịch, thời tiết, ghi chú, CPU, bộ nhớ, mạng, pin hoặc nhạc. Các thẻ mặc định tắt. Widget Ghi chú chỉ hiện số lượng. Bấm vào thẻ để đọc hoặc sửa nội dung trong bảng ghi chú.
3. Chọn chủ đề **Màu nhấn**, **Kính** hoặc **Tối giản** để đổi kiểu cho tất cả thẻ. Dùng **Sắp xếp widget** ở đầu thư viện hoặc từ menu chuột phải trên thanh SmoothX để đưa thẻ lên trước các ứng dụng.
4. Kéo thẻ để di chuyển theo lưới. Bấm **S/M/L** ngay trên thẻ hoặc kéo góc dưới bên phải để đổi cỡ. Bấm **✓** để xong. Nhấn **Esc** khi đang kéo để hủy thao tác, nhấn khi đã thả để kết thúc sắp xếp. Bấm phải để về thư viện, chọn **Tắt** để bỏ thẻ.
5. **Bấm xuyên qua widget** chuyển thao tác chuột xuống cửa sổ bên dưới. Chọn **Sắp xếp widget** để tạm chỉnh thẻ ngay cả khi đã bật bấm xuyên. **Thanh ứng dụng → Bấm xuyên vùng trống** áp dụng riêng cho phần trống của thanh menu.
6. Chọn **Cài đặt → Giao diện → Tùy chỉnh → Áp dụng** rồi vào **Thanh ứng dụng → Bố cục**. Thử Thanh liền, Hai góc hoặc Cụm giữa. Kéo đồng hồ, âm lượng, pin hoặc tiện ích tới một trong ba vùng trái, giữa, phải. Đổi bố cục trong cùng một vùng bằng cách kéo tự do chưa được hỗ trợ.

7. Dock chỉ phóng to biểu tượng đang trỏ. Chỉnh độ phóng trong **Thanh ứng dụng**, chỉnh hiệu ứng nảy trong **Hiệu ứng chuyển động**. Các tùy chọn dùng nhiều màn hình nằm trong **Màn hình**. Mở **Giao diện → Chỉnh giao diện** để chỉnh kính, màu, phông chữ và lưu bản nháp bằng **Áp dụng**.

Khi kết thúc sắp xếp, các thẻ nằm dưới cửa sổ ứng dụng. Kích thước và vị trí được lưu theo tên màn hình Windows. Khi thiếu chỗ, ứng dụng tìm chỗ trống gần đầu màn hình. Nếu không còn chỗ, hãy giảm cỡ hoặc tắt bớt thẻ.

### Giao diện MacBook Pro

Chọn **Cài đặt → Giao diện → MacBook Pro → Áp dụng**. Mở **Widget desktop** để chọn thẻ và cỡ S, M hoặc L. Cách sắp xếp thẻ hiện tại được giữ nguyên. Khi một ứng dụng ở phía trước, các thẻ trên cùng màn hình dịu đi nếu Windows cho phép hiệu ứng trong suốt.

- Đồng hồ kim hiển thị thêm giờ số ở cỡ M. Lịch cỡ M và L có lưới tháng, cỡ L đánh dấu ngày có sự kiện.
- Thời tiết cỡ M có dự báo theo giờ, cỡ L có thêm dự báo theo ngày khi có dữ liệu. Nhạc có ảnh bìa và nút chuyển bài tùy theo trình phát. Tắt bấm xuyên để dùng các nút này.
- CPU và mạng có biểu đồ. Pin và bộ nhớ dùng vòng tròn. Ghi chú chỉ hiện số lượng, bấm vào để đọc.
- Thanh trên có menu khi ứng dụng hỗ trợ, nút tìm kiếm Spotlight và nút cài đặt nhanh. Đồng hồ nằm bên phải theo mặc định. Vị trí đồng hồ chung và kích cỡ icon Dock có thiết lập riêng cho preset này.
- Trong SmoothX, thư mục có màu xanh và nhiều định dạng tài liệu có nhãn màu. Icon tùy chỉnh vẫn được ưu tiên. Chuyển preset không thay đổi File Explorer hoặc biểu tượng trên desktop Windows.

### Thanh menu và ứng dụng chạy nền

- Bấm nút **Trung tâm điều khiển** để mở bảng tổng hợp. Nút **Wi-Fi** mở danh sách mạng. Nút **loa** mở âm lượng chung, thiết bị đầu ra và bộ trộn âm thanh từng ứng dụng. Bấm pin để xem nguồn điện.
- Mở **Trung tâm điều khiển → Chạy nền** hoặc bấm phải thanh trên và chọn **Chạy nền**. **Win+B** cũng mở danh sách khi SmoothX quản lý phím Windows. Bấm tên để gửi thao tác bấm biểu tượng khay, bấm **…** để mở tùy chọn của SmoothX, bấm phải trên dòng để gọi trực tiếp menu ứng dụng, bấm ghim để đưa biểu tượng lên thanh.
- Danh sách này hiển thị các biểu tượng khay mà SmoothX nhận được khi thay thế thanh tác vụ. Chọn **Trình quản lý tác vụ** để xem cả những tiến trình không có biểu tượng khay.

### File Explorer của Windows

Dock, menu thanh trên, Spotlight, từ khóa **Finder** và **Win+E** đều mở File Explorer gốc. Bấm phải thư mục xanh trên Dock để mở thư mục thường dùng hoặc các thư mục đã ghim trước đây.

Trong **Cài đặt → Chung → File Explorer**, **Kính** áp dụng Acrylic hoặc Mica lên khung cửa sổ, giữ nội dung sát mép cửa sổ và phối màu thanh bên theo màu nhấn. Chọn **Màu đặc** để dùng lại khung gốc. SmoothX thêm viền bo tròn cho nhóm nút điều hướng, thanh địa chỉ và ô tìm kiếm. Danh sách tệp và khung xem trước giữ độ tương phản gốc. **Ẩn hàng lệnh** thu gọn thêm khoảng cách các dòng ở thanh bên trên bố cục được hỗ trợ. Khi bật Windows 11 File Explorer Styler của Windhawk, hai hiệu ứng của SmoothX tạm dừng.

Bật **Thư mục màu xanh** để thay icon thư mục mặc định trên toàn máy. Windows hỏi quyền quản trị mỗi khi bật hoặc tắt. Không có tệp nào được thêm vào dự án. Các thư mục có icon riêng hoặc hình xem trước có thể vẫn giữ hình cũ. Tắt công tắc này để hoàn nguyên.

**Icon thư mục cá nhân** dùng bộ Liquid Glass cho Desktop, Downloads, Documents, Pictures, Music, Videos, Home, Gallery, This PC, Network, OneDrive cài theo tài khoản và các ổ đĩa cố định. Icon kính là ảnh tĩnh. Icon ổ đĩa có thể che ký hiệu trạng thái của Windows. SmoothX thay dòng `IconResource` mặc định trong tệp `desktop.ini` có sẵn và đặt icon riêng cho Quick access và thanh bên trong Registry của tài khoản hiện tại. Tắt công tắc để khôi phục dòng gốc và gỡ các giá trị icon còn trỏ đến SmoothX. Các thư mục đã đặt icon khác được giữ nguyên.

Để tùy chỉnh riêng một thư mục, bật **Menu đổi icon thư mục** rồi bấm phải một thư mục trong Explorer → **Hiển thị thêm tùy chọn** → **SmoothX · Thay đổi biểu tượng…**. Dùng lại lệnh đó để hoàn nguyên. Thay đổi tạo hai tệp ẩn trong thư mục và vẫn còn khi thoát SmoothX. Xem [phạm vi và cách hoàn tác](explorer-vi.md).

### Bấm xuyên toàn bộ

Nhấn **Alt + Space** để bấm xuyên thanh trên, Dock và widget. Nhấn lại để nhận chuột bình thường. Nếu chỉ widget đang bấm xuyên, nhấn một lần sẽ tắt cả tùy chọn đã lưu trong **Cài đặt → Widget desktop**.

Khi SmoothX giữ phím này, **Alt + Space** thay cho lệnh mở menu cửa sổ của Windows. Nếu phím đang được ứng dụng khác sử dụng, SmoothX giữ thanh trên và Dock nhận chuột. Mở lại SmoothX để vào Cài đặt khi cần.

Khi chạy `--try`, dùng công tắc bấm xuyên trong **Chung** hoặc **Widget desktop** một lần để kích hoạt phím tắt cho phiên đó.

## Genie trong bản dựng thử

Trong **Cài đặt → Hiệu ứng chuyển động → Genie**, chọn **Classic** để cửa sổ thu gọn đều theo dải chữ nhật. Với **Modern**, mép gần Dock thắt lại trước, mép xa còn mở rộng rồi mới cuốn theo. Bản cũ và bản cài mới đều mặc định **Tắt**. Thử **300 ms**, **35 dải** trước khi tăng độ mịn. Thời lượng điều chỉnh được từ 50 đến 2.000 ms và số dải từ 8 đến 96.

- Nếu đang chuyển từ Windhawk, chọn kiểu trong SmoothX trước. Khi mod **macOS Minimize Animation** còn bật trong cấu hình Windhawk tiêu chuẩn, SmoothX tạm dừng Genie. Chỉ cần tắt riêng mod này để thử. Muốn quay lại, chọn **Tắt** ở SmoothX rồi bật lại mod. SmoothX không tự thay đổi Windhawk.
- Thu nhỏ một cửa sổ có biểu tượng trên Dock ở cùng màn hình. Bật **Khôi phục từ Dock** rồi bấm biểu tượng để thử chiều ngược. SmoothX cũng dùng hiệu ứng khi khôi phục cửa sổ đã thu nhỏ từ trình chuyển cửa sổ của SmoothX. Bấm phải biểu tượng Dock và chọn **Tắt Genie cho ứng dụng này** để loại trừ.
- SmoothX dùng hình xem trước do DWM cung cấp. Hiệu ứng tự nhường khi SmoothX tạm ẩn vì trò chơi, khi bật tiết kiệm pin hoặc khi Windows tắt chuyển động. Modern dùng lưới phối cảnh DirectComposition. Nếu không tạo được lưới, SmoothX giữ chuyển động của Modern và vẽ bằng dải chữ nhật. Nếu thiếu biểu tượng đích hoặc DWM từ chối hình xem trước, Windows xử lý thao tác như thường lệ.
- Phiên bản này tập trung vào thu nhỏ và khôi phục. Chưa có Genie cho lần mở ứng dụng đầu tiên, đóng cửa sổ hoặc ẩn ứng dụng xuống khay hệ thống. Khi khôi phục từ Dock, SmoothX giữ hình cuối cho tới khi cửa sổ thực xuất hiện hoặc hết thời gian chờ. Nếu Windows không cho tắt chuyển động của cửa sổ đó, hiệu ứng gốc có thể vẫn hiện.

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

## Âm lịch Việt Nam

Mở **Cài đặt → Bảng chính → Âm lịch Việt Nam** để bật hoặc tắt. Khi giao diện dùng tiếng Việt, lịch âm mặc định bật. Trên Bảng chính, bấm tên tháng để chuyển giữa tuần và tháng. Ngày dương nằm trên, ngày âm nhỏ hơn nằm dưới. Mùng một có cả số tháng. Chọn một ô để xem hai ngày đầy đủ và biết có phải tháng nhuận hay không.

- Bấm một ngày rồi gõ tên sự kiện và giờ. Nếu biết ngày âm, bạn có thể gõ trực tiếp `Giỗ ông 15/8 âm 09:00`. Kiểm tra ngày dương trước khi nhấn Enter.
- Không ghi năm thì SmoothX tìm lần gần nhất từ hôm nay. Ghi rõ năm âm để chọn một năm cụ thể, ví dụ `Trung thu 15/8/2027 âm`. Với tháng nhuận, dùng `Họp họ 1/6/2025 âm nhuận`.
- Sự kiện được lưu một lần theo ngày dương tương ứng. Nếu không ghi giờ, sự kiện kéo dài cả ngày. Lịch chạy ngoại tuyến cho các ngày dương từ năm 1900 đến 2100 theo UTC+7, không cần nhập lịch .ics.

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
