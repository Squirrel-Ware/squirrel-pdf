// The launcher and the editor home page share these bilingual descriptions.
const descriptions = {
  board: ["pages","Drag page previews to reorder, rotate or remove pages.","پیش‌نمایش‌ها را بکشید تا صفحه‌ها را مرتب، حذف یا بچرخانید.","move delete sort چرخش حذف ترتیب"],
  assemble: ["pages","Type page numbers to extract or reorder a range.","با وارد کردن شماره‌ها، صفحه‌ها را جدا یا مرتب کنید.","select انتخاب بازه"],
  merge: ["pages","Combine several PDFs in the order you choose.","چند PDF را به ترتیب دلخواه به یک سند تبدیل کنید.","join unite اتصال چسباندن ترکیب"],
  split: ["pages","Get a separate PDF for each page in a ZIP file.","هر صفحه را به‌صورت یک PDF جدا در فایل ZIP بگیرید.","جدا کردن تقسیم"],
  crop: ["pages","Trim the visible margins. Hidden content stays in the file.","حاشیه‌ها را پنهان کنید. محتوای آن‌ها در فایل می‌ماند.","cut برش"],
  numbers: ["pages","Add page numbers to a new copy of the PDF.","روی صفحه‌های نسخهٔ جدید شماره بگذارید.","pagination شماره صفحه"],
  images: ["convert","Turn JPG or PNG images into one PDF.","عکس‌های JPG یا PNG را به یک PDF تبدیل کنید.","jpeg photo عکس تصویر"],
  png: ["convert","Save the current page as a PNG image.","صفحهٔ فعلی را به شکل عکس PNG ذخیره کنید.","photo عکس"],
  pngzip: ["convert","Export selected pages as PNG images in a ZIP file.","عکس PNG صفحه‌های دلخواه را در یک ZIP بگیرید.","photos عکس"],
  docx: ["convert","Copy selectable text into an editable Word file without the layout.","متن قابل انتخاب را بدون صفحه‌آرایی به ورد قابل ویرایش ببرید.","docx تبدیل ورد"],
  wordLayout: ["convert","Keep the page design in Word as images. Text stays in the images.","ظاهر صفحه‌ها را به شکل عکس در ورد حفظ کنید. متن قابل ویرایش نیست.","docx قالب"],
  importDocx: ["convert","Create a PDF from DOCX text, tables and images. Layout may change.","از متن، جدول و عکس‌های ورد PDF بسازید. چیدمان ممکن است عوض شود.","word"],
  xlsx: ["convert","Arrange PDF text into Excel rows and columns. Check the cell boundaries.","متن را در سطرها و ستون‌های اکسل بچینید. مرز سلول‌ها را بررسی کنید.","xlsx spreadsheet جدول"],
  pptx: ["convert","Make one image slide per page with text in the speaker notes.","هر صفحه را به اسلاید تصویری با متن در یادداشت سخنران تبدیل کنید.","pptx powerpoint پاور پوینت"],
  html: ["convert","Turn local HTML text into a PDF without scripts or styling.","از متن فایل HTML محلی، بدون اسکریپت یا سبک صفحه، PDF بسازید.","web وب"],
  ocr: ["read","Read printed Persian or English scans. Handwriting may be inaccurate.","متن چاپی اسکن فارسی یا انگلیسی را بخوانید. دست‌خط ممکن است اشتباه خوانده شود.","ocr searchable scan دست نویس عکس جستجو پذیر تشخیص متن"],
  text: ["read","Save selectable text as TXT. For scanned pages, use Batch OCR.","متن قابل انتخاب را در TXT ذخیره کنید. برای اسکن، تشخیص متن دسته‌ای را بزنید.","copy extract export text کپی استخراج"],
  speak: ["read","Listen to page text using an installed voice.","متن صفحه را با یکی از صداهای نصب‌شده بشنوید.","audio speech صدا صوت"],
  translate: ["read","Send page text to Azure for online translation with your own API key.","برای ترجمهٔ آنلاین، متن صفحه را با کلید خودتان به Azure بفرستید.","translator ترجمه"],
  compare: ["read","Highlight visual differences between two selected pages.","تفاوت‌های تصویری دو صفحهٔ انتخابی را با رنگ ببینید.","diff تفاوت"],
  compareAll: ["read","Check text and visual changes across matching page numbers.","تفاوت متن و تصویر را در صفحه‌های هم‌شمارهٔ دو سند ببینید.","differences تفاوت"],
  replaceText: ["edit","Replace a supported text block and change its font or size.","متن قابل ویرایش را جایگزین کنید یا قلم و اندازه‌اش را تغییر دهید.","font فونت اصلاح"],
  replaceImage: ["edit","Swap an embedded image for a JPG or PNG file.","عکس داخل سند را با فایل JPG یا PNG عوض کنید.","photo عکس"],
  field: ["edit","Draw a text box or checkbox that readers can fill in.","برای پر کردن فرم، کادر متن یا گزینهٔ تیک‌زدنی بسازید.","form check box چک باکس"],
  watermark: ["edit","Stamp a text label across the pages of a copy.","نوشته‌ای را به‌عنوان مهر روی صفحه‌های نسخهٔ جدید بگذارید.","مهر برچسب"],
  metadata: ["edit","Change the title, author and other document properties.","عنوان، نویسنده و مشخصات دیگر سند را تغییر دهید.","author عنوان"],
  protect: ["secure","Require a password to open a new copy of the PDF.","برای باز کردن نسخهٔ جدید PDF رمز عبور تعیین کنید.","password lock پسورد قفل"],
  mask: ["secure","Cover areas in an image copy. Review it before sharing.","بخش‌هایی را در نسخهٔ تصویری بپوشانید. پیش از ارسال آن را بررسی کنید.","hide redact سانسور مخفی"],
  signPfx: ["secure","Digitally sign a copy with your PFX or P12 certificate.","نسخه‌ای را با گواهی PFX یا P12 خودتان امضای دیجیتال کنید.","signature امضا"],
  verify: ["secure","Check signed content and certificate trust offline.","سلامت محتوای امضاشده و اعتبار گواهی را آفلاین بررسی کنید.","signature امضا"],
  flat: ["secure","Turn all pages into images. Forms and text lose interactivity.","همهٔ صفحه‌ها را تصویری کنید. فرم و متن دیگر قابل انتخاب نیستند.","flatten تبدیل عکس"],
  compress: ["files","Try to reduce PDF size by recompressing internal data.","با فشرده‌سازی دوبارهٔ داده‌ها، حجم PDF را تا حد امکان کم کنید.","shrink smaller کاهش حجم"],
  info: ["files","View file size, page count, author and PDF version.","حجم فایل، تعداد صفحه‌ها، نویسنده و نسخهٔ PDF را ببینید.","details اطلاعات"],
  batch: ["files","Convert or repair several PDFs at once and download one ZIP.","چند PDF را یکجا تبدیل یا ترمیم کنید و یک خروجی ZIP بگیرید.","bulk دسته ای"],
  portfolio: ["files","Attach other PDFs to a cover document as a collection.","چند PDF را به‌صورت یک مجموعه به سند اصلی پیوست کنید.","collection مجموعه"],
  listFiles: ["files","List embedded files and extract attached PDFs.","فهرست پیوست‌ها را ببینید و PDFهای ضمیمه را استخراج کنید.","attachment ضمیمه"],
  repair: ["files","Try to recover a damaged PDF as a new file.","برای بازیابی PDF آسیب‌دیده، نسخهٔ تازه‌ای بسازید.","fix broken خراب تعمیر"],
  pdfa: ["files","Make an image-based PDF/A-2b copy for archiving.","برای بایگانی، یک نسخهٔ تصویری PDF/A-2b بسازید.","archive pdfa آرشیو"],
  pdfx: ["files","Prepare a PDF/X image copy with a CMYK printer profile. Experimental.","با پروفایل CMYK نسخهٔ تصویری PDF/X برای چاپ بسازید. آزمایشی است.","icc print pdfx چاپ"],
};

