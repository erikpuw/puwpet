# puwpet

<img src="assets/icon.ico" width="96" alt="Biểu tượng puwpet">

[English](README.md) · **Tiếng Việt**

Thú cưng nhỏ chạy theo chuột trên desktop Windows. Có bốn chú mèo và hai chú chó.

![Mèo, chó và các động tác](thiet-ke/thu-cung.png)

## Cài vào máy

Cần Windows 10 hoặc 11.

1. Tải file `puwpet-setup` ở [trang phát hành](../../releases) rồi mở lên.
2. Chọn ngôn ngữ ở góc trên bên phải.
3. Chọn thư mục, lối tắt và có khởi động cùng Windows hay không.
4. Bấm "Cài đặt", rồi bấm "Hoàn tất".

Cài bản mới đè lên bản cũ thì thú cưng và kích thước đã chọn vẫn còn.

Muốn gỡ, mở phần ứng dụng trong Cài đặt của Windows rồi chọn puwpet.

File cài đặt chưa có chữ ký số nên Windows có thể hỏi lại khi mở.

## Cài đặt

Lúc đầu bạn có mèo Xiêm cỡ vừa. Muốn đổi, bấm vào biểu tượng mèo ở góc đồng hồ. Đổi gì thì thú cưng đổi theo ngay.

![Cửa sổ cài đặt](thiet-ke/cai-dat-vi.png)

- Chọn mèo Xiêm, mèo đen, mèo cam, mèo bò sữa, chó Corgi hoặc chó Husky. Hai con chó biết lè lưỡi.
- Chọn cỡ nhỏ, vừa hoặc lớn. Cỡ lớn vẫn gọn cạnh chuột.
- Dùng tiếng Việt, Anh, Trung giản thể, Hàn, Nhật hoặc Thái.
- "Đổi chuột thành dấu chấm" được bật sẵn: mũi tên trắng thành chấm đen nhỏ có vòng trắng. Tắt mục này hoặc thoát puwpet thì mũi tên trở lại.
- Bật "Tô phẳng" nếu thích thú cưng trông như hình vẽ phẳng. Hình trong cửa sổ đổi theo để bạn xem trước.
- Bật "Chạy cùng Windows" nếu muốn thú cưng có mặt mỗi khi mở máy.

## Mèo làm gì

| Khi bạn | Mèo |
|---|---|
| Di chuyển chuột | Đi hoặc chạy theo, rồi dừng cạnh chuột |
| Cuộn chuột | Cuộn tròn và lăn theo chiều cuộn |
| Xoay chuột nhiều vòng, hoặc lắc ngang thật nhanh | Chóng mặt rồi lăn đùng ra |
| Lắc ngang nhẹ | Lim dim mắt, xoay một vòng |
| Bấm chuột trái, phải hoặc giữa | Đặt chân lên chấm, bắn ra mấy vạch nhỏ |
| Giữ chuột trái và kéo | Nhảy vồ lấy chuột như vồ mồi, rồi hai chân trước giữ chặt, hai chân sau chạy theo |
| Để yên chuột | Ngồi xuống, vươn vai, rồi ngủ, chữ zzz bay lên |
| Chờ máy đang bận | Ngồi lắc lư chờ cùng |

Khi bạn chơi game, xem phim hoặc trình chiếu toàn màn hình, mèo tạm ẩn và con trỏ gốc trở lại. Thoát toàn màn hình thì mèo quay lại.

Đứng lại thì thú cưng lắc đuôi. Ngồi xuống thì mèo xếp đuôi, còn chó vẫn quẩy đuôi. Ngồi một lúc, mèo kêu và chó sủa bằng chữ, viết theo ngôn ngữ bạn chọn.

Mèo không cản việc bấm chuột. Bạn vẫn bấm được mọi thứ nằm dưới nó.

Bấm chuột phải vào biểu tượng mèo ở góc đồng hồ để mở cài đặt hoặc thoát.

## Tự đóng gói

Cần Rust. Lệnh này tạo file cài đặt trong `dist`:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package.ps1
```

Muốn chạy thử mà không cài thì dùng `cargo run --release`.

## Giấy phép

puwpet miễn phí theo [giấy phép MIT](LICENSE). Các thư viện đang dùng được ghi trong [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Lời cảm ơn

Ý tưởng thú cưng chạy theo chuột và nhiều động tác được gợi ý từ [PetCursor](https://github.com/DivXPro/PetCursor) và [cat-cursor](https://github.com/brocketdesign/cat-cursor). Hình vẽ và mã của puwpet là của riêng dự án này. Hai dự án kia không liên quan đến puwpet.
