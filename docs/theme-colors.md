# Bảng phân bổ màu theo thành phần (3 theme)

Nguồn: `src/theme.rs` (bảng màu), `src/fx.rs` (nền, animation). Cập nhật 2026-12-06.
% sau mã màu = độ đục (opacity) khi màu là trong suốt.

| Thành phần | Ember | Moon Haze | Moss Light |
|---|---|---|---|
| Nền app | `#0D0E13` + 3 vệt sáng mờ cam `#FF7028` / tím `#A78BFA` / xanh `#288CFF` | Gradient `#3A404E` → `#222836`, ánh trăng `#E1D8C7`, sương `#747883` | Xô thơm `#A7B79C` (25%), ánh giấy `#DFE3D4` góc trên, bóng rêu `#5E765E` góc dưới, vân khắc `#223225` 10% |
| Animation nền | Sao (trắng, xanh, đào, tím) + sao băng `#FFE6CD` | Đom đóm `#ECDE96` | Lá rơi `#DFE3D4` / `#5E765E` / `#223225` |
| Bấm chuột lên nền | Vòng cam `#FF7028` + sóng đẩy sao | Gợn nước kem `#E1D8C7` | Giọt sương `#223225` + gió đẩy lá |
| Khung (card) | `#1A1C26` 75%, viền trắng 7%, bóng đen | `#2C3240` 67%, viền kem `#E1D8C7` 10% | Giấy `#DFE3D4` (0%), viền `#5E765E` 35%, bóng lục rất nhẹ |
| Nút thường | Kính `#3E4358` → `#1C1E29`, viền trắng mảnh | Kính `#5C6272` → `#262B38`, viền trắng mảnh | Giấy `#E8ECE1` (hover `#F4F6EF`), viền `#7C9178` (hover `#5E765E`) |
| Chữ nút thường | `#FFFFFF` | `#D6D0C6` (hover `#F4EEE2`) | `#223225` (hover `#080D09`) |
| Nút / tab đang chọn (CTA) | Kính cam `#803E1E` → `#422014`, viền `#FF8C50`, phát sáng cam | Kính nâu kem `#9C927E` → `#4A4846`, viền `#F0E6CE` | Đặc lục rừng `#223225` (75%), viền `#080D09` (100%) |
| Chữ nút đang chọn | `#FFFFFF` | `#F8F0E0` | `#DFE3D4` |
| Thanh tab | Nền khung + viền khung | Nền khung + viền khung | Nền khung + viền khung |
| Chữ chính | `#E8EBF3` | `#ECE5D8` | `#223225` |
| Chữ phụ, tiêu đề nhỏ, icon | `#82899C` | `#A19E99` | `#5E765E` (50%) |
| Công tắc bật | Rãnh cam `#FF7028`, núm trắng | Rãnh kem `#E1D8C7`, núm `#222836` | Rãnh `#223225`, núm `#DFE3D4` |
| Công tắc tắt | Rãnh `#2E3242`, núm trắng | Viền kem, núm `#A19E99` | Viền `#223225`, núm `#5E765E` |
| Thanh trượt (phần đã kéo) | `#FF7028` | `#E1D8C7` | `#223225` |
| Ô nhập, ô số | `#0C0D12`, viền `#262A37` | `#1E232F`, viền `#464C5C` | `#F0F2EA`, viền `#A7B79C` |
| Dòng được chọn (macro) | Nền `#FF7028`, chữ trắng | Nền `#E1D8C7`, chữ `#222836` | Nền `#223225`, chữ `#DFE3D4` |
| Menu ☰ (hover) | `#2E3242` | `#424857` | `#D0D8C6` |
| Tấm bàn phím | Ngoài `#1B1D25`, viền `#343846`, lòng `#0A0B0F` | Ngoài `#505664` 27%, viền kem 16%, lòng `#141821` 35% | Ngoài `#223225` (75%), lòng `#0E1610` (gần 100%) |
| Phím | Mặt `#282C39` (hover `#363B4D`), sườn `#14161D`, phím 3D | Kính `#4A4F5C` → tối dần, viền trắng mảnh | Đá sáng `#E9ECE1` (hover `#F5F7F0`), sườn `#A7B79C` (25%), phím 3D |
| Phím đang chọn | Viền cam `#FF7028`, mặt pha cam | Viền kem `#E1D8C7` | Viền giấy `#DFE3D4`, mặt pha `#A7B79C` |
| Phím đã đổi chức năng | Viền tím `#A78BFA`, chữ `#E2D8FF` | Viền `#B0A8D4`, chữ `#E2DDF4` | Viền `#7C62B0`, chữ `#543A8C` |
| Ô chọn phím (bảng dưới) | `#2A2E3C`; đang chọn `#5C341E` + viền cam | Kính `#5A6070` 47%; đang chọn `#807A70` + viền kem | `#F0F2EA`; đang chọn `#223225`, chữ `#DFE3D4` |
| Hình chuột | Thân `#14161D`; nút đang chọn `#783E1E` | Thân kính `#5A6070`; nút đang chọn `#807A70` | Thân giấy `#F0F2EA`, viền `#A7B79C`; nút đang chọn `#223225` |
| Trạng thái "Connected" | `#34D399` | `#34D399` | `#1E7846` |
| Lỗi, "Not connected" | `#F87171` | `#F87171` | `#B42828` |

Ghi chú: thanh trạng thái dưới đáy đã bỏ ở mọi theme; lỗi và "Saving to keyboard…" hiện ngay dưới tên app.
