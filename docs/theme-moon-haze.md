# Theme Moon Haze ("sương trăng") — kế hoạch (owner duyệt 2026-12-06)

## Nguyên tắc theme (owner chốt)
- Theme giống theme đoạn chat Messenger nhưng tùy biến sâu hơn.
- **Giữ nguyên khung app**: 1 hàng header (logo + trạng thái, 4 tab bên phải, nút ☰ ngoài cùng phải), vị trí các khối, mọi chức năng.
- **Mỗi theme tự đổi**: kiểu nút, khung, thẻ (div), cách vẽ phím/chuột/thẻ hiệu ứng, nền, màu, hiệu ứng (click, hover, chuyển tab) và **animation nền riêng**.
- Ember = vũ trụ rực rỡ; sao rơi + sóng xung kích là animation riêng của Ember.
- Mặc định Ember; đổi theme thì app nhớ cho lần mở sau. Không dùng texture hạt li ti.

## Bộ màu (@heydamir 03 Moon Haze)
#3A404E · #A19E99 · #E1D8C7 · #747883 · #222836 — kem ánh trăng làm màu nhấn, chữ trắng ngà ấm.

## Concept: đêm yên tĩnh bên hồ, sương và trăng
| Phần | Moon Haze |
|---|---|
| Nền | Dải màu xám đá → xám xanh, mặt trăng lớn mờ góc trên phải, các lớp sương trôi rất chậm (animation riêng) |
| Click nền | Gợn sóng lan nhẹ như mặt nước |
| Nút | Viên thuốc bo tròn, mờ như sương, viền mảnh; nút đang chọn sáng kem như mặt trăng, chữ tối |
| Thẻ | Bo góc lớn, viền mảnh kem, nền trong mờ như sương |
| Phím | Tròn mềm như sỏi, ánh trăng chiếu từ trên; bấm có vầng sáng kem |
| Chuột, phím chọn | Nét mảnh màu kem kiểu phác thảo |
| Chuyển tab | Mờ dần chậm, êm (không trượt) |

## Cách làm
- `src/theme.rs`: bảng màu + cờ kiểu vẽ `mist`; mọi chỗ vẽ đọc `t()`.
- Tự soát bằng `--snap-dir` (mọi tab + menu + chuột), 3 vòng chỉnh.