const tasks = {
  all: ["All tasks", "همهٔ کارها"],
  pages: ["Arrange pages", "مدیریت صفحه‌ها"],
  convert: ["Convert", "تبدیل فایل"],
  read: ["Read & extract", "مطالعه و استخراج"],
  edit: ["Edit & fill", "ویرایش و فرم"],
  secure: ["Protect & sign", "امنیت و امضا"],
  files: ["Manage files", "مدیریت فایل‌ها"],
};
const normalize = (s) => s.toLowerCase().normalize("NFKC")
  .replace(/[يى]/g,"ی").replace(/ك/g,"ک").replace(/آ/g,"ا")
  .replace(/[\u064b-\u065f\u0640]/g,"")
  .replace(/[^\p{L}\p{N}]+/gu," ").trim();

export function explainHome(t) {
  for (const b of document.querySelectorAll("#quick [data-go],#studioShelf [data-go]")) {
    const [,en,fa] = descriptions[b.dataset.go];
    let detail = b.querySelector("small");
    if (!detail) {
      const wrapper = document.createElement("span");
      wrapper.append(b.lastChild);
      detail = document.createElement("small");
      wrapper.append(detail);
      b.append(wrapper);
    }
    detail.textContent = t(en,fa);
  }
}

const favoriteKey = "squirrel.favoriteTools.v1";
function favorites() {
  try {
    const ids = JSON.parse(localStorage.getItem(favoriteKey));
    return new Set(Array.isArray(ids) ? ids.filter(id => typeof id==="string" && Object.hasOwn(descriptions,id)) : []);
  } catch { return new Set(); }
}
function element(tag, cls, label) {
  const el = document.createElement(tag);
  if (cls) el.className=cls;
  if (label) el.textContent=label;
  return el;
}
function commands({tools,studioTools,english,t}) {
  return Object.entries({...tools,...studioTools}).map(([id,[key,label,faLabel]])=>{
    const [task,en,fa,tags]=descriptions[id];
    const titles=faLabel ? [label,faLabel] : [english(label),label];
    return {id,key,task,group:faLabel?"studio":"standard",label:t(...titles),description:t(en,fa),
      title:normalize([...titles,t(...titles)].join(" ")),index:normalize([...titles,en,fa,tags,t(...titles),t(en,fa)].join(" "))};
  });
}

