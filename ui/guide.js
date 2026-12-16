// Each guide includes the next action, so people can start from Help.
export function guide({root,t,icon,launch,browser}) {
  const make=(tag,label="")=>{
    const node=document.createElement(tag);
    node.textContent=label;
    return node;
  };
  const guides=[
    ["ocr","scan-text",t("Read a printed scan","خواندن اسکن چاپی"),
      t("Choose a PDF and match the OCR language to the printed page.","سند را انتخاب کنید و زبان تشخیص را مطابق متن چاپی بگذارید."),
      t("Try one page before selecting the entire document.","پیش از انتخاب کل سند، یک صفحه را امتحان کنید."),
      t("Choose text to review and correct the result, or a searchable PDF to preserve the page image. Check handwriting and formulas manually.","برای بازبینی و اصلاح، خروجی متن را انتخاب کنید. برای حفظ تصویر صفحه، PDF قابل جست‌وجو بسازید. دست‌خط و فرمول‌ها را دستی بررسی کنید.")],
    ["board","layout-grid",t("Rearrange or rotate pages","مرتب‌سازی و چرخش صفحه‌ها"),
      t("Open the page organizer and select the pages you need.","چیدمان تصویری را باز و صفحه‌های دلخواه را انتخاب کنید."),
      t("Drag thumbnails into order or rotate the selection.","پیش‌نمایش‌ها را به ترتیب دلخواه بکشید یا صفحه‌های انتخابی را بچرخانید."),
      t("Check the order, then save a new PDF.","ترتیب نهایی را بررسی و یک PDF تازه ذخیره کنید.")],
    ["merge","file-stack",t("Combine several PDFs","ادغام چند سند"),
      t("Select two or more PDF files together.","دو یا چند فایل PDF را هم‌زمان انتخاب کنید."),
      t("Use the arrows to set the order of the files.","با پیکان‌ها ترتیب فایل‌ها را تنظیم کنید."),
      t("Save the combined document under a new name.","سند ترکیبی را با نامی تازه ذخیره کنید.")],
    ["docx","file-text",t("Get editable Word text","دریافت متن قابل ویرایش در Word"),
      t("Check whether you can select text in the PDF.","بررسی کنید که بتوانید متن سند را انتخاب کنید."),
      t("Use text export for editable paragraphs. Scanned pages need OCR first.","برای متن قابل ویرایش، خروجی متنی بگیرید. صفحه‌های اسکن‌شده ابتدا به تشخیص متن نیاز دارند."),
      t("For the original appearance, choose the Word page layout tool. It saves pages as images.","برای حفظ ظاهر صفحه‌ها، ابزار Word با ظاهر صفحه را انتخاب کنید. این گزینه تصویر صفحه‌ها را ذخیره می‌کند.")],
  ];
  const box=make("section");
  box.id="guide";
  const heading=make("h3",t("What would you like to do?","چه کاری می‌خواهید انجام دهید؟"));
  box.append(heading);
  for(const [id,key,title,...steps] of guides) {
    const item=make("details");
    item.name="lesson";
    const summary=make("summary");
    const label=make("span",title);
    icon(label,key);
    summary.append(label);
    const list=make("ol");
    for(const step of steps)list.append(make("li",step));
    const start=make("button",t("Open tool","باز کردن ابزار"));
    start.className="primary";
    start.id="guide-"+id;
    start.onclick=()=>launch(id);
    item.append(summary,list,start);
    box.append(item);
  }
  box.append(make("h3",t("Editor shortcuts","میان‌برهای ویرایشگر")));
  const keys=make("div");
  keys.className="keyGrid";
  for(const [code,name] of [
    ["Ctrl+K",t("Find tools","جست‌وجوی ابزار")],
    ["Ctrl+O",t("Open PDF","باز کردن سند")],
    ["Ctrl+F",t("Find in PDF","جست‌وجو در سند")],
    ["Ctrl+S",t("Save a copy","ذخیرهٔ کپی")],
    ["Ctrl+P",t("Print","چاپ")],
    ["Esc",t("Close or leave edit mode","بستن یا پایان ویرایش")],
  ]) {
    const group=make("div",name);
    const k=make("kbd",code);
    k.dir="ltr";
    group.append(k);
    keys.append(group);
  }
  box.append(keys);
  box.append(make("p",t("Star tools to put them on the editor home page. After a search, press Enter for the first result or use the arrow keys to move between tools.","با ستاره‌دار کردن، ابزارها را به صفحهٔ اصلی ویرایشگر اضافه کنید. پس از جست‌وجو با Enter اولین نتیجه را باز کنید یا با کلیدهای جهت‌نما میان ابزارها حرکت کنید.")));
  if(!browser)box.append(make("p",t("For unfinished changes, open Recovery drafts in the top bar. Keep a saved copy of important changes.","برای تغییرهای ذخیره‌نشده، «بازیابی پیش‌نویس» را در نوار بالا بررسی کنید. تغییرهای مهم را در یک نسخهٔ جدا ذخیره کنید.")));
  const large=make("button");
  large.id="largerText";
  const refresh=()=>{
    const on=document.body.classList.contains("readable");
    large.textContent=t("Larger menu text","نوشته‌های بزرگ‌تر در منوها")+" · "+(on?t("On","روشن"):t("Off","خاموش"));
    large.setAttribute("aria-pressed",String(on));
    icon(large,"type");
  };
  large.onclick=()=>{
    const on=document.body.classList.toggle("readable");
    localStorage.setItem("squirrel.largerText",on?"1":"0");
    refresh();
  };
  refresh();
  root.append(large,box);
}
