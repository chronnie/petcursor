# PetCursor 🐱

Mèo và chó sống trên màn hình và chạy theo chuột. Nuôi được tối đa ba con, hình dáng tuỳ ý bạn.

[English](README.md)

![Hai con mèo chạy theo chuột](docs/demo.gif)

## Chúng làm gì

- **Đuổi theo chuột**, tới nơi thì ngồi xuống liếm lông, để yên một lúc thì ngủ.
- **Chơi:** click vào con vật để nó vẫy chân, lộn nhào, lăn hoặc nhảy. Giữ chuột trái để nhấc lên rồi ném.
- **Dỗi:** lắc chuột cạnh nó hoặc ném nó thì nó bỏ chạy và tránh mặt. Click vào con đang buồn để dỗ.
- **Không đè lên nhau:** chúng luôn né nhau, lâu lâu có con chạy một vòng quanh chuột.
- **Không vướng:** click xuyên qua được, trừ đúng thân con vật.

## Tạo con vật của riêng bạn

![Mười hai kiểu mèo và chó có sẵn](docs/pets.png)

Mở **Settings…** từ biểu tượng mèo ở khay hệ thống (Windows) hoặc 🐱 trên thanh menu (macOS, GNOME). Mỗi con chỉnh được:

- **Ngoại hình:** chọn một trong mười hai kiểu trên, hoặc tự phối loài, kiểu lông, ba màu, kiểu tai và độ tròn của mặt.
- **Cỡ** và **tên**.
- **Chỗ đứng:** tự do quanh chuột, luôn ở một phía của chuột, hoặc ở nhà tại một góc màn hình và chỉ chạy ra khi chuột tới gần.

Chỉnh tới đâu thấy ngay tới đó.

![Màn hình cài đặt trên Windows](docs/settings-windows.png)

## Cài đặt

Các link dưới đây luôn tải bản mới nhất. Mọi phiên bản và các thay đổi nằm ở [trang phát hành](https://github.com/chronnie/petcursor/releases).

- **Windows 10/11 (64-bit):** tải [`PetCursor.exe`](https://github.com/chronnie/petcursor/releases/latest/download/PetCursor.exe) rồi mở, không cần cài. Nếu SmartScreen cảnh báo, chọn *More info → Run anyway*.
- **macOS 12 trở lên:** tải và giải nén [`PetCursor-macos.zip`](https://github.com/chronnie/petcursor/releases/latest/download/PetCursor-macos.zip), kéo `PetCursor.app` vào Applications rồi mở. Nếu bị chặn, vào *System Settings → Privacy & Security → Open Anyway*.
- **Linux với GNOME 46 đến 50 (Ubuntu 24.04 đến 26.04):** tải [`petcursor-gnome.zip`](https://github.com/chronnie/petcursor/releases/latest/download/petcursor-gnome.zip) rồi chạy

  ```bash
  gnome-extensions install petcursor-gnome.zip
  ```

  Đăng xuất, đăng nhập lại rồi bật lên:

  ```bash
  gnome-extensions enable petcursor@chronnie
  ```

  Từ đó bạn bật tắt lúc nào cũng được trong app *Extensions*, không cần đăng xuất.

  <details><summary>Chạy ngay mà không cần đăng xuất</summary>

  GNOME chỉ tìm extension mới lúc đăng nhập, nhưng bạn có thể bảo nó nạp ngay:

  1. Cài file zip như trên.
  2. Bấm <kbd>Alt</kbd>+<kbd>F2</kbd>, gõ `lg` rồi Enter để mở Looking Glass, công cụ gỡ lỗi có sẵn của GNOME.
  3. Dán dòng này vào tab *Evaluator* rồi Enter:

     ```js
     Main.extensionManager.lookup('petcursor@chronnie') || Main.extensionManager.loadExtension(Main.extensionManager.createExtensionObject('petcursor@chronnie', Gio.File.new_for_path(GLib.get_user_data_dir() + '/gnome-shell/extensions/petcursor@chronnie'), 2)).then(() => Main.extensionManager.enableExtension('petcursor@chronnie'))
     ```

  4. Bấm <kbd>Esc</kbd> để đóng.

  Chỉ cần làm một lần, lần đăng nhập sau PetCursor tự chạy. Khi cập nhật lên bản mới thì hãy đăng xuất rồi đăng nhập lại.

  </details>

Có cảnh báo là vì chương trình chưa được ký số. Mỗi bản phát hành có kèm `SHA256SUMS.txt` để đối chiếu file tải về.

## Tuỳ chỉnh

Menu ở biểu tượng mèo còn để ẩn hiện từng con. Trên Windows và macOS có thêm mục cho mở cùng máy; trên GNOME thì luôn mở cùng máy.

Cài đặt nằm trong file `settings.txt`, chép sang máy khác dùng được, kể cả khác hệ điều hành: `%APPDATA%\PetCursor` (Windows), `~/Library/Application Support/PetCursor` (macOS), `~/.config/petcursor` (GNOME).

## Riêng tư

PetCursor không kết nối mạng và không thu thập gì. Nó chỉ đọc vị trí chuột và trạng thái nút chuột trái, và chỉ lưu cài đặt của chính nó.

## Nguồn gốc và giấy phép

Mèo cam, hình vẽ và hành vi của mèo là của alexeylovchikov, từ [Eye and Mouse Extended](https://github.com/alexeylovchikov/eye-extended-shell-extension) (GPL-3.0). Các con vật khác, kể cả chó, là bản tô lại và chỉnh hình từ con mèo đó, do PetCursor tự vẽ. PetCursor phát hành theo [GPL](LICENSE) phiên bản 3 trở lên.