export function shortcuts(options) {
  const {t,icon,launch}=options;
  const list=document.getElementById("savedTools");
  const items=commands(options);
  list.replaceChildren();
  for (const id of favorites()) {
    const item=items.find(row=>row.id===id);
    if(!item)continue;
    const btn=element("button","savedTool",item.label);
    btn.title=item.description;
    icon(btn,item.key);
    btn.setAttribute("aria-label",item.label+" — "+item.description);
    btn.onclick=()=>launch(id);
    list.append(btn);
  }
  list.hidden=!list.childElementCount;
  list.setAttribute("aria-label",t("Starred tools","ابزارهای ستاره‌دار"));
  if(!list.hidden) list.prepend(element("strong","",t("Starred","ستاره‌دار")));
  document.getElementById("findLabel").textContent=t("Search tools by name or task","جست‌وجوی ابزار بر اساس نام یا کاربرد");
  document.getElementById("learnLabel").textContent=t("Step-by-step help","راهنمای گام‌به‌گام");
}

export function catalog(options) {
  const {root,t,icon,launch,num}=options;
  const saved=favorites();
  const panel=element("div","toolSearch");
  const query=element("input");
  query.type="search";
  query.id="toolFilter";
  query.placeholder=t("Search by name or task, e.g. reduce size","جست‌وجوی نام یا کاربرد، مثلاً کاهش حجم");
  query.setAttribute("aria-label",query.placeholder);
  const select=element("select");
  select.id="taskFilter";
  select.setAttribute("aria-label",t("Filter by task","فیلتر بر اساس کاربرد"));
  const rail=element("div","categoryRail");
  const icons=["layout-grid","book-open","file-output","scan-text","pencil","shield-check","folder-open"];
  const categories=[];
  for (const [key,label] of Object.entries(tasks)) {
    select.add(new Option(t(...label),key));
    const button=element("button","",t(...label));
    button.dataset.task=key;
    icon(button,icons[categories.length]);
    button.append(element("span","taskCount"));
    button.onclick=()=>{select.value=key;filter();};
    rail.append(button);
    categories.push(button);
  }
  const clear=element("button","","");
  clear.id="resetTools";
  clear.textContent=t("Reset filters","حذف فیلترها");
  const tabs=element("div");
  tabs.id="toolTabs";
  const count=element("span");
  count.id="toolCount";
  count.setAttribute("role","status");
  const empty=element("p");
  empty.id="emptyTools";
  const workspace=element("div","catalogBody");
  const results=element("div","catalogResults");
  panel.append(query,select);
  root.before(panel,tabs,workspace);
  workspace.append(rail,results);
  results.append(root,empty);
  let group="all";
  const groups={all:t("All tools","همهٔ ابزارها"),starred:t("Starred","ستاره‌دار"),standard:t("Reader & editor","مطالعه و ویرایش"),studio:t("Studio","استودیو")};
  for (const [key,label] of Object.entries(groups)) {
    const btn=element("button","",label);
    btn.id="group-"+key;
    if(key==="starred") icon(btn,"star");
    btn.onclick=()=>{group=key;filter();};
    tabs.append(btn);
  }
  tabs.append(count,clear);
  const rows=commands(options);
  function paintStar(row) {
    const on=saved.has(row.id);
    row.star.setAttribute("aria-pressed",String(on));
    const text=t("Star tool","ستاره‌دار کردن ابزار")+" · "+row.label;
    row.star.setAttribute("aria-label",text);
    row.star.title=on?t("Remove from starred tools","حذف از ستاره‌دارها"):t("Add to starred tools","افزودن به ستاره‌دارها");
  }
  for(const row of rows) {
    const {id,key,label,description,task}=row;
    const card=element("div","toolCard");
    const b=element("button","launchTool");
    b.id="tool-"+id;
    b.dataset.group=row.group;
    b.dataset.tint=({pages:"mint",convert:"blue",edit:"iris",read:"sun",secure:"mint",files:"iris"})[task];
    const body=element("span");
    body.append(element("strong","",label),element("small","",description));
    icon(b,key);
    b.append(body);
    b.onclick=()=>launch(id);
    const star=element("button","starTool");
    star.id="star-"+id;
    Object.assign(row,{card,b,star});
    paintStar(row);
    star.onclick=()=>{
      const i=visible.indexOf(row);
      if(saved.has(id)) saved.delete(id); else saved.add(id);
      try { localStorage.setItem(favoriteKey,JSON.stringify([...saved])); }
      catch {
        if(saved.has(id))saved.delete(id);else saved.add(id);
        count.textContent=t("Cannot save favorites.","ذخیره ممکن نشد.");
        return;
      }
      paintStar(row);
      options.onChange();
      if(group==="starred"){
        filter();
        (visible[Math.min(i,visible.length-1)]?.star ?? query).focus();
      }
    };
    card.append(b,star);
  }
  let visible=[];
  function filter(){
    const term=normalize(query.value);
    const words=term.split(" ");
    for(const key of Object.keys(groups)) tabs.querySelector("#group-"+key).setAttribute("aria-pressed",group===key);
    const matches=rows.filter(({group:kind,id,index})=>
      (group==="starred"?saved.has(id):group==="all"||kind===group) &&
      words.every(w=>index.includes(w)));
    for(const b of categories){
      const key=b.dataset.task;
      b.setAttribute("aria-pressed",key===select.value);
      b.lastElementChild.textContent=num(matches.filter(row=>key==="all"||row.task===key).length);
    }
    visible=matches.filter(row=>select.value==="all"||select.value===row.task);
    function rank(row){return row.title.includes(term)?0:1;}
    if(term)visible.sort((a,b)=>rank(a)-rank(b));
    root.replaceChildren(...visible.map(row=>row.card));
    root.scrollTop=0;
    count.textContent=num(visible.length)+" / "+num(rows.length);
    clear.hidden=!query.value && group==="all" && select.value==="all";
    empty.hidden=visible.length!==0;
    empty.textContent=group==="starred"&&!saved.size?
      t("Choose All tools and click the star beside a tool to keep it here and on the editor home page.","در «همهٔ ابزارها» روی ستارهٔ کنار ابزار بزنید تا اینجا و در صفحهٔ اصلی ویرایشگر نمایش داده شود."):
      t("No tools found. Try fewer words or reset the filters.","ابزاری پیدا نشد. واژه‌های کمتری بنویسید یا فیلترها را بردارید.");
  }
  // Keep the palette in sync when a second editor window saves a tool.
  function sync(event){
    if(event.key!==favoriteKey)return;
    saved.clear();
    for(const id of favorites())saved.add(id);
    rows.forEach(paintStar);
    if(group==="starred")filter();
  }
  window.addEventListener("storage",sync);
  root.closest("dialog").addEventListener("close",()=>window.removeEventListener("storage",sync),{once:true});
  query.oninput=filter;
  select.onchange=filter;
  clear.onclick=()=>{group="all";select.value="all";query.value="";filter();query.focus();};
  query.onkeydown=(e)=>{
    if(e.isComposing)return;
    if(e.key==="Escape" && query.value){e.preventDefault();query.value="";filter();}
    if(!visible.length)return;
    if(e.key==="Enter"||e.key==="ArrowDown"){
      e.preventDefault();
      if(e.key==="Enter")visible[0].b.click();
      else visible[0].b.focus();
    }
  };
  root.onkeydown=(e)=>{
    if(!["ArrowLeft","ArrowRight","ArrowUp","ArrowDown"].includes(e.key))return;
    const i=visible.findIndex(r=>r.card.contains(e.target));
    if(i<0)return;
    const style=getComputedStyle(root);
    const columns=style.gridTemplateColumns.split(" ").length;
    const delta=style.direction==="rtl"?-1:1;
    const dest=i+({ArrowLeft:-delta,ArrowRight:delta,ArrowUp:-columns,ArrowDown:columns})[e.key];
    e.preventDefault();
    if(dest<0)query.focus();
    else visible[dest]?.[e.target===visible[i].star?"star":"b"].focus();
  };
  filter();
  query.focus();
}

