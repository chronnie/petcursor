# PetCursor 🐱

Hai con mèo sống trên màn hình và chạy theo chuột: một con cam, một con tam thể tai cụp.

[English](README.md)

![Hai con mèo chạy theo chuột](docs/demo.gif)

## Mèo làm gì

- **Đuổi theo chuột**, tới nơi thì ngồi xuống liếm lông, để yên một lúc thì ngủ.
- **Chơi:** click vào mèo để nó vẫy chân, lộn nhào, lăn hoặc nhảy. Giữ chuột trái để nhấc lên rồi ném.
- **Dỗi:** lắc chuột cạnh mèo hoặc ném nó thì nó bỏ chạy và tránh mặt. Click vào con mèo buồn để dỗ.
- **Không đè lên nhau:** mèo tam thể luôn né mèo cam, lâu lâu chạy một vòng quanh chuột.
- **Không vướng:** click xuyên qua được, trừ đúng thân mèo.

## Cài đặt

Tải ở [trang phát hành](https://github.com/chronnie/petcursor/releases).

- **Windows 10/11 (64-bit):** tải `PetCursor.exe` rồi mở, không cần cài. Nếu SmartScreen cảnh báo, chọn *More info → Run anyway*.
- **macOS 12 trở lên:** giải nén `PetCursor-macos.zip`, kéo `PetCursor.app` vào Applications rồi mở. Nếu bị chặn, vào *System Settings → Privacy & Security → Open Anyway*.
- **Linux với GNOME 49 (ví dụ Ubuntu 25.10):** cài [Eye and Mouse Extended](https://extensions.gnome.org/extension/3139/eye-extended/) để có mèo cam, sau đó:

  ```bash
  git clone https://github.com/chronnie/petcursor.git
  cd petcursor
  ./gnome/install.sh   # thêm --upright-ears nếu thích tai dựng
  ```

  rồi đăng xuất và đăng nhập lại.

Có cảnh báo là vì chương trình chưa được ký số. Mỗi bản phát hành có kèm `SHA256SUMS.txt` để đối chiếu file tải về.

## Tuỳ chỉnh

Bấm biểu tượng mèo ở khay hệ thống (Windows) hoặc 🐱 trên thanh menu (macOS) để ẩn hiện từng con, đổi cỡ, cho mở cùng máy hoặc thoát. Trên GNOME, dùng công tắc **Cat** của Eye and Mouse Extended, áp dụng cho cả hai con.

## Riêng tư

PetCursor không kết nối mạng và không thu thập gì. Nó chỉ đọc vị trí chuột và trạng thái nút chuột trái, và chỉ lưu cài đặt của chính nó.

## Nguồn gốc và giấy phép

Mèo cam, hình vẽ và hành vi của mèo là của alexeylovchikov, từ [Eye and Mouse Extended](https://github.com/alexeylovchikov/eye-extended-shell-extension) (GPL-3.0). Mèo tam thể là bản tô lại và chỉnh hình từ con mèo đó. PetCursor phát hành theo [GPL](LICENSE) phiên bản 3 trở lên.
