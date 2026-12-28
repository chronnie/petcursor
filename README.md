# Mèo desktop 🐱

Hai con mèo sống trên màn hình và chạy theo chuột: một con cam, một con tam thể tai cụp.

![Mèo cam và mèo tam thể](anh/hai-meo.png)

- Chạy theo chuột, tới nơi thì ngồi liếm lông rồi ngủ.
- Click để chơi, giữ chuột trái để nhấc lên và ném, lắc chuột cạnh mèo thì nó dỗi, click để dỗ.
- Mèo tam thể luôn né mèo cam, lâu lâu chạy một vòng quanh chuột.
- Click xuyên qua được, chỉ đúng thân mèo mới nhận chuột.

## Cài

Tải ở trang [Releases](../../releases).

**Windows 10/11 (64-bit):** tải `Meo.exe` rồi mở. File chưa ký số nên SmartScreen sẽ hỏi: *More info → Run anyway*.

**macOS 12 trở lên (Intel và Apple Silicon):** giải nén `Meo-mac.zip`, kéo `Meo.app` vào Applications rồi mở. App chưa được Apple chứng thực nên lần đầu macOS sẽ chặn: vào *System Settings → Privacy & Security → Open Anyway*.

**Ubuntu 25.10 (GNOME 49):** cài mèo cam từ [Eye and Mouse Extended](https://extensions.gnome.org/extension/3139/eye-extended/), tải mã nguồn repo này về, chạy trong thư mục đó:

```bash
./ubuntu/cai.sh          # thêm --tai-dung nếu thích tai dựng
```

rồi đăng xuất và đăng nhập lại.

Trên Windows và Mac, bấm biểu tượng mèo ở khay hệ thống / thanh menu để bật tắt từng con, đổi cỡ, cho mở cùng máy hoặc thoát.

## Riêng tư

App không kết nối mạng, không thu thập gì. Nó chỉ đọc vị trí và trạng thái nút chuột để mèo biết đường chạy. Cài đặt lưu trên máy: `HKCU\Software\Meo` (Windows), `UserDefaults` (Mac).

Bản phát hành được build trên GitHub Actions từ chính mã nguồn này, kèm `SHA256SUMS.txt` để đối chiếu.

## Mã nguồn

| Thư mục | Nội dung |
|---|---|
| `nao/` | Não mèo bằng Rust, không dùng thư viện ngoài |
| `app/` | Vỏ Windows và macOS bằng Rust |
| `ubuntu/` | Extension GNOME cho mèo tam thể (JavaScript, vì GNOME Shell chỉ chạy JS) |
| `core/` | Hình mèo |
| `cong-cu/` | Script tô màu, cụp tai, và kiểm não Rust khớp bản JS |

Thư viện ngoài được giữ ở mức tối thiểu: Windows chỉ dùng `windows-sys` của Microsoft, macOS dùng họ `objc2`. Phiên bản và mã băm khoá trong `Cargo.lock`.

Build: `mac/build.sh` trên Mac. Với Windows xem các bước trong `.github/workflows/build.yml`, hoặc `win/build.sh` để build chéo từ Mac/Linux.

## Nguồn gốc và giấy phép

Mèo cam, hình vẽ gốc và hành vi của mèo là của [Eye and Mouse Extended](https://github.com/alexeylovchikov/eye-extended-shell-extension) (© alexeylovchikov, GPL-3.0). Mèo tam thể là bản tô lại và chỉnh hình từ mèo cam đó. Dự án này phát hành theo **GPL-3.0-or-later**, xem [LICENSE](LICENSE).