// A description below each icon without reducing the page's reading area.
const barHints = {
  side: ["Show or hide page previews and the outline.", "پیش‌نمایش صفحه‌ها و فهرست را باز یا بسته کنید."],
  prev: ["Go back one page.", "یک صفحه به عقب بروید."],
  next: ["Go forward one page.", "یک صفحه جلو بروید."],
  out: ["Make the page smaller (Ctrl+−).", "صفحه را کوچک‌تر کنید (Ctrl+−)."],
  scale: ["Reset the zoom to 100% (Ctrl+0).", "بزرگ‌نمایی را به ۱۰۰٪ برگردانید (Ctrl+0)."],
  in: ["Make the page larger (Ctrl++).", "صفحه را بزرگ‌تر کنید (Ctrl++)."],
  fit: ["Fit the whole page in the window.", "کل صفحه را در پنجره ببینید."],
  width: ["Match the page width to the window.", "عرض صفحه را با پنجره هماهنگ کنید."],
  rotate: ["Turn the view 90°. Use Page organizer to save rotations.", "نما را ۹۰ درجه بچرخانید. برای ذخیرهٔ چرخش از چیدمان تصویری استفاده کنید."],
  spread: ["Switch between single and facing pages.", "نمای تک‌صفحه‌ای یا دوصفحه‌ای را انتخاب کنید."],
  0: ["Leave drawing mode to read or select text.", "از حالت طراحی خارج شوید و متن را انتخاب کنید."],
  9: ["Select text or drag over the page to highlight it.", "متن را انتخاب کنید یا روی صفحه بکشید تا برجسته شود."],
  15: ["Drag on the page to draw or write by hand.", "برای نوشتن یا طراحی روی صفحه بکشید."],
  3: ["Click the page where you want to type.", "در محل دلخواه روی صفحه کلیک کنید و بنویسید."],
  stamp: ["Choose a picture, then move or resize it.", "عکس را انتخاب کنید و جای آن یا اندازه‌اش را تغییر دهید."],
  sign: ["Draw a signature and place it as an image.", "امضا را بکشید و به‌صورت تصویر روی صفحه بگذارید."],
  undo: ["Undo the last annotation change.", "آخرین تغییر در یادداشت‌ها را برگردانید."],
  redo: ["Restore the change you just undid.", "تغییری را که برگرداندید دوباره اعمال کنید."],
};

