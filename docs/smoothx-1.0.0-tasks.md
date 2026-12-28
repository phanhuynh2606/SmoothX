# SmoothX · Danh sách công việc đến 1.0.0

**Chỉ lập kế hoạch · 60 task theo phiên bản và 6 mục kiểm tra chung.** Bản Windows hiện tại là `0.6.0`. Chưa bắt đầu các công việc dưới đây. Các mốc 0.7, 0.8 và 0.9 dùng để chia việc và kiểm thử. Có thể gom chúng vào một lần phát hành 1.0.0.

**Đích đến** — Chọn một kiểu giao diện gần MacBook trong một lần bấm, chỉnh riêng từng phần, xem thay đổi ngay và quay về bố cục cũ khi cần. Giữ SmoothX là ứng dụng Rust native trên Windows 11.

| Mốc | Kết quả có thể dùng thử | Phụ thuộc |
| --- | --- | --- |
| [0.7.0](#v070) | Menu Bar, tai thỏ, Liquid Glass, ba chế độ chính và công tắc nảy Dock | Cấu hình 0.6.0 và mẫu đã xem |
| [0.8.0](#v080) | Dock tùy biến, animation nảy kiểu Mac, widget và bố cục theo màn hình | Bố cục và vùng tương tác 0.7 |
| [0.9.0](#v090) | Control Center, Spotlight, Launchpad, menu theo ứng dụng | Điểm mở panel, Dock và điều hướng bàn phím |
| [1.0.0](#v100) | Theme Editor, sáu mẫu, đo hiệu năng, kiểm thử nâng cấp, phát hành và [GitHub Pages](#pages) | Các mốc trước đã được nghiệm thu |
| [Kiểm tra chung](#qa) | Đối chiếu từng mốc với bản trước, ghi kết quả ngay trong file này | Áp dụng từ 0.7 |

## Điểm xuất phát và phạm vi

- **Đã có trong code 0.6.0** — Dual Bar, đổi thứ tự widget trong cùng hàng, bốn bảng màu, sáu hồ sơ, Dock phóng to, hoạt động trên nút trung tâm, Ghi chú, Start/Search và Quick Settings. Xem [hướng dẫn sử dụng](SMOOTHX-vi.md) và [kiến trúc](DESIGN.md).
- **Mới có trong demo** — [Bản HTML trên máy](../target/smoothx-checks/design/smoothx.html), [khi rảnh](../target/smoothx-checks/design/liquid-glass.png), [khi chạy hẹn giờ](../target/smoothx-checks/design/liquid-active.png) và [màn hình 3284 px](../target/smoothx-checks/design/liquid-ultrawide.png). Thư mục `target/` bị Git bỏ qua và có thể mất khi dọn build. Các thông số và hành vi cần giữ được ghi ngay bên dưới.
- **Giữ nguyên lựa chọn cá nhân** — Ghi chú vẫn mở được, giữ dữ liệu và thứ tự của năm ghi chú đã chuyển, giữ nguyên bản Windhawk. Lời chào đang ẩn trên thanh và Bảng chính. Nguồn AI và theo dõi agent đang tắt. Đổi mẫu giao diện không được thay đổi những lựa chọn này.
- **Ngoài phạm vi** — Ghi chú riêng tư, nâng cấp Clipboard, Virtual Desktop, tự đổi hồ sơ theo ứng dụng, tự đồng bộ upstream và Backup & Restore. Giữ các chức năng hiện có. Chỉ kiểm tra tương thích với trình cập nhật sẵn có của SmoothX.
- **Giới hạn Windows** — Dùng compositor và API Windows sẵn có. Không nhúng demo HTML vào shell, không chèn code vào ứng dụng khác, không thay file hệ thống. Khi thiếu dữ liệu hoặc tính năng đồ họa, hiển thị phương án khả dụng.

## Các kiểu giao diện cần đạt

| Mẫu | Thanh trên và vùng giữa | Dock |
| --- | --- | --- |
| **MacBook Pro** | Thanh liền sát mép. Tên ứng dụng bên trái, tai thỏ giữa, trạng thái và giờ bên phải | Căn giữa bên dưới, phóng to theo con trỏ và nảy khi mở |
| **Liquid Glass** | Kính nổi, lề đối xứng, hai đầu bo tròn, tai thỏ bám mép trên | Kính cùng tông, viền sáng và bóng mềm |
| **Custom** | Chỉnh từng vùng, bao gồm các bố cục Hai góc, Thanh liền, Cụm giữa | Tùy chỉnh độc lập với thanh trên |
| **Classic** | Thanh liền, không tai thỏ, ít hiệu ứng kính | Bo góc vừa, có vạch phân nhóm |
| **Minimal** | Chỉ giữ giờ, trạng thái cần thiết và hoạt động được chọn | Gọn, có thể tự ẩn |
| **SmoothX** | Giữ kiểu các cụm widget hiện tại và lựa chọn một hoặc hai thanh | Giữ hành vi quen thuộc của 0.6.0 |

Ba mẫu đầu là ưu tiên của 0.7. Các mẫu còn lại dùng chung bộ tùy chỉnh và hoàn thiện ở 1.0. Hồ sơ như Cá nhân hay Chơi game lưu cách dùng. Mẫu giao diện chỉ đặt các thuộc tính hiển thị. Bốn bảng màu Aurora, Glacier, Rose và Onyx vẫn dùng được.

<a id="v070"></a>
## 0.7.0 · Đưa giao diện vào ứng dụng Windows

**Thứ tự** — Chốt cách lưu cài đặt, dựng bố cục, kiểm tra vùng bấm rồi mới hoàn thiện kính và chuyển động. Mục tiêu là người dùng mở đúng `smoothx.exe`, chọn mẫu trong Cài đặt và thấy thay đổi ngay.

### Cài đặt và di chuyển dữ liệu

- [x] **07-01** Ghi nhận bản 0.6.0 làm mốc. Lưu ảnh render với dữ liệu mẫu của thanh đơn, thanh kép và Bảng chính. Ghi lại cách mở Ghi chú, trạng thái lời chào và cài đặt chuyển động để phát hiện hồi quy.
- [x] **07-02** Thêm lựa chọn MacBook Pro, Liquid Glass và Custom vào **Cài đặt → Giao diện**. Cho xem trước, áp dụng và hủy. Khi đọc cấu hình cũ, giữ bố cục cũ cho đến khi người dùng chủ động chọn mẫu.
- [x] **07-03** Tách thuộc tính giao diện dùng chung và thuộc tính theo hồ sơ trong `config.rs` và `profiles.rs`. Kiểm thử chuyển Cá nhân → Chơi game → Cá nhân, thoát và mở lại. Màu, thứ tự widget và lựa chọn trước đó phải trở về đúng giá trị.
- [x] **07-04** Đặt mặc định cho trường mới, kiểm tra giá trị ngoài khoảng, bỏ qua một trường lỗi mà vẫn đọc được phần còn lại. Thử với cấu hình 0.6.0 thiếu toàn bộ trường mới. Không ghi lại file chỉ vì mở màn hình xem trước.

### Menu Bar và tai thỏ

- [x] **07-05** Bố trí ba vùng trái, giữa, phải. Cho chuyển đồng hồ, Ghi chú, CPU, RAM, mạng, âm lượng và pin giữa các vùng. Tách phần hiển thị ngày giờ khỏi nhóm trạng thái để đặt lại độc lập, giữ các thao tác mở panel tương ứng.
- [x] **07-06** Hiện icon và tên ứng dụng đang hoạt động bên trái trong mẫu MacBook Pro. Khi đổi cửa sổ, cập nhật tên mà không làm lệch tâm. Rút gọn tên dài và có cách mở menu SmoothX khi không xác định được ứng dụng.
- [x] **07-07** Thêm thanh chỉnh độ dày, lề hai bên và bán kính hai đầu. Mốc tham khảo của demo là dày 32–52 px, lề mỗi bên 0–120 px, bo 0–24 px, mặc định Liquid Glass lần lượt 40, 18 và 21 px ở 100% DPI. Giới hạn giá trị theo không gian thật và phản ánh giới hạn trên thanh chỉnh.
- [x] **07-08** Tính trước chỗ cho tai thỏ khi mở rộng. Căn giữa theo màn hình, thu gọn số liệu phụ trước khi chúng đè lên giờ hoặc nút bấm. Kiểm tra cả hai đầu thanh ở lề tối đa, đặc biệt các chiều rộng 1051, 1171 và 3284 px.
- [x] **07-09** Vẽ tai thỏ nối với cạnh trên bằng hai vai cong và đáy bo tròn. Cho chỉnh chiều rộng, chiều cao, độ cong và chọn **Tắt / Chỉ khi có hoạt động / Luôn hiện**. Đề xuất bỏ chấm camera giả mặc định. Nếu luôn hiện, phần giữa khi rảnh để trống.
- [x] **07-10** Cho chọn từng nguồn hiển thị gồm nhạc, hẹn giờ, âm lượng, lịch, thông báo và tiến trình tải. Dùng thứ tự ưu tiên hiện có. Hết thông báo ngắn phải trả về hoạt động trước đó. Khi không còn hoạt động, tôn trọng cả chế độ tai thỏ và tùy chọn ẩn lời chào.
- [x] **07-11** Kiểm tra bấm đồng hồ để mở Bảng chính khi tai thỏ ẩn, nút chuyển hoạt động, điều khiển nhạc và hẹn giờ. Vùng bấm phải bám theo phần nhìn thấy khi co giãn. Vùng trống ngoài thanh vẫn cho bấm cửa sổ phía dưới.
- [x] **07-12** Đồng bộ vị trí panel, tooltip, menu chuột phải và vùng chừa chỗ cho cửa sổ phóng to với độ dày mới. Kiểm tra cả Bảng nổi, panel mở rộng tại chỗ và màn hình phụ.

### Kính và phản hồi khi mở ứng dụng

- [x] **07-13** Dùng lại các nền Live, Wallpaper và Solid. Thêm sắc độ, độ mờ, viền sáng, vùng phản chiếu theo con trỏ và bóng cho Menu Bar, Dock và panel. So sánh trên nền sáng, tối và cửa sổ nhiều chữ.
- [x] **07-14** Đánh giá khúc xạ ở dải viền hẹp bằng compositor trên Windows. So sánh ảnh và chi phí GPU với viền sáng đơn giản. Khi không hỗ trợ thì dùng viền và blur. Tắt transparency trong Windows phải cho nền đặc, chữ vẫn rõ.
- [x] **07-15** Thêm công tắc **Nảy khi mở ứng dụng** độc lập với **Phóng to biểu tượng**. Giữ hành vi cũ khi chưa có cài đặt mới. Cho phép bật nảy riêng trong chế độ Êm dịu. Khi Windows tắt animation, luôn tôn trọng lựa chọn hệ thống.
- [x] **07-16** Bổ sung render bằng dữ liệu mẫu cho ba chế độ, trạng thái rảnh và đang chạy hẹn giờ. So sánh với bản demo, sau đó kiểm tra trên ứng dụng native bằng `--try` để xác nhận thực tế vùng bấm và bố cục.

**Nghiệm thu 0.7** — Chọn được ba chế độ trong ứng dụng, bật/tắt tai thỏ và nảy riêng, không hiện lại lời chào, không mất Ghi chú khi đổi kiểu. Đóng mở ứng dụng vẫn giữ lựa chọn. Ghi rõ phần hiệu ứng nào đã chạy bằng compositor và phần nào dùng phương án thay thế.

<a id="v080"></a>
## 0.8.0 · Dock và chuyển động kiểu Mac

**Điểm cần giữ** — `App::starts` và `App::hop` đã theo dõi đến khi có cửa sổ mới hoặc hết số nhịp. `Motion::hop` hiện trả về thời lượng bằng 0 khi chọn Êm dịu. Ở chế độ Nảy nhẹ với tốc độ thường, mỗi nhịp dài 520 ms. Đây là cơ sở để tinh chỉnh và so sánh.

### Dock

- [x] **08-01** Cho đặt Dock dưới, trái hoặc phải. Tách tự ẩn, thời gian hiện lại và vùng chừa chỗ của Dock khỏi Menu Bar. Thử với cửa sổ phóng to và game toàn màn hình.
- [x] **08-02** Mở rộng cỡ icon từ 16–32 lên khoảng đề xuất 16–80 px, giữ được mức 42 px của demo. Tính lại khoảng cách, padding, bán kính, lề và số icon vừa chỗ theo DPI. Luôn có cách truy cập ứng dụng bị tràn.
- [x] **08-03** Cho chỉnh độ phóng đại và phạm vi ảnh hưởng lên icon lân cận. Kiểm tra rê nhanh qua hai đầu, kéo sắp xếp, nhãn và hình xem trước cửa sổ. Icon được bấm phải đúng với hình đang thấy.
- [x] **08-04** Phân vùng ứng dụng ghim, ứng dụng đang mở và nhóm gần đây tùy chọn. Thêm vạch phân cách, tùy chỉnh dấu chấm, màu ứng dụng đang chọn và dấu cần chú ý. Cùng một ứng dụng chỉ xuất hiện một lần.
- [x] **08-05** Thêm lối mở Thùng rác ở cuối Dock, cho phép ẩn. Một lần bấm chỉ mở thư mục. Giữ hoạt động của nút Hiện màn hình nền và menu chuột phải hiện tại.
- [x] **08-06** Cho đổi icon theo ứng dụng, dùng bộ icon hệ thống, đơn sắc hoặc icon do người dùng chọn. Kiểm tra file lỗi, đường dẫn thay đổi và hoàn nguyên icon gốc.

### Animation nảy

- [x] **08-07** Tinh chỉnh một nhịp nảy theo trình tự nhún nhẹ → bật khỏi cạnh Dock → chậm lại ở đỉnh → hạ xuống → nảy phụ thấp hơn → về đúng vị trí. Bóng và dấu đang chạy ở lại mặt Dock. Đổi hướng chuyển động theo cạnh đặt Dock.
- [x] **08-08** Phân biệt mở mới, mở cửa sổ thứ hai, đưa cửa sổ đang chạy lên trước, thu nhỏ và ứng dụng cần chú ý. Chỉ lặp hiệu ứng khởi chạy khi thực sự chờ cửa sổ mới. Chuyển cửa sổ không được gây chuỗi nảy dài.
- [x] **08-09** Cho chỉnh độ cao, tốc độ và giới hạn số nhịp, có nút thử ngay trên icon mẫu. Dùng mốc hiện tại 15 px khi khởi chạy và 6 px khi chuyển cửa sổ để so sánh. Lưu lựa chọn mà không cần khởi động lại.
- [x] **08-10** Dừng lặp khi cửa sổ xuất hiện, khi mở lỗi, hết giới hạn, đổi hồ sơ, tắt hiệu ứng hoặc icon biến mất. Xử lý bấm liên tiếp và mở nhiều ứng dụng cùng lúc. Mỗi ứng dụng chỉ có một chuỗi nảy.
- [x] **08-11** Giữ chuyển động nảy và phóng đại trên hai lớp riêng. Thử cả bốn tổ hợp bật/tắt, chuyển trạng thái Windows Animation Effects giữa nhịp và kéo icon khi đang nảy. Kết thúc phải trả icon về đúng tọa độ và tỷ lệ.
- [x] **08-12** Cho chỉnh riêng chuyển động mở panel, chuyển nội dung, thu/phóng tai thỏ và phản hồi khi bấm. Chạy bằng compositor, hủy chuyển động cũ mượt khi đảo chiều, không tạo vòng vẽ liên tục lúc rảnh.

### Widget và nhiều màn hình

- [x] **08-13** Cho kéo widget giữa các vùng hợp lệ, xem trước vị trí thả, hủy bằng Esc. Với mỗi widget, cho chọn icon, nhãn, màu, dạng gọn hoặc đầy đủ nếu có dữ liệu. Không làm mất tiện ích khi đổi từ hai thanh về một thanh.
- [x] **08-14** Cho dùng cấu hình chung hoặc chỉnh riêng từng màn hình. Thử chuyển màn hình chính, thay đổi DPI, rút rồi cắm lại màn hình. Giữ đường mở Cài đặt trên màn hình còn hoạt động.

**Nghiệm thu 0.8** — Có bản ghi chuyển động từ ứng dụng thật cho mở nhanh, mở chậm, bấm liên tục và tắt animation. Mọi icon trở về vị trí cũ. Không còn lịch hẹn nảy sau khi đã dừng. Kiểm tra trên cả ba cạnh Dock.

<a id="v090"></a>
## 0.9.0 · Các bảng điều khiển và tìm kiếm

Dùng lại dữ liệu, lệnh và quyền truy cập của Quick Settings, Start và Search. Mỗi bảng mới cần có đường quay về giao diện cũ và trả focus cho đúng cửa sổ.

- [x] **09-01** Dựng Control Center từ Quick Settings. Gom Wi‑Fi, Bluetooth, âm thanh, độ sáng, nguồn, chế độ tập trung và điều khiển nhạc thành các ô có thể sắp xếp hoặc ẩn. Hiển thị đúng trạng thái thiết bị.
- [x] **09-02** Mở chi tiết mạng, đầu ra âm thanh và mixer. Độ sáng chỉ tác động lên màn hình đang chọn. Khi thiết bị hoặc API không khả dụng, ẩn điều khiển hoặc mở đúng trang Windows Settings.
- [x] **09-03** Mở Control Center từ cụm trạng thái và phím tắt hiện có khi đã bật. Căn panel theo màn hình được bấm, đóng bằng Esc hoặc bấm ra ngoài, thử cả Dock dọc và toàn màn hình.
- [x] **09-04** Thêm kiểu Spotlight với ô nhập nổi giữa màn hình. Dùng kết quả ứng dụng, cài đặt, file, phép tính và lệnh hẹn giờ từ Search. Tôn trọng tùy chọn tắt tìm file và hiển thị file gần đây.
- [x] **09-05** Hoàn thiện chọn kết quả bằng bàn phím, mở, quay lại và hủy. Thử tiếng Việt có dấu, IME, tên dài, kết quả đến muộn và trường hợp không tìm thấy. Không chạy nhầm kết quả cũ khi gõ nhanh.
- [x] **09-06** Thêm Launchpad dạng lưới từ danh sách ứng dụng hiện có. Cho tìm, chuyển trang, sắp xếp, ghim và mở bằng chuột hoặc bàn phím. Đổi số cột theo diện tích thật. Giữ các ứng dụng đã ghim trong Start.
- [x] **09-07** Cho chọn mở Start hiện tại, Spotlight hoặc Launchpad từ vị trí được hỗ trợ. Phát hiện trùng phím tắt và cho trả phím về Windows. Kiểm tra phím Windows, Win+A, Win+S và Alt+Tab theo cấu hình người dùng.
- [x] **09-08** Thử đọc menu ứng dụng đang hoạt động qua API công khai khi có hỗ trợ. Chỉ hiện lệnh có thể gọi đúng trên cửa sổ hiện tại. Khi ứng dụng không cung cấp menu, giữ tên ứng dụng và menu SmoothX. Kiểm tra đổi focus trước lúc thực thi.
- [x] **09-09** Đồng bộ giao diện Bảng chính, Ghi chú, thông báo và menu ngữ cảnh với mẫu đang dùng. Kiểm tra chữ dài, độ tương phản, thanh cuộn, soạn nhiều dòng và lưu bằng Ctrl+Enter trên dữ liệu mẫu.

**Nghiệm thu 0.9** — Mở, dùng và đóng từng bảng bằng chuột lẫn bàn phím. Thử trên ứng dụng có và không có menu truy cập được. Không giữ phím hoặc focus sau khi đóng, không kích hoạt lại các nguồn dữ liệu đã tắt.

<a id="v100"></a>
## 1.0.0 · Theme Editor, hiệu năng, phát hành và GitHub Pages

### Tùy chỉnh trực tiếp

- [x] **10-01** Hoàn thiện thư viện sáu mẫu ở đầu tài liệu. Cho xem trước từng mẫu bằng dữ liệu giả. Chuyển qua lại không làm mất mẫu Custom hoặc thay đổi dữ liệu, phím tắt và thiết lập quyền riêng tư.
- [x] **10-02** Tổ chức Theme Editor theo phần đang chỉnh gồm Menu Bar, Dock, tai thỏ, kính và bóng, màu và font, animation, widget và panel. Dùng chung các thanh chỉnh đã có trong Cài đặt để hai nơi luôn cho cùng kết quả.
- [x] **10-03** Cho chỉnh màu nhấn, màu chữ, font, cỡ và độ đậm theo thành phần. Tách độ mờ, sắc độ, viền, màu bóng, độ lan và hướng bóng. Thử chữ tiếng Việt, font thiếu ký tự và Windows tắt transparency.
- [x] **10-04** Thêm Live Preview, hoàn tác, làm lại, đặt lại từng nhóm, hủy và áp dụng. Thử đóng editor khi đang kéo thanh chỉnh, chuyển hồ sơ giữa chừng và khi file đang bị khóa. Cấu hình hợp lệ trước đó phải còn dùng được.
- [x] **10-05** Lưu, nhân bản, đổi tên, chọn và xóa mẫu cá nhân có xác nhận. Xử lý trùng tên, xóa mẫu đang dùng và đổi hồ sơ. Mẫu chỉ mang thông tin giao diện.
- [x] **10-06** Kiểm tra mẫu do người dùng tạo trên màn hình khác độ phân giải. Khi kích thước vượt chỗ trống, co bố cục vừa màn hình và giữ thông số gốc để khôi phục khi có đủ chỗ.

### Hiệu năng và độ ổn định

- [x] **10-07** Đo lại 0.6.0 và bản dự kiến phát hành trên cùng máy, cùng cấu hình, số màn hình và chế độ chạy. Đo riêng SmoothX cũ, MacBook Pro và Liquid Glass. Ghi Private Working Set, Private Bytes, CPU và GPU, tách tiến trình chính và tiến trình giám sát.
- [x] **10-08** Đo khi rảnh, khi rê Dock, khi nảy nhiều icon, mở panel và chạy game. Ghi thời gian khung hình và số lần giật nếu công cụ hỗ trợ. Kiểm tra bộ nhớ sau nhiều lần đổi mẫu và đóng hết panel.
- [x] **10-09** Loại bỏ lịch hẹn thừa, giải phóng layer và cache không còn dùng. Chỉ cập nhật phần đang hiển thị. So sánh chi phí Live, Wallpaper và Solid. Khi thu thập AI tắt, không được có lượt đọc nền của các nguồn đó.
- [x] **10-10** Kiểm tra thoát bình thường, tiến trình gặp lỗi, Explorer khởi động lại và chuyển chế độ thay taskbar. Xác nhận Windows taskbar và phím tắt được trả lại. Thực hiện thử lỗi trong phiên cô lập.

### Nâng cấp và phân phối

- [x] **10-11** Sửa thông báo kiểm tra cập nhật. Phân biệt đã có bản mới, đang ở bản mới nhất, chưa có release phù hợp và không liên hệ được GitHub. Thử cả trường hợp thiếu file hoặc thông tin xác minh để tránh báo nhầm “Đây là phiên bản mới nhất”.
- [x] **10-12** Kiểm thử nâng cấp từ 0.6.0 bằng dữ liệu mẫu, cả khi chưa từng chạy phiên bản trung gian. Kiểm tra ba chế độ cập nhật hiện có, xác minh SHA-256, trì hoãn lúc toàn màn hình, lỗi tải, phục hồi khi bản mới không khởi động và giữ trạng thái hẹn giờ.
- [x] **10-13** Cập nhật hướng dẫn bằng tiếng Việt, README, ảnh từ bản native và CHANGELOG. Mô tả rõ khả năng hỗ trợ menu Windows, điều kiện dùng Live Glass, giới hạn phần cứng và cách bật/tắt từng hiệu ứng.
- [x] **10-14** Đồng bộ số phiên bản thực phát hành trong `Cargo.toml`, các package liên quan trong `Cargo.lock` và mục tương ứng trong `CHANGELOG.md`. Đối chiếu `--version`, Windows File Properties và **Giới thiệu** trên chính file release. Nếu chỉ phát hành 1.0.0, không tạo tag trung gian.
- [x] **10-15** Khi được phép phát hành, xác nhận CI xanh trên đúng commit, tạo tag `v1.0.0` tại repo SmoothX và kiểm tra workflow release. Kiểm tra `smoothx.exe`, `SHA256SUMS.txt`, ghi chú phát hành và thử cập nhật từ bản cũ trong môi trường thử. Ghi link release, commit và kết quả vào hàng 1.0 bên dưới.

<a id="pages"></a>
### Landing Page trên GitHub Pages

GitHub Pages đã bật ở chế độ GitHub Actions. Khi lập kế hoạch, `https://phanhuynh2606.github.io/SmoothX/` trả về 404 và repo chưa có workflow deploy trang. Có thể chuẩn bị và thử trang trước khi phát hành ứng dụng ở 10-15.

- [x] **10-16** Thiết kế Landing Page theo phong cách macOS Liquid Glass. Đặt phần giới thiệu SmoothX cho Windows 11, nút **Thử demo** và **Tải xuống** ở đầu trang. Kiểm tra bố cục trên điện thoại, desktop và màn hình ultrawide, kể cả khi trình duyệt không hỗ trợ blur.
- [x] **10-17** Dựng demo tương tác cho cả sáu mẫu giao diện. Cho đổi theme, mở rộng tai thỏ, rê để phóng to Dock và bấm icon để thử animation nảy. Hỗ trợ cảm ứng, bàn phím và `prefers-reduced-motion`. Chỉ dùng dữ liệu mẫu và lưu tài nguyên demo trong Git để trang hoạt động trên bản clone mới.
- [x] **10-18** So sánh SmoothX, Smooth gốc và Windhawk kèm mod Mac Island & Dock theo giao diện, tùy chỉnh và tài nguyên. Ghi phiên bản, cấu hình, quy trình đo và phạm vi tiến trình. Chỉ đặt số liệu cạnh nhau khi đo cùng điều kiện, ghi rõ phần chưa đo.
- [x] **10-19** Cho nút **Tải xuống** tự lấy bản stable mới nhất từ GitHub Releases của `phanhuynh2606/SmoothX`. Hiện phiên bản, liên kết `smoothx.exe` và `SHA256SUMS.txt` cùng tag. Nếu chưa có release, thiếu file hoặc API lỗi, báo đúng trạng thái và dẫn tới danh sách Releases để tránh link tải hỏng.
- [x] **10-20** Đưa hướng dẫn cài đặt, tùy chỉnh Menu Bar, tai thỏ, Dock và animation lên trang. Dùng lại tài liệu và ảnh ở 10-13, liên kết Changelog và mã nguồn. Gắn nhãn rõ những gì mới có trong demo để người dùng biết bản tải về hỗ trợ gì.
- [x] **10-21** Thêm `.github/workflows/pages.yml` để kiểm tra trang trên pull request và tự deploy khi thay đổi website được đưa vào `main`. Chỉ xuất bản tài nguyên website. Kiểm tra trang chủ, ảnh, CSS, JavaScript và liên kết dưới đường dẫn `/SmoothX/`. Ghi URL trang và lần deploy thành công vào bảng tiến độ.

**Nghiệm thu 1.0** — Bản cài mới và bản nâng cấp đều mở được, chọn mẫu, chỉnh, lưu và khôi phục được sau khi mở lại. Phân biệt rõ bản build local, bản qua CI và bản đã công bố trên GitHub Releases. Mở GitHub Pages khi chưa đăng nhập phải nhận HTTP 200, thử được demo và tải đúng file của bản stable mới nhất sau khi phát hành.

<a id="qa"></a>
## Kiểm tra chung và ghi nhận tiến độ

Chỉ đánh dấu hoàn tất sau khi đã kiểm tra tiêu chí trên dòng tương ứng. Nếu thiếu phần cứng, ghi rõ mục chưa kiểm tra ở bảng cuối. Ảnh render giúp đối chiếu hình dáng. Phím tắt, tương tác và animation cần kiểm tra với ứng dụng thật.

- [x] **QA-01** Với mỗi mốc, thêm test cho logic mới và lỗi đã sửa. Chạy các bước tương ứng trong [CI](../.github/workflows/ci.yml) gồm fmt, clippy với `-Dwarnings`, test workspace, các kiểm tra hiện có và build release với lockfile. Ghi cả số test bị bỏ qua.
- [x] **QA-02** Kiểm tra bản dịch trong 16 ngôn ngữ hiện có, ưu tiên tiếng Việt và tiếng Anh. Dùng `--render` với dữ liệu giả để phát hiện tràn chữ. Kiểm tra tên điều khiển trong UI Automation, thứ tự focus, thao tác bằng phím và Esc.
- [x] **QA-03** Chạy thử với `--try` và `SMOOTHX_HOME` riêng để tránh sửa cấu hình đang dùng. Dùng `SMOOTHX_TEST=1` cho test tự động phù hợp. Kiểm tra thay taskbar và phím hệ thống trong phiên Windows riêng vì `--try` không chiếm phím hay ẩn taskbar.
- [x] **QA-04** Kiểm tra 1366×768, 1920×1080, ultrawide 3284 px, màn hình phụ và DPI 100%, 125%, 150%, 200%. Bao gồm giao diện sáng/tối, một thanh/hai thanh, cửa sổ chạm cạnh, toàn màn hình và chuyển màn hình chính.
- [x] **QA-05** Dùng năm ghi chú mẫu có Unicode và nhiều dòng để so sánh trước/sau nâng cấp. Thử sửa, lưu, xóa có xác nhận, mở lại và ẩn widget. Không dùng ghi chú cá nhân trong ảnh, fixture hay log. Kiểm tra lời chào vẫn ẩn và AI vẫn tắt sau mỗi lần đổi mẫu.
- [x] **QA-06** Đối chiếu số phiên bản của file đang chạy với bản vừa build và ghi rõ đường dẫn. Tách kết quả render, chạy thử, kiểm thử trên máy thật và release. Không dùng ảnh demo để đánh dấu chức năng native đã hoàn thành.

### Cách đọc số đo hiệu năng

Làm nóng 15 giây, lấy ít nhất 60 mẫu cách nhau một giây. Ghi trung bình, khoảng dao động, trạng thái nguồn điện, độ phân giải, cấu hình widget và việc có dùng `--try` hay không. Đợi build xong rồi mới đo.

Lần đo tham khảo trước đây của bản thử SmoothX là **14,97 MiB Private Working Set** và **23,24 MiB Private Bytes**. Máy khi đó dùng thanh kép, năm ghi chú mẫu và các nguồn AI tắt. Cả hai lần đo trước đều tắt AI trong cấu hình thử, nên không thể quy phần chênh lệch cho AI. Mốc mong muốn khi rảnh là 10–12 MiB RAM riêng, dưới 20 MiB Private Bytes và dưới 0,2% CPU. Đây là mục tiêu để đánh giá, chưa phải kết quả hay điều kiện phát hành đã chốt.

### Bản đồ mã nguồn

| Nhóm việc | Điểm bắt đầu |
| --- | --- |
| Cấu hình, mẫu và hồ sơ | [config.rs](../crates/core/src/config.rs), [profiles.rs](../crates/core/src/profiles.rs), [settings.rs](../crates/shell/src/views/settings.rs) |
| Bố cục, vùng bấm và panel | [layout.rs](../crates/shell/src/layout.rs), [overlay.rs](../crates/shell/src/overlay.rs), [input.rs](../crates/shell/src/input.rs) |
| Kính, tai thỏ và Dock | [glass.rs](../crates/compose/src/glass.rs), [painter.rs](../crates/compose/src/painter.rs), [bar.rs](../crates/shell/src/views/bar.rs), [state.rs](../crates/shell/src/state.rs) |
| Vòng đời nảy và chuyển động | [app.rs](../crates/shell/src/app.rs), [acts.rs](../crates/shell/src/acts.rs), [surface.rs](../crates/shell/src/surface.rs), [motion](../crates/motion/src/lib.rs), [play.rs](../crates/compose/src/play.rs) |
| Control Center, Spotlight và Launchpad | [quick.rs](../crates/shell/src/views/quick.rs), [search.rs](../crates/shell/src/search.rs), [start.rs](../crates/shell/src/views/start.rs) |
| Kiểm thử và phục hồi Windows | [render.rs](../crates/shell/src/render.rs), [uia.rs](../crates/shell/src/uia.rs), [guard.rs](../crates/shell/src/guard.rs), [taskbar.rs](../crates/platform/src/taskbar.rs) |
| Phiên bản và cập nhật | [Cargo.toml](../Cargo.toml), [release.rs](../crates/core/src/release.rs), [update.rs](../crates/shell/src/update.rs), [workflow phát hành](../.github/workflows/release.yml) |

### Theo dõi thực hiện

| Mốc | Tiến độ ban đầu | Bản build, kết quả và bằng chứng | Còn vướng |
| --- | ---: | --- | --- |
| 0.7.0 | 16/16 | Nghiệm thu nội bộ xong (`target/fast/smoothx.exe`), 300 test qua (3 ignored), 39 PNG + 6 lượt `--try` UIA; compositor chạy `GaussianBlur`/tint/rim/glint/shadow (`DisplacementMap` không hỗ trợ `0x80070057` → fallback viền sáng + blur, Solid khi tắt transparency); Notes/greeting/AI nguyên vẹn | Chưa có monitor phụ vật lý & đo A/B GPU refraction (không hỗ trợ) |
| 0.8.0 | 14/14 | Nghiệm thu nội bộ xong (`target/fast/smoothx.exe`), 313 test qua (3 ignored), 3 cạnh Dock + 16–80 px overflow + custom icon + trace nảy thật 3 cạnh về `offset=(0,0) scale=(1,1) active=0 pending=false` + kéo widget Esc + override đa màn hình; Notes/greeting/AI nguyên vẹn | Chưa hotplug phần cứng đa màn hình thật & đo profiler idle |
| 0.9.0 | 9/9 | Nghiệm thu nội bộ xong (`target/fast/smoothx.exe`), 320 test qua (3 ignored), 22 PNG + 3 lượt `--try` (Control Center + mixer, Spotlight tiếng Việt + chống kết quả cũ, Launchpad phân trang, UIA menu ứng dụng + fallback, Ctrl+Enter 5 Notes + Esc trả focus); Notes/greeting/AI nguyên vẹn | Chưa thử brightness phần cứng, đa màn hình vật lý & IME Việt thật |
| 1.0.0 | 21/21 | Đã merge PR #1 vào `main` (`e2d476f4`), CI xanh (run `52368405910`), phát hành duy nhất tag `v1.0.0` (run `52368416298`, [Release v1.0.0](https://github.com/phanhuynh2606/SmoothX/releases/tag/v1.0.0), SHA-256 `63edf3ca2d309637b8f70ed87a3b4e9234e6ace8477ed96392f941fd28ae19be`) và deploy [GitHub Pages](https://phanhuynh2606.github.io/SmoothX/) (run `52368405887`, HTTP 200); đã tải về, xác minh SHA-256, cài đặt và kiểm tra chạy thật trên máy | — |
| Kiểm tra chung | 6/6 | `fmt`, `clippy -Dwarnings`, `cargo test` (**333 passed, 0 failed, 3 ignored**), `test_sync_upstream.py`, `check_pages.py`, 36 render đa độ phân giải/DPI/16 locale, fixture nâng cấp & 5 Notes nguyên SHA-256 | Chưa thử hotplug/game/Explorer thật trên phiên cô lập ngoài test logic |
