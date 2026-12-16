import translations from "./locales.js";
const english = new Map(
  Object.entries({
    "Squirrel PDF": "Squirrel PDF",
    "میز ویرایش": "PDF workspace",
    "یک PDF را برای خواندن، ویرایش یا امضا اینجا رها کنید.": "Drop a PDF here to read, edit or sign it.",
    "همهٔ ابزارها": "All tools",
    "ابزارهای استودیو": "Studio tools",
    "مشاهدهٔ همه": "See all",
    "تبدیل سند": "Convert",
    "ویرایش و امضا": "Edit & sign",
    "مدیریت اسناد": "Manage documents",
    "ورد به PDF": "Word to PDF",
    "خروجی اکسل": "Excel workbook",
    "خروجی پاورپوینت": "PowerPoint slides",
    "ویرایش متن اصلی": "Edit existing text",
    "ساخت فیلد فرم": "Create form field",
    "امضا با گواهی": "Sign with certificate",
    "مقایسهٔ کل اسناد": "Compare all pages",
    "پردازش چند فایل": "Batch files",
    "ترمیم PDF": "Repair PDF",
    "اگر پنجره پاسخ نمی‌دهد، Microsoft Edge WebView2 Runtime را به‌روز کنید و Squirrel PDF را دوباره باز کنید.":
      "If the window stops responding, update Microsoft Edge WebView2 Runtime and reopen Squirrel PDF.",
    "باز کردن": "Open",
    "ذخیرهٔ کپی": "Save a copy",
    "چاپ • Ctrl+P": "Print • Ctrl+P",
    "جست‌وجو • Ctrl+F": "Find • Ctrl+F",
    ابزارها: "Tools",
    "تغییر پوسته": "Change theme",
    "راهنما و میان‌برها": "Help and shortcuts",
    "بستن سند": "Close document",
    "میز مطالعه": "Reading desk",
    "سندتان را باز کنید، بخوانید و روی آن یادداشت بنویسید.":
      "Open a PDF to read, annotate or sign it.",
    "پردازش روی همین دستگاه": "Processed on this device",
    "فایل PDF را اینجا رها کنید": "Drop a PDF here",
    "انتخاب فایل": "Choose a PDF",
    "دسترسی سریع": "Quick tools",
    "ادغام PDF": "Merge PDFs",
    "ترکیب چند سند": "Combine documents",
    "تصویر به PDF": "Images to PDF",
    "از عکس‌های PNG و JPG": "From JPG or PNG",
    "تشخیص متن": "Recognize text",
    "اسکن فارسی و انگلیسی": "English and Persian OCR",
    "مدیریت صفحات": "Organize pages",
    "استخراج و جابه‌جایی": "Extract or reorder",
    "نوار کناری": "Toggle sidebar",
    "صفحهٔ قبل": "Previous page",
    صفحه: "Page",
    "صفحهٔ بعد": "Next page",
    کوچک‌نمایی: "Zoom out",
    "اندازهٔ واقعی": "Actual size",
    بزرگ‌نمایی: "Zoom in",
    "نمایش کل صفحه": "Fit page",
    "برازش عرض": "Fit width",
    "چرخش نما": "Rotate view",
    "نمای دوصفحه‌ای": "Two-page view",
    "انتخاب و خواندن": "Select and read",
    "برجسته کردن متن": "Highlight",
    قلم: "Pen",
    "افزودن نوشته": "Add text",
    "درج تصویر": "Insert image",
    "امضای دستی": "Draw signature",
    واگرد: "Undo",
    "از نو": "Redo",
    رنگ: "Color",
    اندازه: "Size",
    پایان: "Done",
    "پایان جست‌وجو": "Close search",
    "جست‌وجو در سند": "Find in document",
    قبلی: "Previous match",
    بعدی: "Next match",
    "واژهٔ کامل": "Whole words",
    صفحات: "Pages",
    فهرست: "Contents",
    نشانک‌ها: "Bookmarks",
    نشانک: "Bookmark",
    "حالت مطالعهٔ شب": "Night reading",
    "مشخصات سند": "Document properties",
    بستن: "Close",
    "عملیات انجام نشد": "Operation failed.",
    "مجموع ورودی‌ها باید حداکثر ۲۵۶ مگابایت باشد":
      "The total input size cannot exceed 256 MB.",
    "فایل جدید ذخیره شد": "New file saved.",
    "پیوند خارجی": "External link",
    "نشانی را برای باز کردن در مرورگر کپی کنید.":
      "Copy this address to open it in your browser.",
    "مجوز این عملیات در سند وجود ندارد":
      "This document does not allow that action.",
    "تغییرات ذخیره نشده": "Unsaved changes",
    "تغییرات این سند کنار گذاشته شود؟":
      "Discard your changes to this document?",
    "کنار گذاشتن تغییرات": "Discard changes",
    "حداکثر حجم ورودی ۲۵۶ مگابایت است": "The input size limit is 256 MB.",
    "باز کردن سند…": "Opening document…",
    "رمز درست نیست": "Incorrect password",
    "سند رمزدار است": "Password required",
    "رمز ورود": "Password",
    "باز کردن سند ممکن نشد.": "Could not open this document.",
    صفحهٔ: "Page",
    از: "of",
    "خطا در نمایش صفحهٔ": "Could not display page",
    "فقط نما چرخید. برای ذخیرهٔ چرخش از مدیریت صفحات استفاده کنید.":
      "View rotated. Use Organize pages to save the rotation.",
    "این عنوان مقصد داخلی ندارد": "This heading does not link to a page.",
    "این سند فهرست ندارد.": "This PDF has no table of contents.",
    "نشانک‌های محلی این سند": "Bookmarks on this device",
    حذف: "Remove",
    "پیدا نشد": "No matches",
    "روی صفحه کلیک کنید و بنویسید.": "Click the page and start typing.",
    "متن را انتخاب کنید یا روی صفحه بکشید.":
      "Select text or drag across the page.",
    "برای نوشتن یا طراحی، قلم را روی صفحه بکشید.":
      "Drag on the page to write or draw.",
    "تصویر را جابه‌جا کنید یا اندازهٔ آن را تغییر دهید.":
      "Drag the image or resize it using its handles.",
    "امکان ویرایش این سند وجود ندارد":
      "Editing is unavailable for this document.",
    "درج تصویر انجام نشد": "Could not insert the image.",
    "تصویر JPG یا PNG تا ۳۲ مگابایت انتخاب کنید":
      "Choose a JPG or PNG image up to 32 MB.",
    "با ماوس یا قلم امضا کنید. امضا مانند تصویر درج می‌شود و گواهی دیجیتال ندارد.":
      "Draw with your mouse or pen. This adds an image without a digital certificate.",
    "پاک کردن": "Clear",
    "درج امضا": "Insert signature",
    "ذخیرهٔ سند…": "Saving document…",
    "ادغام فایل‌ها": "Merge files",
    "تشخیص متن صفحه": "Recognize page text",
    "تشخیص متن دسته‌ای": "Batch OCR",
    "چیدمان تصویری": "Page organizer",
    "مقایسهٔ تصویری": "Compare PDFs",
    "پوشاندن ناحیه": "Mask areas",
    "تصاویر در ZIP": "Pages to PNG ZIP",
    "فقط تصویر": "Image-only PDF",
    "استخراج متن سند": "Export text",
    "صفحه به PNG": "Page to PNG",
    رمزگذاری: "Password protection",
    فشرده‌سازی: "Compress PDF",
    "ویرایش مشخصات": "Edit properties",
    "تفکیک به ZIP": "Split to ZIP",
    "متن به Word": "Text to Word",
    "خروجی در فایل تازه ذخیره می‌شود. بازنویسی سند ممکن است اعتبار امضای دیجیتال را از بین ببرد.":
      "Outputs are saved as new files. Changes may invalidate existing digital signatures.",
    "این عملیات ممکن است فهرست، پیوندها، فرم‌های تعاملی و امضای دیجیتال را حفظ نکند. برای حذف امن اطلاعات حساس مناسب نیست.":
      "This operation may discard the outline, links, forms or digital signatures. It does not securely redact sensitive content.",
    "ساخت PDF از عکس‌ها": "Create PDF from images",
    "ادغام فایل‌های PDF": "Merge PDF files",
    "فایل‌ها از بالا به پایین در خروجی قرار می‌گیرند.":
      "Files appear in the output in the order shown.",
    "افزودن فایل": "Add files",
    "ساخت فایل جدید": "Create file",
    پایین: "Move down",
    بالا: "Move up",
    "ساخت سند…": "Creating document…",
    "مجموع حجم ورودی‌ها بیشتر از ۲۵۶ مگابایت است":
      "Combined input size exceeds 256 MB.",
    "تصویر JPG یا PNG انتخاب کنید": "Choose a JPG or PNG image.",
    "تشخیص متن صفحهٔ": "Recognize text on page",
    "زبان متن روی تصویر را انتخاب کنید. نتیجه را پیش از استفاده بررسی کنید.":
      "Choose the language of the text in the image. Review the result for errors.",
    "فارسی و انگلیسی": "Persian and English",
    فارسی: "Persian",
    انگلیسی: "English",
    "شروع تشخیص": "Recognize text",
    "در حال تحلیل تصویر…": "Analyzing image…",
    "مدل تشخیص متن پیدا نشد": "Could not find the OCR model.",
    "٪": "%",
    "متن شناسایی‌شده": "Recognized text",
    "متنی پیدا نشد": "No text found",
    "ذخیرهٔ متن": "Save text",
    "تبدیل متن به Word": "Export text to Word",
    "فقط متن و مرز صفحه‌ها منتقل می‌شود. تصویر، جدول و چیدمان اصلی بازسازی نمی‌شوند.":
      "Only text and page breaks are included. Images, tables and the original layout are omitted.",
    "استخراج متن": "Export text",
    "تهیهٔ خروجی…": "Preparing export…",
    "استخراج صفحهٔ": "Extracting page",
    "متنی پیدا نشد. برای اسکن، تشخیص متن را انتخاب کنید.":
      "No selectable text found. Use Recognize page text for scans.",
    "نسخهٔ PDF": "PDF version",
    دارد: "Yes",
    ندارد: "No",
    "این عملیات برای فایل رمزدار فعال نیست.":
      "This operation is unavailable for password-protected files.",
    "برای سند بزرگ‌تر از ۱۰۰ صفحه ابتدا بازهٔ کوچک‌تری استخراج کنید":
      "For documents over 100 pages, extract a smaller range first.",
    "تفکیک صفحات": "Split pages",
    "هر صفحه به شکل یک PDF جداگانه در فایل ZIP قرار می‌گیرد.":
      "Each page will be saved as a separate PDF in a ZIP file.",
    "ساخت فایل ZIP": "Create ZIP",
    "تفکیک صفحات…": "Splitting pages…",
    مدیریت: "Organize",
    "شمارهٔ صفحه‌ها را به ترتیب دلخواه وارد کنید. فقط صفحه‌های نوشته‌شده در خروجی می‌آیند. برای انتخاب همه، کادر را خالی بگذارید.":
      "Enter pages in the desired order. Only listed pages will be included. Leave blank for all pages.",
    "ترتیب یا بازه (مثلاً 3,1-2)": "Page order or ranges (e.g. 3,1-2)",
    "چرخش ساعت‌گرد در خروجی": "Rotate output clockwise",
    "بدون چرخش": "No rotation",
    "۹۰ درجه": "90°",
    "۱۸۰ درجه": "180°",
    "۲۷۰ درجه": "270°",
    "ذخیرهٔ خروجی": "Save output",
    عنوان: "Title",
    نویسنده: "Author",
    موضوع: "Subject",
    "مشخصات اصلی PDF تغییر می‌کند. فرادادهٔ XMP ممکن است باقی بماند.":
      "This updates the main PDF properties. XMP metadata may remain.",
    "رمزگذاری PDF": "Protect PDF",
    "برای باز کردن کپی به این رمز نیاز دارید. امکان بازیابی رمز در Squirrel PDF وجود ندارد.":
      "You will need the password to open this copy. Squirrel PDF cannot recover it.",
    "حداقل ۸ نویسه": "At least 8 characters",
    "تکرار رمز": "Repeat password",
    "ذخیرهٔ کپی رمزدار": "Save protected copy",
    "رمزها باید یکسان و بین ۸ نویسه و ۱۲۷ بایت باشند.":
      "Passwords must match and be at least 8 characters and at most 127 bytes.",
    "پردازش سند…": "Processing document…",
    "چاپ مجاز نیست": "Printing is not allowed.",
    "چاپ سند": "Print document",
    "هر دسته می‌تواند حداکثر ۱۰۰ صفحه داشته باشد.":
      "Print up to 100 pages at a time.",
    "از صفحه": "From page",
    "تا صفحه": "To page",
    "پیش‌نمایش چاپ": "Print preview",
    "بازهٔ صفحات معتبر نیست.": "Enter a valid page range.",
    "آماده‌سازی چاپ…": "Preparing to print…",
    "آماده‌سازی صفحهٔ": "Preparing page",
    "راهنمای Squirrel PDF ۰٫۹٫۰": "Squirrel PDF 0.9.0 Help",
    "برای شروع، فایل PDF را روی پنجره بکشید. آخرین صفحه و نشانک‌ها روی همین دستگاه ذخیره می‌شوند.":
      "Drop a PDF onto the window to get started. Your last page and bookmarks are saved on this device.",
    "باز کردن سند　 Ctrl+O": "Open a document　 Ctrl+O",
    "جست‌وجو　 Ctrl+F": "Find　 Ctrl+F",
    "ذخیرهٔ کپی　 Ctrl+S": "Save a copy　 Ctrl+S",
    "چاپ　 Ctrl+P": "Print　 Ctrl+P",
    "تغییر بزرگ‌نمایی　 Ctrl و + یا −": "Zoom　 Ctrl and + or −",
    "خروج از ابزار　 Esc": "Exit tool　 Esc",
    "برای حفظ اصل سند، نام تازه‌ای برای خروجی انتخاب کنید. پس از نوشتن با قلم یا افزودن تصویر، پایان را بزنید و کپی بگیرید.":
      "Choose a new file name to preserve the original. After drawing or inserting an image, click Done and save a copy.",
    "نمایش با PDF.js • تشخیص متن با Tesseract • پردازش PDF با Rust و lopdf":
      "PDF.js viewer • Tesseract OCR • PDF processing with Rust and lopdf",
    "سند بدون صفحه است": "The document has no pages.",
    "شمارهٔ صفحه نامعتبر است": "Invalid page number.",
    "شمارهٔ صفحه تکراری است": "Duplicate page number.",
    "این عملیات روی سند رمزدار پشتیبانی نمی‌شود":
      "This action is unavailable for encrypted documents.",
    "صفحه‌ای پیدا نشد": "No pages found.",
    "ساختار صفحات نامعتبر است": "Invalid page structure.",
    "زاویه نامعتبر است": "Invalid rotation angle.",
    "اندازهٔ تصویر مشخص نیست": "Missing image dimensions.",
    "تصویر نامعتبر است": "Invalid image.",
    "رمز باید دست‌کم ۸ نویسه و حداکثر ۱۲۷ بایت باشد":
      "Use at least 8 characters and at most 127 bytes.",
    "تعداد ورودی نامعتبر است": "Invalid number of input files.",
    "داده ناقص است": "Incomplete data.",
    "عملیات نامعتبر است": "Invalid operation.",
    "فایل از قبل فشرده است و کوچک‌تر نشد":
      "The file is already compressed. No smaller copy could be produced.",
    "پسوند یا محتوای فایل نامعتبر است": "Invalid file extension or content.",
    "برای حفظ نسخهٔ قبلی، نام تازه‌ای انتخاب کنید":
      "Choose a different file name to keep the existing file intact.",
    "مسیر نامعتبر است": "Invalid path.",
    "برای تفکیک، ابتدا با مدیریت صفحات یک بازهٔ کوچک‌تر بسازید":
      "Use Organize pages to extract a smaller range before splitting.",
    "حجم صفحات تفکیک‌شده بیش از ۲۵۶ مگابایت است":
      "The split pages exceed 256 MB.",
    "متن برای خروجی Word بسیار بزرگ است":
      "The text is too large for Word export.",
    "فایل PDF معتبر تا ۲۵۶ مگابایت انتخاب کنید":
      "Choose a valid PDF up to 256 MB.",
    "نوع فایل معتبر نیست": "Invalid file type.",
    نام: "File name",
    سازنده: "Producer",
    حجم: "File size",
    "مجوزهای نرم‌افزار": "Software licenses",
    "نمایش روشن": "Light mode",
    "نمایش تیره": "Dark mode",
    "بازیابی پیش‌نویس": "Recovery drafts",
    "برش حاشیه": "Crop margins",
    شماره‌گذاری: "Page numbers",
    واترمارک: "Watermark",
  }),
);
export const languages = {
  en:"English", fa:"فارسی", zh:"简体中文", ru:"Русский", hi:"हिन्दी",
  de:"Deutsch", fr:"Français", es:"Español", ar:"العربية",
};
const supported = code => Object.hasOwn(languages,code) ? code : "en";
let active=supported(localStorage.getItem("squirrel.language"));
function translated(englishText) {
  const clean=englishText.trim();
  const entry=translations[active]?.[clean];
  return typeof entry==="string" ? englishText.replace(clean,()=>entry) : englishText;
}
export function localText(en,fa) {
  if(active==="fa")return fa;
  if(active==="en"||typeof en!=="string")return en;
  return en.replace(/<[^>]*>|[^<]+/g,part=>part.startsWith("<")?part:translated(part));
}
export const language = () => active;
// Only authored text fragments and attribute values are translated.
export const englishTitle = source => english.get(source) ?? source;
export function msg(source) {
  if (active === "fa") return source;
  return source.replace(/[^<>"]+/g, (part) => {
    const clean = part.trim();
    const translated =
      english.get(clean) ?? english.get(clean.replace(/\s+/g, " "));
    return translated === undefined
      ? part
      : part.replace(clean, () => localText(translated,clean));
  });
}
const staticLabels = [];
const walker = document.createTreeWalker(
  document.documentElement,
  NodeFilter.SHOW_TEXT,
);
while (walker.nextNode()) {
  const text = walker.currentNode,
    source = text.data;
  if (english.has(source.trim().replace(/\s+/g, " ")))
    staticLabels.push(() => {
      text.data = msg(source);
    });
}
for (const el of document.querySelectorAll(
  "[placeholder],[title],[aria-label]",
)) {
  for (const attr of ["placeholder", "title", "aria-label"]) {
    const value = el.getAttribute(attr);
    if (value === null) continue;
    staticLabels.push(() => {
      el.setAttribute(attr, msg(value));
      if (attr === "title" && (el.dataset.icon || el.id === "scale"))
        el.setAttribute("aria-label", msg(value));
    });
  }
}
export function localize(lang) {
  active = supported(lang);
  document.documentElement.lang = active;
  document.documentElement.dir = ["fa","ar"].includes(active) ? "rtl" : "ltr";
  for (const update of staticLabels) update();
  const btn = document.getElementById("language");
  document.getElementById("langLabel").textContent=languages[active];
  btn.title=localText("Language","زبان")+" · "+languages[active];
  btn.setAttribute("aria-label", btn.title);
  localStorage.setItem("squirrel.language", active);
  window.ipc?.postMessage("language:" + active);
}