export function describeToolbar(t) {
  const hint = document.createElement("div");
  hint.id = "barHint";
  hint.setAttribute("role","tooltip");
  hint.hidden = true;
  document.body.append(hint);
  let current, timer;
  function hide() {
    clearTimeout(timer);
    hint.hidden = true;
    current?.removeAttribute("aria-describedby");
    current = null;
  }
  for (const b of document.querySelectorAll("#bar button")) {
    const words = barHints[b.id || b.dataset.mode];
    if (!words) continue;
    function show() {
      hide();
      current = b;
      b.removeAttribute("title"); // The translated accessible name stays on the button.
      b.setAttribute("aria-describedby",hint.id);
      hint.textContent = t(...words);
      hint.hidden = false;
      const r = b.getBoundingClientRect();
      hint.style.left = Math.max(8,Math.min(innerWidth - hint.offsetWidth - 8,
        r.left + (r.width - hint.offsetWidth) / 2)) + "px";
      hint.style.top = (r.bottom + 9) + "px";
    }
    b.addEventListener("pointerenter", e => {
      if(e.pointerType === "touch") return;
      hide();
      timer = setTimeout(show, 350);
    });
    b.addEventListener("focus", () => {if (b.matches(":focus-visible")) show();});
    for (const event of ["pointerleave","blur","pointerdown","click"]) b.addEventListener(event,hide);
  }
  window.addEventListener("resize",hide);
  window.addEventListener("blur",hide);
  window.addEventListener("keydown",hide,true);
  document.getElementById("bar").addEventListener("scroll",hide);
}
