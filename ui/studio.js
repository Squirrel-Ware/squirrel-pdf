export const studioTools = {
  replaceText: ["type", "Edit existing text", "ویرایش متن اصلی"],
  replaceImage: ["image", "Replace image", "جایگزینی تصویر"],
  field: ["file-plus-2", "Create form field", "ساخت فیلد فرم"],
  xlsx: ["layout-grid", "Excel workbook", "خروجی اکسل"],
  pptx: ["monitor", "PowerPoint slides", "خروجی پاورپوینت"],
  wordLayout: ["file-text", "Word • page layout", "ورد با ظاهر صفحه"],
  importDocx: ["file-output", "Word to PDF", "ورد به PDF"],
  html: ["file-output", "HTML to PDF", "تبدیل HTML"],
  batch: ["file-stack", "Batch files", "پردازش چند فایل"],
  compareAll: ["arrow-left-right", "Compare all pages", "مقایسهٔ کل اسناد"],
  signPfx: ["signature", "Sign with certificate", "امضا با گواهی"],
  verify: ["shield-check", "Check signatures", "بررسی امضاها"],
  portfolio: ["folder-open", "Create portfolio", "ساخت پورتفولیو"],
  listFiles: ["file-stack", "PDF attachments", "پیوست‌های PDF"],
  repair: ["file-output", "Repair PDF", "ترمیم PDF"],
  pdfa: ["book-open", "Archive • PDF/A", "بایگانی PDF/A"],
  pdfx: ["printer", "Print • PDF/X", "چاپ PDF/X"],
  speak: ["book-open", "Read aloud", "خواندن با صدا"],
  translate: ["type", "Translate page text", "ترجمهٔ متن صفحه"],
};
export const standalone = new Set(["batch", "repair", "html", "importDocx"]);
export async function studio(id, api) {
  const {
    $,
    doc,
    page,
    check,
    files,
    run,
    ask,
    dialog,
    save,
    busy,
    t,
    render,
    notify,
    guard,
    snapshot,
    dirty,
  } = api;
  const title = t(...studioTools[id].slice(1)),
    go = t("Save a new copy", "ذخیرهٔ کپی تازه"),
    wait = t("Processing…", "در حال پردازش…");
  const input = (k, name, kind = "text", extra = "") =>
    "<label>" +
    name +
    '<input autocomplete="off" type="' +
    kind +
    '" id="' +
    k +
    '" ' +
    extra +
    "></label>";
  const select = (k, name, opts) =>
    "<label>" +
    name +
    '<select id="' +
    k +
    '">' +
    Object.entries(opts)
      .map(([v, s]) => '<option value="' + v + '">' + s + "</option>")
      .join("") +
    "</select></label>";
  const hint = (text) => "<small>" + text + "</small>";
  const json = async (op, parts, options = {}) =>
    JSON.parse(new TextDecoder().decode(await run(op, parts, options)));
  const output = async (parts, options = {}, ext = "pdf", op = id) =>
    busy(wait, async () => save(await run(op, parts, options), ext));
  const results = async (text) => {
    const promise = ask(
      title,
      '<textarea dir="auto" id="report" readonly rows="13"></textarea>',
      t("Save report", "ذخیرهٔ گزارش"),
    );
    $("report").value = text;
    if (await promise)
      await save(new TextEncoder().encode("\ufeff" + text), "txt");
  };
  if (standalone.has(id)) {
    const list = await files(
      { html: ".html,.htm", importDocx: ".docx" }[id] || ".pdf",
      id === "batch",
    );
    if (!list.length) return;
    if (list.length > 500 || list.reduce((n, f) => n + f.size, 0) > 268435456)
      throw Error(
        t(
          "Select up to 500 files and 256 MiB.",
          "حداکثر ۵۰۰ فایل و ۲۵۶ مگابایت انتخاب کنید.",
        ),
      );
    const choice =
      id === "batch"
        ? await ask(
            title,
            select(
              "method",
              t(
                "Convert all files to a numbered ZIP",
                "تبدیل همهٔ فایل‌ها به ZIP شماره‌دار",
              ),
              {
                xlsx: "Excel",
                pptx: "PowerPoint",
                wordLayout: t("Word • page images", "ورد تصویری"),
                repair: t("Repaired PDFs", "ترمیم اسناد"),
                pdfa: "PDF/A-2b",
              },
            ) +
              hint(
                t(
                  "Choose readable PDFs without passwords. The batch stops on a failed file.",
                  "فایل بدون رمز انتخاب کنید. در صورت خطا پردازش متوقف می‌شود.",
                ),
              ),
            go,
            () => $("method").value,
          )
        : await ask(
            title,
            hint(
              id === "repair"
                ? t(
                    "Try recovering the document structure. Review the copy for missing content.",
                    "بازیابی ساختار سند امتحان می‌شود. محتوای فایل تازه را بررسی کنید.",
                  )
                : id === "html"
                  ? t(
                      "Import UTF-8 headings and text only. Scripts, linked files and styles are ignored.",
                      "عنوان و متن UTF-8 وارد می‌شوند. اسکریپت، پیوند و سبک‌ها نادیده گرفته می‌شوند.",
                    )
                  : t(
                      "Imports DOCX paragraphs, table text and common inline images. Page layout will change.",
                      "پاراگراف، متن جدول و تصاویر متداول DOCX وارد می‌شوند. چیدمان تغییر می‌کند.",
                    ),
            ),
            go,
          );
    if (!choice) return;
    return output(
      await Promise.all(list.map((f) => f.arrayBuffer())),
      id === "batch" ? { method: choice } : {},
      id === "batch" ? "zip" : "pdf",
    );
  }
  const n = page();
  if (id === "speak" || id === "translate") {
    check("COPY");
    const text = (await (await doc.getPage(n)).getTextContent()).items
      .map((x) => (x.str || "") + (x.hasEOL ? "\n" : " "))
      .join("")
      .trim();
    if (!text)
      throw Error(
        t(
          "Use OCR first for scanned pages.",
          "برای اسکن ابتدا OCR را اجرا کنید.",
        ),
      );
    if (id === "speak") {
      if (!window.speechSynthesis)
        throw Error(
          t("No speech engine available.", "موتور گفتار در دسترس نیست."),
        );
      const synth = window.speechSynthesis;
      dialog(
        title,
        '<textarea id="spoken" rows="7" dir="auto"></textarea><select id="voices"></select>' +
          input(
            "speed",
            t("Speed", "سرعت"),
            "range",
            'min="0.5" max="2" step="0.1" value="1"',
          ) +
          '<div class="workbar"><button id="say" class="primary">' +
          t("Play", "پخش") +
          '</button><button id="pauseSpeech">' +
          t("Pause / resume", "مکث یا ادامه") +
          '</button><button id="stopSpeech">' +
          t("Stop", "توقف") +
          '</button></div><small id="speechStatus"></small>',
      );
      $("spoken").value = text;
      let voices = [],
        session = 0;
      const load = () => {
        voices = synth.getVoices().filter((v) => v.localService);
        $("voices").replaceChildren(
          ...voices.map((v, i) => new Option(v.name + " · " + v.lang, i)),
        );
        $("say").disabled = !voices.length;
        $("speechStatus").textContent = voices.length
          ? t(
              "Uses installed voices only.",
              "فقط صداهای نصب‌شده استفاده می‌شوند.",
            )
          : t(
              "Install a local speech voice or try Browser editor.",
              "صدای محلی نصب کنید یا ویرایشگر مرورگر را امتحان کنید.",
            );
        const idx = voices.findIndex((v) =>
          v.lang.startsWith(/[آ-ی]/.test(text) ? "fa" : "en"),
        );
        if (idx >= 0) $("voices").selectedIndex = idx;
      };
      const stop = () => {
        session++;
        synth.cancel();
      };
      load();
      synth.addEventListener("voiceschanged", load);
      $("say").onclick = () => {
        stop();
        const key = session,
          queue =
            $("spoken").value.match(/[\s\S]{1,160}(?:\s|$)|[\s\S]{1,160}/g) ||
            [];
        const next = () => {
          if (session !== key || !queue.length) return;
          const u = new SpeechSynthesisUtterance(queue.shift());
          u.voice = voices[+$("voices").value];
          u.lang = u.voice.lang;
          u.rate = +$("speed").value;
          u.onend = next;
          u.onerror = () => {
            if (session === key)
              $("speechStatus").textContent = t(
                "Voice unavailable.",
                "صدا در دسترس نیست.",
              );
          };
          synth.speak(u);
        };
        next();
      };
      $("pauseSpeech").onclick = () =>
        synth.paused ? synth.resume() : synth.pause();
      $("stopSpeech").onclick = stop;
      $("modal").addEventListener(
        "close",
        () => {
          stop();
          synth.removeEventListener("voiceschanged", load);
        },
        { once: true },
      );
      return;
    }
    const promise = ask(
      title,
      '<textarea id="sourceText" rows="6" dir="auto" maxlength="10000"></textarea>' +
        select("to", t("Target language", "زبان مقصد"), {
          fa: "فارسی",
          en: "English",
          de: "Deutsch",
          fr: "Français",
          ar: "العربية",
          tr: "Türkçe",
          es: "Español",
        }) +
        input("azureKey", "Microsoft Azure Translator API key", "password") +
        input(
          "azureRegion",
          t("Azure region (optional)", "منطقهٔ Azure (اختیاری)"),
        ) +
        hint(
          t(
            "Online service. Clicking Translate sends the displayed text and your API credentials to Microsoft Azure. Usage may be billed. The key is not saved by Squirrel PDF.",
            "سرویس آنلاین است. با انتخاب ترجمه، همین متن و اطلاعات API به Microsoft Azure ارسال می‌شوند. ممکن است هزینه داشته باشد. کلید در Squirrel PDF ذخیره نمی‌شود.",
          ),
        ),
      t("Translate online", "ترجمهٔ آنلاین"),
      () => {
        if (!$("azureKey").value.trim() || !$("sourceText").value.trim()) {
          $("azureKey").required = true;
          $("azureKey").reportValidity();
          return null;
        }
        return {
          text: $("sourceText").value,
          to: $("to").value,
          key: $("azureKey").value.trim(),
          region: $("azureRegion").value.trim(),
          consent: true,
        };
      },
    );
    $("sourceText").value = text.slice(0, 10000);
    const choice = await promise;
    if (choice) {
      const data = await busy(wait, () =>
        json(id, [new TextEncoder().encode(choice.text)], {
          ...choice,
          text: undefined,
        }),
      );
      await results(data);
    }
    return;
  }
  const original = () => doc.getData();
  if (id !== "verify" && (await doc.getMetadata()).info.EncryptFilterName)
    throw Error(
      t("Choose an unencrypted PDF.", "یک سند بدون رمز انتخاب کنید."),
    );
  if (
    ["replaceText", "replaceImage", "field", "portfolio", "signPfx"].includes(
      id,
    )
  )
    check("MODIFY_CONTENTS");
  else if (id !== "verify") check("COPY");
  if (
    dirty &&
    [
      "replaceText",
      "replaceImage",
      "field",
      "signPfx",
      "verify",
      "listFiles",
    ].includes(id)
  )
    throw Error(
      t(
        "Save your edits and open the saved copy first.",
        "ابتدا تغییرات را ذخیره و نسخهٔ تازه را باز کنید.",
      ),
    );
  if (id === "verify") {
    const rows = await busy(wait, async () => json(id, [await original()]));
    return results(
      (rows.length
        ? rows
            .map((r) =>
              r.error
                ? r.name + " • " + r.error
                : [
                    r.name,
                    r.subject,
                    t("Integrity", "یکپارچگی") +
                      " • " +
                      (r.integrity ? "OK" : "FAIL"),
                    t("Chain trusted", "اعتماد به زنجیره") +
                      " • " +
                      (r.trusted ? t("Yes", "بله") : t("No", "خیر")),
                    r.coverage,
                    r.changes,
                  ].join("\n"),
            )
            .join("\n\n")
        : t(
            "No embedded digital signatures.",
            "امضای دیجیتال تعبیه‌شده‌ای پیدا نشد.",
          )) +
        "\n\n" +
        t(
          "Offline check using local roots. Revocation and time validity require independent verification. Check coverage and changes separately.",
          "بررسی آفلاین با ریشه‌های محلی انجام می‌شود. ابطال، زمان، پوشش سند و تغییرات بعدی را جداگانه بررسی کنید.",
        ),
    );
  }
  if (id === "signPfx") {
    const [file] = await files(".pfx,.p12");
    if (!file) return;
    const preview = await render(page(),0.45,doc,0,400000);
    const consent = ask(
      title,
      '<div id="signDoc"></div><div id="signPage"></div>' + input("pfxPass", t("Certificate password", "رمز گواهی"), "password") +
        input("reason", t("Reason", "علت امضا")) +
        hint(
          t(
            "Creates a new, digitally signed copy using an invisible signature. No timestamp server is contacted. Use your own trusted certificate.",
            "کپی تازه با امضای دیجیتال نامرئی می‌سازد. از سرور زمان استفاده نمی‌شود. گواهی شخصی خود را انتخاب کنید.",
          ),
        ),
      t("Sign PDF", "امضای PDF"),
      () => ({ pass: $("pfxPass").value, reason: $("reason").value }),
    );
    $("signDoc").textContent = $("filename").textContent + " · " + page() + "/" + doc.numPages;
    $("signPage").append(preview);
    const options = await consent;
    preview.width = 0;
    if (options)
      await output([await original(), await file.arrayBuffer()], options);
    return;
  }
  if (id === "listFiles") {
    const bytes = await original(),
      names = await busy(wait, () => json(id, [bytes]));
    if (!names.length) {
      notify(t("No attached files.", "پیوستی یافت نشد."));
      return;
    }
    const chosen = ask(
      title,
      '<select id="attachments"></select>' +
        hint(
          t(
            "Only PDF attachments can be exported. Treat unknown files with care.",
            "فقط پیوست PDF قابل استخراج است. فایل ناشناس را با احتیاط بررسی کنید.",
          ),
        ),
      go,
      () => $("attachments").value,
    );
    $("attachments").replaceChildren(
      ...names.map((name) => new Option(name, name)),
    );
    const name = await chosen;
    if (name) await output([bytes], { name }, "pdf", "getFile");
    return;
  }
  if (id === "portfolio") {
    const list = await files(".pdf", true);
    if (!list.length) return;
    if (list.reduce((s, f) => s + f.size, 0) > 268435456)
      throw Error("256 MiB");
    if (
      await ask(
        title,
        hint(
          t(
            "Use the current PDF as cover and attach the selected PDFs as separate files.",
            "سند فعلی جلد خواهد بود و PDFهای انتخابی به‌صورت فایل جداگانه پیوست می‌شوند.",
          ),
        ),
        go,
      )
    )
      await output(
        [
          await snapshot(),
          ...(await Promise.all(list.map((f) => f.arrayBuffer()))),
        ],
        { names: list.map((f) => f.name) },
      );
    return;
  }
  if (id === "compareAll") {
    const [file] = await files(".pdf");
    if (!file) return;
    const threshold = await ask(
      title,
      input(
        "threshold",
        t("Pixel tolerance", "آستانهٔ پیکسل"),
        "range",
        'min="0" max="180" value="28"',
      ) +
        hint(
          t(
            "Compare matching page numbers, extracted words, page sizes and pixel changes.",
            "صفحه‌های هم‌شماره، واژه‌ها، ابعاد و تفاوت پیکسل‌ها بررسی می‌شوند.",
          ),
        ),
      t("Compare", "مقایسه"),
      () => +$("threshold").value,
    );
    if (threshold === null) return;
    const rows = await busy(wait, async () =>
      json(id, [await snapshot(), await file.arrayBuffer()], { threshold }),
    );
    const labels = {
      same: t("Same", "یکسان"),
      visual: t("Visual", "تصویری"),
      size: t("Size", "ابعاد"),
      text: t("Text", "متن"),
      added: t("Added", "اضافه"),
      removed: t("Removed", "حذف"),
    };
    return results(
      file.name +
        "\n" +
        rows.filter((x) => x[1] !== "same").length +
        " / " +
        rows.length +
        t(" pages differ", " صفحه متفاوت است") +
        "\n\n" +
        rows
          .map(
            ([i, status, p]) =>
              i +
              "  •  " +
              labels[status] +
              "   " +
              (p === null ? "" : p + "%"),
          )
          .join("\n"),
    );
  }
  if (id === "field") {
    const p = await doc.getPage(n);
    if (p.rotate % 360)
      throw Error(
        t("Choose an unrotated page.", "صفحهٔ بدون چرخش انتخاب کنید."),
      );
    const v = p.getViewport({ scale: 1 }),
      c = await render(
        n,
        Math.min(2, 1250 / Math.max(v.width, v.height)),
        doc,
        0,
      );
    let rect = null,
      start = null;
    const pending = ask(
      title,
      '<div class="workbar">' +
        input(
          "fieldName",
          t("Field name", "نام فیلد"),
          "text",
          'value="Field1"',
        ) +
        select("fieldType", t("Type", "نوع"), {
          text: t("Text", "متن"),
          multi: t("Multiline", "چندخطی"),
          check: t("Checkbox", "تیک‌زدنی"),
        }) +
        '</div><div class="stage"><canvas id="fieldCanvas"></canvas></div>' +
        hint(
          t(
            "Drag a rectangle for the field, then open the new copy to fill it.",
            "برای فیلد یک کادر بکشید. کپی تازه را برای تکمیل فرم باز کنید.",
          ),
        ),
      go,
      () =>
        rect && $("fieldName").value.trim()
          ? {
              name: $("fieldName").value,
              kind: $("fieldType").value,
              page: n,
              rect,
            }
          : null,
    );
    const pad = $("fieldCanvas");
    pad.width = c.width;
    pad.height = c.height;
    const ctx = pad.getContext("2d");
    ctx.drawImage(c, 0, 0);
    $("apply").disabled = true;
    const point = (e) => {
      const b = pad.getBoundingClientRect();
      return [
        (e.clientX - b.left) / b.width,
        (e.clientY - b.top) / b.height,
      ].map((x) => Math.max(0, Math.min(1, x)));
    };
    pad.onpointerdown = (e) => {
      start = point(e);
      pad.setPointerCapture(e.pointerId);
      $("apply").disabled = true;
      rect = null;
    };
    pad.onpointermove = (e) => {
      if (!start) return;
      const [x, y] = point(e),
        [a, b] = start;
      rect = [Math.min(a, x), Math.min(y, b), Math.max(a, x), Math.max(y, b)];
      ctx.drawImage(c, 0, 0);
      ctx.fillStyle = "#00a98b66";
      ctx.strokeStyle = "#00836b";
      ctx.fillRect(
        a * c.width,
        b * c.height,
        (x - a) * c.width,
        (y - b) * c.height,
      );
      ctx.strokeRect(
        a * c.width,
        b * c.height,
        (x - a) * c.width,
        (y - b) * c.height,
      );
    };
    pad.onpointerup = (e) => {
      pad.onpointermove(e);
      start = null;
      $("apply").disabled =
        !rect || rect[2] - rect[0] < 0.01 || rect[3] - rect[1] < 0.01;
    };
    const answer = await pending;
    c.width = 0;
    if (answer) await output([await original()], answer);
    return;
  }
  if (id === "replaceText" || id === "replaceImage") {
    const bytes = await original(),
      isText = id === "replaceText";
    const rows = (
      await busy(wait, () => json("objects", [bytes], { page: n }))
    ).filter((x) => x.kind === (isText ? "text" : "image"));
    if (!rows.length)
      throw Error(
        t(
          "No editable objects on this page. Embedded forms and scans may need other tools.",
          "عنصر قابل ویرایش در این صفحه یافت نشد. برای اسکن، OCR را امتحان کنید.",
        ),
      );
    const pending = ask(
      title,
      "<label>" +
        t("Object on this page", "عنصر در صفحه") +
        '<select id="objects"></select></label>' +
        (isText
          ? '<textarea rows="3" id="replacement" dir="auto"></textarea>' +
            select("fontFace", t("Font", "فونت"), {
              Sans: "DejaVu Sans",
              Serif: "DejaVu Serif",
              Mono: "DejaVu Mono",
              Original: t(
                "Original • available glyphs only",
                "اصلی • فقط حروف موجود",
              ),
            }) +
            input(
              "fontPt",
              t("Size", "اندازه"),
              "number",
              'step=".1" min=".1" max="1000"',
            )
          : "") +
        hint(
          t(
            "Replaces one top-level object at its original transform. No paragraph reflow. Check clipping, stacking and font coverage in the output.",
            "یک عنصر در محل قبلی جایگزین می‌شود. پاراگراف بازچینی نمی‌شود. برش، ترتیب لایه و فونت را در خروجی بررسی کنید.",
          ),
        ),
      isText ? go : t("Choose replacement", "انتخاب تصویر"),
      () => {
        const row = rows[+$("objects").value];
        return {
          index: row.index,
          page: n,
          ...(isText
            ? {
                text: $("replacement").value,
                font: $("fontFace").value,
                size: +$("fontPt").value,
              }
            : {}),
        };
      },
    );
    $("objects").replaceChildren(
      ...rows.map(
        (r, i) =>
          new Option(
            i +
              1 +
              "  •  " +
              (isText ? r.text.slice(0, 80) : "[" + r.box.join(", ") + "]"),
            i,
          ),
      ),
    );
    if (isText) {
      $("objects").onchange = () => {
        const row = rows[+$("objects").value];
        $("replacement").value = row.text;
        $("fontPt").value = row.size;
      };
      $("objects").onchange();
    }
    const choice = await pending;
    if (!choice) return;
    const parts = [bytes];
    if (!isText) {
      const [img] = await files(".jpg,.jpeg,.png");
      if (!img) return;
      parts.push(await img.arrayBuffer());
    }
    return output(parts, choice);
  }
  const help = {
    pdfa: t(
      "Flatten to sRGB page images for a PDF/A-2b candidate. Verify using an independent preflight tool. Text and interactive features are lost.",
      "صفحه‌ها به تصویر sRGB برای خروجی آزمایشی PDF/A-2b تبدیل می‌شوند. متن و تعامل از بین می‌رود. انطباق را جداگانه بررسی کنید.",
    ),
    pdfx: t(
      "Experimental PDF/X-1a:2001 image copy. Select a CMYK printer ICC profile. Check color, resolution and trim before printing.",
      "کپی تصویری آزمایشی PDF/X-1a:2001. پروفایل ICC چاپگر CMYK انتخاب کنید. رنگ، وضوح و برش را بررسی کنید.",
    ),
    xlsx: t(
      "One worksheet per page. Rows are estimated from text positions. Use OCR first on scans.",
      "هر صفحه یک کاربرگ می‌شود. ردیف‌ها از موقعیت متن تخمین زده می‌شوند. برای اسکن ابتدا OCR بزنید.",
    ),
    pptx: t(
      "One slide per page with a page image and extracted text in speaker notes.",
      "هر صفحه یک اسلاید تصویری می‌شود و متن در یادداشت سخنران می‌آید.",
    ),
    wordLayout: t(
      "Page images preserve the look of the PDF. For editable text, use Text to Word.",
      "ظاهر سند با تصویر صفحه‌ها حفظ می‌شود. برای متن قابل ویرایش از متن به Word استفاده کنید.",
    ),
  };
  if (!(await ask(title, hint(help[id]), go))) return;
  const parts = [await snapshot()];
  if (id === "pdfx") {
    const [file] = await files(".icc,.icm");
    if (!file) return;
    parts.push(await file.arrayBuffer());
  }
  return output(
    parts,
    {},
    { xlsx: "xlsx", pptx: "pptx", wordLayout: "docx" }[id] || "pdf",
  );
}
