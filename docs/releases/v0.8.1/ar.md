<div dir="rtl">

# 🐿️ Squirrel PDF — الإصدار التجريبي 0.8.1

**برنامج صغير، إمكانيات كبيرة.**

🌐 **اختر لغتك:** [English](en.md) · [فارسی](fa.md) · [简体中文](zh.md) · [हिन्दी](hi.md) · [العربية](ar.md)

[![Download](https://img.shields.io/badge/Download-Windows_x64-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe)

![Rust](https://img.shields.io/badge/Powered_by-Rust-black?logo=rust)
![License](https://img.shields.io/badge/License-MIT-green)
![Version](https://img.shields.io/badge/Version-0.8.1-orange)

---

## 👋 مرحباً بك في Squirrel PDF

Squirrel PDF هو برنامج خفيف ومجاني ومفتوح المصدر لقراءة وتحرير ملفات PDF على نظام Windows، طورته **Squirrel-Ware** باستخدام لغة Rust.

هدفنا هو جمع أدوات قراءة المستندات وتحريرها وتحويلها وإدارتها في تطبيق واحد سهل الاستخدام.

## ✨ الميزات الرئيسية

| الميزة | الوصف |
| --- | --- |
| 📖 قارئ PDF | قراءة مستندات PDF والتنقل بينها. |
| 📝 تحرير PDF | تعديل مستندات PDF والعمل عليها. |
| 🛠️ أدوات المستندات | الوصول إلى 39 أداة للمستندات. |
| 🔍 التعرف الضوئي دون اتصال | التعرف على النصوص الإنجليزية والفارسية دون إنترنت. |
| 🎨 Studio | أدوات متقدمة واختيارية للمستندات. |
| 🔄 تحويل الملفات | تحويل المستندات بالتنسيقات المدعومة. |
| 🌍 تعدد اللغات | واجهة مستخدم متعددة اللغات. |
| 💬 الترجمة | ترجمة اختيارية عبر الإنترنت باستخدام بيانات اعتماد المستخدم. |
| 🔓 مفتوح المصدر | الكود المصدري الأصلي مرخص بموجب MIT. |

## 📥 التنزيلات

| الملف | الوصف |
| --- | --- |
| 💻 [برنامج تثبيت Windows x64](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe) | برنامج التثبيت الرئيسي — 40.66 MiB |
| 🔐 [SHA256SUMS.txt](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/SHA256SUMS.txt) | قيم التحقق من سلامة الملفات |
| 📦 [حزمة الكود المصدري Python-bidi](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/python-bidi-0.6.12-source-bundle.zip) | الكود المصدري التكميلي للتبعيات |

## 🚀 طريقة التثبيت

1. نزّل برنامج التثبيت Windows x64.
2. تحقق من قيمة SHA-256 للملف.
3. شغّل برنامج التثبيت.
4. اختر تثبيت مكون Studio الاختياري إذا كنت بحاجة إليه.
5. شغّل Squirrel PDF.

⚠️ هذه النسخة غير موقعة رقمياً. قد يعرض Windows تحذيراً بشأن ناشر غير معروف. تحقق من سلامة الملف قبل تشغيله.

## 🛡️ الأمان والتحسينات

- 🔧 تحديث QPDF من 12.4.2 إلى 12.4.3.
- 🐍 تضمين Python 3.13.17 في Studio.
- 📦 حزمة wheel مخصصة من pikepdf 10.18.4 لنظام Windows.
- 🔐 التحقق من SHA-256 للحزمة المخصصة.
- 🧹 إزالة ملفات DLL القديمة أثناء الترقية.
- 🧪 اختبارات آلية للتثبيت والترقية وإلغاء التثبيت.
- 🔍 التحليل الساكن للكود باستخدام CodeQL.
- 🤖 مراقبة التبعيات باستخدام Dependabot.
- ⚙️ عمليات بناء آلية باستخدام Windows CI.

نجحت اختبارات Windows CI والاختبارات الوظيفية. لم يبلغ CodeQL عن تنبيهات مفتوحة بعد إصلاح قائمة السماح بموارد المتصفح. لم تكن هناك تنبيهات Dependabot مفتوحة وقت الإصدار؛ وتم إغلاق تنبيهين يتعلقان بتبعيات غير خاصة بنظام Windows.

تم بناء حزمة pikepdf المخصصة بواسطة Squirrel-Ware، وهي ليست حزمة رسمية من المشروع الأصلي. لم يتم إثبات إمكانية إعادة إنتاجها بشكل مطابق لكل بايت.

لا تضمن هذه النتائج خلو البرنامج من الثغرات الأمنية. مراجعة أمان وتراخيص التبعيات الأصلية ليست شاملة بعد.

## ⚙️ معلومات البناء

| الخاصية | القيمة |
| --- | --- |
| 🏷️ الإصدار | 0.8.1 Preview |
| 📅 تاريخ الإصدار | 15 ديسمبر 2026 |
| 💻 النظام | Windows x64 |
| 🦀 لغة البرمجة | Rust |
| 📦 حجم برنامج التثبيت | 40.66 MiB |
| 🔨 رقم البناء | GitHub Actions #76 |
| 🔗 معرّف الكود المصدري | `a60a3ab` |
| 🐍 Python | 3.13.17 |
| 📚 pikepdf | 10.18.4 — حزمة مخصصة |
| 📄 QPDF | 12.4.3 |
| 🔏 التوقيع الرقمي | غير موقع |
| 📜 ترخيص الكود الأصلي | MIT |

🔗 [عرض عملية البناء رقم 76](https://github.com/Squirrel-Ware/squirrel-pdf/actions/runs/49630359206)

## 🔐 التحقق من سلامة الملفات

**SHA-256 لبرنامج التثبيت:**

`f926fee1a34a4494506ec9839c7122908811ee898278a84c3a2e3228e4eca458`

**SHA-256 لحزمة الكود المصدري التكميلية:**

`90d107e96a193d2b659687103f1fa368757d7847d159e795752a5228c21c2504`

استخدم PowerShell للتحقق من برنامج التثبيت:

`Get-FileHash .\Squirrel-PDF-0.8.1-Setup-x64.exe -Algorithm SHA256`

## 📜 التراخيص والمصدر المفتوح

الكود المصدري الأصلي لبرنامج Squirrel PDF مرخص بموجب MIT. تحتفظ مكونات الجهات الخارجية بتراخيصها الخاصة.

- 📄 [ترخيص MIT](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/LICENSE)
- 📚 [إشعارات تراخيص الجهات الخارجية](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/THIRD-PARTY-NOTICES.txt)
- 📦 [أرشيفات الكود المصدري](https://github.com/Squirrel-Ware/squirrel-pdf/tree/v0.8.1/third_party/sources)
- ⚖️ [معلومات التراخيص](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/third_party/README.md)
- 🔧 [معلومات مصدر الحزمة المخصصة](https://github.com/Squirrel-Ware/squirrel-pdf/tree/v0.8.1/third_party/wheels)

تتضمن حزمة Python-bidi التكميلية الكود المصدري للمشروع الأصلي وتبعيات Rust ذات الإصدارات المثبتة وملفات تراخيصها. لم يتم التحقق بشكل مستقل من تطابقها الدقيق مع حزمة wheel الأصلية الموزعة.

يمكن للمستخدمين استبدال المكتبات المثبتة بشكل منفصل بإصدارات معدلة ومتوافقة، وفقاً لشروط تراخيصها.

## ⚠️ تنبيه بشأن الإصدار التجريبي

هذا إصدار تجريبي مبكر. قد تحتوي بعض الميزات على أخطاء. لا يوجد ضمان كامل للأمان أو الاستقرار. احتفظ بنسخ احتياطية من مستنداتك المهمة.

## 💬 الملاحظات والمساهمات

- 🐛 [الإبلاغ عن مشكلة](https://github.com/Squirrel-Ware/squirrel-pdf/issues)
- 💡 [اقتراح ميزة جديدة](https://github.com/Squirrel-Ware/squirrel-pdf/issues)
- 🛡️ [الإبلاغ عن ثغرة أمنية](https://github.com/Squirrel-Ware/squirrel-pdf/security)
- 💻 [استعراض الكود المصدري](https://github.com/Squirrel-Ware/squirrel-pdf)
- ⭐ إذا أعجبك المشروع، ادعمه بإضافة نجمة على GitHub!

---

## 🐿️ Squirrel-Ware

**برنامج صغير، إمكانيات كبيرة.**

تم بناؤه باستخدام Rust وتطويره بعناية.

[🏠 الصفحة الرسمية](https://github.com/Squirrel-Ware) · [📦 الإصدارات](https://github.com/Squirrel-Ware/squirrel-pdf/releases) · [↩️ العودة إلى صفحة الإصدار](https://github.com/Squirrel-Ware/squirrel-pdf/releases/tag/v0.8.1)

© 2026 Squirrel-Ware

</div>
