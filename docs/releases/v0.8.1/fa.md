<div dir="rtl">

# 🐿️ Squirrel PDF — نسخه پیش‌نمایش 0.8.1

**نرم‌افزاری کوچک، امکاناتی بزرگ.**

🌐 **انتخاب زبان:** [English](en.md) · [فارسی](fa.md) · [简体中文](zh.md) · [हिन्दी](hi.md) · [العربية](ar.md)

[![Download](https://img.shields.io/badge/Download-Windows_x64-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe)

![Rust](https://img.shields.io/badge/Powered_by-Rust-black?logo=rust)
![License](https://img.shields.io/badge/License-MIT-green)
![Version](https://img.shields.io/badge/Version-0.8.1-orange)

---

## 👋 به Squirrel PDF خوش آمدید

Squirrel PDF یک نرم‌افزار سبک، رایگان و متن‌باز برای خواندن و ویرایش فایل‌های PDF در ویندوز است که توسط **Squirrel-Ware** و با زبان برنامه‌نویسی Rust توسعه یافته است.

هدف ما ارائه امکانات خواندن، ویرایش، تبدیل و مدیریت اسناد PDF در یک برنامه کاربردی است.

## ✨ امکانات اصلی

| قابلیت | توضیحات |
| --- | --- |
| 📖 خواندن PDF | مشاهده و پیمایش اسناد PDF |
| 📝 ویرایش PDF | کار با اسناد و اعمال تغییرات |
| 🛠️ ابزارهای اسناد | دسترسی به ۳۹ ابزار مدیریت اسناد |
| 🔍 تشخیص متن آفلاین | استخراج متن فارسی و انگلیسی بدون اینترنت |
| 🎨 استودیو | ابزارهای پیشرفته و اختیاری اسناد |
| 🔄 تبدیل فایل | تبدیل اسناد در قالب‌های پشتیبانی‌شده |
| 🌍 چندزبانه | رابط کاربری با پشتیبانی از چند زبان |
| 💬 ترجمه | ترجمه آنلاین اختیاری با اطلاعات دسترسی کاربر |
| 🔓 متن‌باز | انتشار کد اصلی تحت مجوز MIT |

## 📥 دانلود

| فایل | توضیحات |
| --- | --- |
| 💻 [نصب‌کننده ویندوز ۶۴ بیتی](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe) | نصب‌کننده اصلی با حجم ۴۰٫۶۶ مبی‌بایت |
| 🔐 [فایل SHA256SUMS.txt](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/SHA256SUMS.txt) | هش فایل‌ها برای بررسی صحت دانلود |
| 📦 [بسته سورس Python-bidi](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/python-bidi-0.6.12-source-bundle.zip) | کد منبع تکمیلی وابستگی |

## 🚀 راهنمای نصب

1. نصب‌کننده نسخه Windows x64 را دانلود کنید.
2. هش SHA-256 فایل دانلودشده را بررسی کنید.
3. فایل نصب را اجرا کنید.
4. در صورت نیاز، مؤلفه اختیاری Studio را انتخاب کنید.
5. برنامه Squirrel PDF را اجرا کنید.

⚠️ این نسخه فاقد امضای دیجیتال است و ممکن است ویندوز هشدار ناشر ناشناس نمایش دهد. پیش از اجرا، صحت فایل را بررسی کنید.

## 🛡️ امنیت و بهبودها

- 🔧 ارتقای QPDF از نسخه 12.4.2 به 12.4.3.
- 🐍 استفاده از Python 3.13.17 در Studio.
- 📦 ساخت بسته اختصاصی pikepdf 10.18.4 برای ویندوز.
- 🔐 بررسی هش SHA-256 بسته اختصاصی.
- 🧹 حذف DLLهای قدیمی هنگام ارتقای برنامه.
- 🧪 آزمایش خودکار نصب، ارتقا و حذف برنامه.
- 🔍 تحلیل ایستای کد با CodeQL.
- 🤖 پایش وابستگی‌ها با Dependabot.
- ⚙️ ساخت و آزمایش خودکار در Windows CI.

آزمایش‌های عملکردی و Windows CI موفق بوده‌اند. پس از اصلاح فهرست مجاز فایل‌های مرورگر، هیچ هشدار بازی در CodeQL باقی نماند. هنگام انتشار، Dependabot نیز هشدار بازی نداشت؛ دو هشدار مربوط به وابستگی‌های غیر ویندوزی بسته شدند.

بسته اختصاصی pikepdf توسط Squirrel-Ware ساخته شده و بسته رسمی پروژه اصلی نیست. امکان بازتولید بایت‌به‌بایت آن احراز نشده است.

این نتایج تضمین‌کننده نبود آسیب‌پذیری نیستند. بررسی امنیتی و حقوقی کتابخانه‌های بومی هنوز جامع نیست.

## ⚙️ مشخصات فنی

| مشخصات | مقدار |
| --- | --- |
| 🏷️ نسخه | 0.8.1 Preview |
| 📅 تاریخ انتشار | ۲۴ آذر ۱۴۰۵ |
| 💻 سیستم‌عامل | Windows x64 |
| 🦀 زبان برنامه‌نویسی | Rust |
| 📦 حجم نصب‌کننده | 40.66 MiB |
| 🔨 شماره ساخت | GitHub Actions #76 |
| 🔗 کامیت سورس | `a60a3ab` |
| 🐍 پایتون | 3.13.17 |
| 📚 pikepdf | 10.18.4 — بسته اختصاصی |
| 📄 QPDF | 12.4.3 |
| 🔏 امضای دیجیتال | ندارد |
| 📜 مجوز کد اصلی | MIT |

🔗 [مشاهده جزئیات ساخت شماره ۷۶](https://github.com/Squirrel-Ware/squirrel-pdf/actions/runs/49630359206)

## 🔐 بررسی صحت فایل‌ها

**هش SHA-256 نصب‌کننده:**

`f926fee1a34a4494506ec9839c7122908811ee898278a84c3a2e3228e4eca458`

**هش SHA-256 بسته سورس تکمیلی:**

`90d107e96a193d2b659687103f1fa368757d7847d159e795752a5228c21c2504`

برای بررسی هش نصب‌کننده، دستور زیر را در PowerShell اجرا کنید:

`Get-FileHash .\Squirrel-PDF-0.8.1-Setup-x64.exe -Algorithm SHA256`

## 📜 مجوزها و متن‌باز بودن

کد اصلی Squirrel PDF تحت مجوز MIT منتشر شده است. کتابخانه‌ها و مؤلفه‌های شخص ثالث تابع مجوزهای مربوط به خود هستند.

- 📄 [مجوز MIT](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/LICENSE)
- 📚 [اطلاعیه‌های مجوز شخص ثالث](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/THIRD-PARTY-NOTICES.txt)
- 📦 [آرشیوهای کد منبع](https://github.com/Squirrel-Ware/squirrel-pdf/tree/v0.8.1/third_party/sources)
- ⚖️ [اطلاعات مجوزها](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/third_party/README.md)
- 🔧 [مستندات بسته اختصاصی](https://github.com/Squirrel-Ware/squirrel-pdf/tree/v0.8.1/third_party/wheels)

بسته تکمیلی Python-bidi شامل سورس پروژه اصلی، وابستگی‌های قفل‌شده Rust و فایل‌های مجوز آن‌هاست. تطابق دقیق آن با بسته باینری توزیع‌شده به‌صورت مستقل احراز نشده است.

کاربران می‌توانند مطابق مجوزهای مربوطه، کتابخانه‌های جداگانه نصب‌شده را با نسخه‌های اصلاح‌شده و سازگار جایگزین کنند.

## ⚠️ اطلاعیه نسخه پیش‌نمایش

این نسخه در مرحله پیش‌نمایش قرار دارد و ممکن است دارای اشکالات نرم‌افزاری باشد. امنیت و پایداری کامل تضمین نمی‌شود. از اسناد مهم خود نسخه پشتیبان تهیه کنید.

## 💬 بازخورد و مشارکت

- 🐛 [گزارش اشکال](https://github.com/Squirrel-Ware/squirrel-pdf/issues)
- 💡 [پیشنهاد قابلیت جدید](https://github.com/Squirrel-Ware/squirrel-pdf/issues)
- 🛡️ [گزارش آسیب‌پذیری امنیتی](https://github.com/Squirrel-Ware/squirrel-pdf/security)
- 💻 [مشاهده کد منبع](https://github.com/Squirrel-Ware/squirrel-pdf)
- ⭐ اگر برنامه برایتان مفید است، با ستاره دادن به پروژه از آن حمایت کنید.

---

## 🐿️ Squirrel-Ware

**نرم‌افزاری کوچک، امکاناتی بزرگ.**

ساخته‌شده با Rust، توسعه‌یافته با دقت.

[🏠 صفحه رسمی](https://github.com/Squirrel-Ware) · [📦 نسخه‌ها](https://github.com/Squirrel-Ware/squirrel-pdf/releases) · [↩️ بازگشت به صفحه انتشار](https://github.com/Squirrel-Ware/squirrel-pdf/releases/tag/v0.8.1)

© 2026 Squirrel-Ware

</div>
