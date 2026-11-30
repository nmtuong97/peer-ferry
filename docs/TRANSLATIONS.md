# Translation guidelines / Hướng dẫn dịch thuật

Initial locales: English (`en`) and Vietnamese (`vi`). English is the canonical technical documentation language; Vietnamese is a maintained equivalent, not a separate feature set. Issues and discussions may use either language.

Ngôn ngữ ban đầu: tiếng Anh (`en`) và tiếng Việt (`vi`). Bản tiếng Anh là tài liệu kỹ thuật tham chiếu; bản tiếng Việt được duy trì tương đương, không phải tập tính năng riêng. Issue và thảo luận có thể dùng một trong hai ngôn ngữ.

## Layout / Bố cục

- Root `README.md` (English) and `README.vi.md` (Vietnamese).
- English policy/technical documents at their conventional root paths; mirrored Vietnamese documents under `docs/vi/`.
- Shared developer instructions and templates can be bilingual in the same file.
- The English [MIT license](../LICENSE) is the authoritative license text.

## Maintenance / Duy trì

Update corresponding translations in the same PR. Preserve code, command names, protocol keys, paths and version strings verbatim; translate surrounding explanations. Check links in both versions. If a translation is delayed, explicitly mark the affected text as outdated.

Cập nhật bản dịch tương ứng trong cùng PR. Giữ nguyên code, tên command, khóa giao thức, đường dẫn và phiên bản; dịch phần giải thích. Kiểm tra link ở cả hai bản. Nếu bản dịch chậm cập nhật, đánh dấu rõ nội dung chưa đồng bộ.

Future UI localization should use stable message identifiers and separate locale resources, with `en` fallback and Unicode/UTF-8 handling. No localized UI is implemented yet.

UI tương lai nên dùng định danh thông điệp ổn định và resource theo locale, fallback về `en` và xử lý Unicode/UTF-8. Chưa triển khai UI đa ngôn ngữ.
