import { diffGl } from "./filters.js";
// Dialogs keep their own temporary state. Only the explicit export action writes a file.
export async function workspace(id, app) {
  if (id === "board") return organize(app);
  if (id === "compare") return compare(app);
  return flatten(app, id === "mask");
}
const sequence = (n) => Array.from({ length: n }, (_, i) => i + 1);
const bytesOf = async (c, kind = "image/png", quality=0.95) => {
  const blob = await new Promise((r) => c.toBlob(r, kind, quality));
  if (!blob) throw Error("Image encoding failed");
  return blob.arrayBuffer();
};
async function organize({
  $,
  t,
  num,
  doc,
  page,
  ask,
  note,
  render,
  snapshot,
  process,
  busy,
  save,
}) {
  if (doc.numPages > 2000)
    throw Error(
      t(
        "Use Organize pages to extract up to 2,000 pages first.",
        "ابتدا با مدیریت صفحات حداکثر ۲۰۰۰ صفحه استخراج کنید.",
      ),
    );
  let order = sequence(doc.numPages),
    turns = order.map(() => 0);
  const selected = new Set([page()]),
    history = [];
  const answer = ask(
    t("Page organizer", "چیدمان تصویری"),
    '<div class="workbar"><button id="earlier">' +
      t("Earlier", "جلوتر") +
      '</button><button id="later">' +
      t("Later", "عقب‌تر") +
      '</button><button id="turn">' +
      t("Rotate 90°", "چرخش ۹۰ درجه") +
      '</button><button id="omit">' +
      t("Remove", "حذف") +
      '</button><button id="only">' +
      t("Keep only", "فقط انتخاب‌ها") +
      '</button><button id="deselect">' +
      t("Clear", "لغو انتخاب") +
      '</button><button id="revert">' +
      t("Undo", "واگردانی") +
      "</button></div>" +
      '<small id="selection" role="status"></small><div id="board" dir="ltr"></div>' +
      note(),
    t("Save arranged PDF", "ذخیرهٔ سند چیده‌شده"),
    () => ({ order: order.join(","), turns }),
  );
  const board = $("board"),
    cards = new Map();
  let active = true,
    dragged = null;
  // Release previews outside the scroll window, even for long documents.
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const el = entry.target;
        if (!entry.isIntersecting) {
          el.dataset.show = "";
          el.querySelector("canvas")?.remove();
          continue;
        }
        el.dataset.show = "yes";
        if (el.querySelector("canvas") || el.dataset.loading) continue;
        el.dataset.loading = "yes";
        const n = Number(el.dataset.n);
        (async () => {
          const p = await doc.getPage(n);
          const box = p.getViewport({ scale: 1 });
          if (!active || !el.dataset.show) return;
          const c = await render(
            n,
            Math.min(220 / box.width, 220 / box.height),
            doc,
            0,
          );
          if (!active || !el.dataset.show) {
            c.width = 0;
            return;
          }
          c.style.transform = "rotate(" + turns[n - 1] + "deg)";
          el.firstChild.append(c);
        })()
          .catch(() => {
            el.firstChild.textContent = t("No preview", "بدون پیش‌نمایش");
          })
          .finally(() => {
            el.dataset.loading = "";
          });
      }
    },
    { root: board, rootMargin: "140px" },
  );
  const update = () => {
    $("selection").textContent =
      num(selected.size) +
      t(" selected of ", " انتخاب از ") +
      num(order.length) +
      t(
        "  •  Click to select multiple pages or drag to reorder. Labels show original page numbers.",
        "  •  برای انتخاب چند صفحه کلیک کنید و برای جابه‌جایی بکشید. شماره‌ها مربوط به سند اصلی‌اند.",
      );
    for (const [n, b] of cards) {
      b.setAttribute("aria-pressed", selected.has(n));
      const c = b.querySelector("canvas");
      if (c) c.style.transform = "rotate(" + turns[n - 1] + "deg)";
    }
    for (const k of ["omit", "only"])
      $(k).disabled = !selected.size || selected.size === order.length;
    $("turn").disabled = $("deselect").disabled = !selected.size;
    $("earlier").disabled = !order.some(
      (v, i) => i > 0 && selected.has(v) && !selected.has(order[i - 1]),
    );
    $("later").disabled = !order.some(
      (v, i) =>
        i < order.length - 1 && selected.has(v) && !selected.has(order[i + 1]),
    );
    $("revert").disabled = !history.length;
  };
  const remember = () => {
    history.push([order.slice(), turns.slice(), [...selected]]);
    if (history.length > 30) history.shift();
  };
  const draw = () => {
    const scroll = board.scrollTop;
    observer.disconnect();
    cards.clear();
    board.replaceChildren();
    for (const n of order) {
      const b = document.createElement("button");
      b.type = "button";
      b.draggable = true;
      b.dataset.n = n;
      b.innerHTML = "<span></span><b>" + num(n) + "</b>";
      b.onclick = () => {
        if (selected.has(n)) selected.delete(n);
        else selected.add(n);
        update();
      };
      b.ondragstart = (e) => {
        dragged = n;
        e.dataTransfer.setData("text/plain", String(n));
        e.dataTransfer.effectAllowed = "move";
      };
      b.ondragover = (e) => {
        if (dragged !== null) {
          e.preventDefault();
          b.classList.add("target");
        }
      };
      b.ondragleave = () => b.classList.remove("target");
      b.ondragend = () => {
        dragged = null;
        b.classList.remove("target");
      };
      b.ondrop = (e) => {
        e.preventDefault();
        e.stopPropagation();
        b.classList.remove("target");
        if (dragged === null || dragged === n) return;
        remember();
        const i = order.indexOf(n);
        order.splice(order.indexOf(dragged), 1);
        order.splice(i, 0, dragged);
        selected.clear();
        selected.add(dragged);
        dragged = null;
        draw();
      };
      cards.set(n, b);
      board.append(b);
      observer.observe(b);
    }
    update();
    board.scrollTop = scroll;
  };
  const shift = (right) => {
    remember();
    if (right) order.reverse();
    for (let i = 1; i < order.length; i++) {
      if (selected.has(order[i]) && !selected.has(order[i - 1]))
        [order[i - 1], order[i]] = [order[i], order[i - 1]];
    }
    if (right) order.reverse();
    draw();
    cards
      .get(order.find((n) => selected.has(n)))
      ?.scrollIntoView({ block: "nearest" });
  };
  $("earlier").onclick = () => shift(false);
  $("later").onclick = () => shift(true);
  $("turn").onclick = () => {
    remember();
    for (const n of selected) turns[n - 1] = (turns[n - 1] + 90) % 360;
    update();
  };
  $("deselect").onclick = () => {
    selected.clear();
    update();
  };
  $("omit").onclick = () => {
    remember();
    order = order.filter((n) => !selected.has(n));
    selected.clear();
    draw();
  };
  $("only").onclick = () => {
    remember();
    order = order.filter((n) => selected.has(n));
    draw();
  };
  $("revert").onclick = () => {
    const [old, angles, chosen] = history.pop();
    order = old;
    turns = angles;
    selected.clear();
    chosen.forEach((n) => selected.add(n));
    draw();
  };
  draw();
  cards.get(page())?.scrollIntoView({ block: "nearest" });
  const params = await answer;
  active = false;
  observer.disconnect();
  if (params)
    await busy(t("Preparing PDF…", "آماده‌سازی سند…"), async () =>
      save(await process("assemble", [await snapshot()], params)),
    );
}

async function compare({
  $,
  t,
  num,
  latin,
  pdf,
  doc,
  page,
  ask,
  render,
  files,
  busy,
  save,
}) {
  const [file] = await files(".pdf");
  if (!file) return;
  if (file.size > 268435456)
    throw Error(
      t(
        "Select a PDF up to 256 MiB.",
        "فایل PDF حداکثر ۲۵۶ مگابایتی انتخاب کنید.",
      ),
    );
  const base = new URL("./pdf/", location.href).href;
  const task = pdf.getDocument({
    data: await file.arrayBuffer(),
    cMapUrl: base + "cmaps/",
    standardFontDataUrl: base + "standard_fonts/",
    wasmUrl: base + "wasm/",
    iccUrl: base + "iccs/",
    useWorkerFetch: false,
    enableXfa: false,
  });
  let alive = true,
    canvas;
  try {
    const second = await busy(
      t("Opening comparison…", "باز کردن سند دوم…"),
      async () => task.promise,
    );
    const perms = await second.getPermissions();
    if (perms && !perms.includes(pdf.PermissionFlag.COPY))
      throw Error(
        t(
          "Copying from the second file is restricted.",
          "اجازهٔ کپی از سند دوم وجود ندارد.",
        ),
      );
    const input = (key, label, max) =>
      "<label>" +
      label +
      " / " +
      num(max) +
      '<input dir="ltr" inputmode="numeric" id="' +
      key +
      '" value="' +
      Math.min(page(), max) +
      '"></label>';
    const answer = ask(
      t("Compare PDFs", "مقایسهٔ تصویری"),
      '<div class="workbar comparebar">' +
        input("leftPage", t("Original", "اصلی"), doc.numPages) +
        input("rightPage", t("Second", "دوم"), second.numPages) +
        "<label>" +
        t("Tolerance", "آستانه") +
        '<input id="tolerance" type="range" min="0" max="180" value="28"></label><button id="refreshDiff" class="sub">' +
        t("Compare", "مقایسه") +
        "</button></div>" +
        '<small id="otherFile"></small><div id="diffView" class="stage"><canvas id="diff"></canvas></div><div class="legend"><span>' +
        t("Pink • removed or lighter", "صورتی • حذف یا روشن‌تر") +
        "</span><span>" +
        t("Teal • added or darker", "سبز • اضافه یا تیره‌تر") +
        '</span><b id="score" role="status"></b></div><small>' +
        t(
          "Pages are aligned at the top left at the same scale. Differences are visual estimates. Small shifts can affect many pixels.",
          "صفحه‌ها با مقیاس برابر از گوشهٔ بالا سمت چپ هم‌تراز می‌شوند. تغییرها تخمینی‌اند و جابه‌جایی کوچک هم بر پیکسل‌های زیادی اثر می‌گذارد.",
        ) +
        "</small>",
      t("Save difference as PNG", "ذخیرهٔ تفاوت در PNG"),
      () => canvas,
    );
    $("otherFile").textContent = file.name;
    canvas = $("diff");
    const apply = $("apply"),
      score = $("score"),
      refresh = $("refreshDiff");
    const controls = ["leftPage", "rightPage", "tolerance"].map($);
    for (const c of controls) {
      c.oninput = () => {
        apply.disabled = true;
        score.textContent = "";
      };
      c.onkeydown = (e) => {
        if (e.key === "Enter") refresh.click();
      };
    }
    const draw = async () => {
      apply.disabled = true;
      const [a, b, tol] = controls.map((c) => Number(latin(c.value)));
      if (!(
        Number.isInteger(a) &&
        Number.isInteger(b) &&
        a > 0 &&
        b > 0 &&
        a <= doc.numPages &&
        b <= second.numPages
      )) {
        score.textContent = t("Invalid page", "شمارهٔ نامعتبر");
        return;
      }
      controls.concat(refresh).forEach((c) => (c.disabled = true));
      score.textContent = t("Comparing…", "در حال مقایسه…");
      let first, next;
      try {
        const boxes = await Promise.all(
          [
            [doc, a],
            [second, b],
          ].map(async ([d, n]) =>
            (await d.getPage(n)).getViewport({ scale: 1 }),
          ),
        );
        const scale = Math.min(
          2,
          1800 / Math.max(...boxes.flatMap((x) => [x.width, x.height])),
        );
        first = await render(a, scale, doc, 0);
        if (!alive) return;
        next = await render(b, scale, second, 0);
        if (!alive) return;
        const width = (canvas.width = Math.max(first.width, next.width)),
          height = (canvas.height = Math.max(first.height, next.height));
        const ctx = canvas.getContext("2d", { willReadFrequently: true });
        const pixels = (c) => {
          ctx.fillStyle = "#fff";
          ctx.fillRect(0, 0, width, height);
          ctx.drawImage(c, 0, 0);
          return ctx.getImageData(0, 0, width, height);
        };
        const img = pixels(first),
          x = img.data,
          other = pixels(next),
          y = other.data;
        const accelerated = diffGl(img, other, tol);
        let changed = accelerated ?? 0;
        if (accelerated === null)
          for (let i = 0; i < x.length; i += 4) {
            const diff = Math.max(
              Math.abs(x[i] - y[i]),
              Math.abs(x[i + 1] - y[i + 1]),
              Math.abs(x[i + 2] - y[i + 2]),
            );
            const dark =
              x[i] + x[i + 1] + x[i + 2] > y[i] + y[i + 1] + y[i + 2];
            if (diff > tol) {
              changed++;
              x[i] = dark ? 0 : 220;
              x[i + 1] = dark ? 139 : 35;
              x[i + 2] = dark ? 117 : 102;
            } else {
              x[i] =
                x[i + 1] =
                x[i + 2] =
                  154 + (y[i] + y[i + 1] + y[i + 2]) * 0.13;
            }
          }
        ctx.putImageData(img, 0, 0);
        score.dataset.changed = String(changed);
        score.title = accelerated === null ? "CPU" : "WebGL 2";
        score.textContent =
          ((100 * changed) / (width * height)).toFixed(3) +
          t("% changed", "٪ تغییر") +
          (first.width !== next.width || first.height !== next.height
            ? t(" • sizes differ", " • ابعاد متفاوت")
            : "");
        apply.disabled = false;
      } catch (e) {
        if (alive)
          score.textContent = t(
            "Cannot compare these pages.",
            "مقایسهٔ این صفحه‌ها ممکن نشد.",
          );
      } finally {
        if (first) first.width = 0;
        if (next) next.width = 0;
        controls.concat(refresh).forEach((c) => (c.disabled = false));
      }
    };
    refresh.onclick = draw;
    draw();
    const result = await answer;
    alive = false;
    if (result) await save(await bytesOf(result), "png");
  } finally {
    alive = false;
    if (canvas) canvas.width = 0;
    await task.destroy().catch(() => {});
  }
}

async function flatten(
  { $, t, num, doc, page, ask, render, batch, process, save, pdf },
  mask,
) {
  if (doc.numPages > 100)
    throw Error(
      t(
        "Extract up to 100 pages first.",
        "ابتدا حداکثر ۱۰۰ صفحه استخراج کنید.",
      ),
    );
  const warning = t(
    "All pages are rebuilt as JPEG images. This removes searchable text, links, forms, metadata and digital signatures from the copy. Review every page before sharing. The original and local drafts remain.",
    "همهٔ صفحه‌ها به تصویر JPEG تبدیل می‌شوند. متن قابل جست‌وجو، پیوندها، فرم‌ها، فراداده و امضای دیجیتال از کپی حذف می‌شوند. پیش از اشتراک‌گذاری همهٔ صفحه‌ها را بازبینی کنید. سند اصلی و پیش‌نویس‌های محلی باقی می‌مانند.",
  );
  const marks = [];
  let n = page(),
    preview,
    alive = true;
  const answer = ask(
    mask ? t("Mask areas", "پوشاندن ناحیه") : t("Image-only PDF", "فقط تصویر"),
    (mask
      ? '<div class="workbar"><button id="backMask">' +
        t("Previous", "قبلی") +
        '</button><b id="maskPage"></b><button id="nextMask">' +
        t("Next", "بعدی") +
        '</button><button id="undoMask">' +
        t("Undo on page", "واگردانی در صفحه") +
        '</button><span id="maskCount" role="status"></span></div><div class="stage"><canvas id="maskPad"></canvas></div><small>' +
        t(
          "Drag over each area with a margin. Black pixels are applied before JPEG encoding. This is not a certified redaction tool.",
          "کمی فراتر از ناحیهٔ موردنظر بکشید. ناحیه پیش از تبدیل به JPEG سیاه می‌شود. برای حذف محرمانهٔ تأییدشده طراحی نشده است.",
        ) +
        "</small>"
      : '<label>'+t("Compression","فشرده‌سازی")+'<select id="imageQuality"><option value="high">'+t("High quality","کیفیت بالا")+'</option><option value="balanced">'+t("Balanced","متعادل")+'</option><option value="small">'+t("Small size","حجم کم")+'</option></select></label>') +
      "<small>" +
      warning +
      '</small><label class="inlineCheck"><input id="confirmImage" type="checkbox">' +
      t(
        "Create an image-only copy of all pages",
        "تبدیل همهٔ صفحه‌ها به تصویر در فایل تازه",
      ) +
      "</label>",
    t("Save image-only PDF", "ذخیرهٔ PDF تصویری"),
  );
  const apply = $("apply"),
    confirm = $("confirmImage");
  let loading = mask,
    drag = null;
  const update = () => {
    apply.disabled =
      loading || !confirm.checked || !!drag || (mask && !marks.length);
    if (!mask) return;
    $("backMask").disabled = loading || n <= 1;
    $("nextMask").disabled = loading || n >= doc.numPages;
    $("undoMask").disabled = loading || !marks.some((m) => m.n === n);
    $("maskPage").textContent = num(n) + " / " + num(doc.numPages);
    $("maskCount").textContent =
      num(marks.length) + t(marks.length === 1 ? " area" : " areas", " ناحیه");
  };
  confirm.onchange = update;
  const paint = (c, i, extra) => {
    const ctx = c.getContext("2d");
    ctx.fillStyle = "#000";
    for (const m of extra ? [...marks, extra] : marks) {
      if (m.n !== i) continue;
      const left = Math.floor(m.x * c.width),
        top = Math.floor(m.y * c.height);
      ctx.fillRect(
        left,
        top,
        Math.ceil(m.r * c.width) - left,
        Math.ceil(m.b * c.height) - top,
      );
    }
  };
  if (mask) {
    const c = $("maskPad");
    const redraw = (extra) => {
      if (!preview) return;
      c.getContext("2d").drawImage(preview, 0, 0);
      paint(c, n, extra);
    };
    const load = async () => {
      loading = true;
      drag = null;
      update();
      if (preview) preview.width = 0;
      preview = null;
      c.width = 0;
      try {
        const page = await doc.getPage(n),
          v = page.getViewport({ scale: 1 });
        const rendered = await render(
          n,
          Math.min(2, 1550 / Math.max(v.width, v.height)),
          doc,
          0,
        );
        if (!alive) {
          rendered.width = 0;
          return;
        }
        preview = rendered;
        c.width = preview.width;
        c.height = preview.height;
        redraw();
      } catch (e) {
        if (alive)
          $("maskCount").textContent = t(
            "Preview unavailable",
            "نمایش ممکن نشد",
          );
      } finally {
        if (alive) {
          loading = false;
          update();
          if (!preview)
            $("maskCount").textContent = t(
              "Preview unavailable",
              "نمایش ممکن نشد",
            );
        }
      }
    };
    $("backMask").onclick = () => {
      n--;
      load();
    };
    $("nextMask").onclick = () => {
      n++;
      load();
    };
    $("undoMask").onclick = () => {
      marks.splice(
        marks.findLastIndex((m) => m.n === n),
        1,
      );
      redraw();
      update();
    };
    const point = (e) => {
      const b = c.getBoundingClientRect(),
        limit = (x) => Math.min(1, Math.max(0, x));
      return [
        limit((e.clientX - b.left) / b.width),
        limit((e.clientY - b.top) / b.height),
      ];
    };
    const rect = (e) => {
      const [x, y] = point(e);
      return {
        n,
        x: Math.min(drag.x, x),
        y: Math.min(drag.y, y),
        r: Math.max(drag.x, x),
        b: Math.max(drag.y, y),
      };
    };
    c.onpointerdown = (e) => {
      if (!preview || drag || e.button !== 0) return;
      const [x, y] = point(e);
      drag = { x, y, id: e.pointerId };
      c.setPointerCapture(e.pointerId);
      update();
    };
    c.onpointermove = (e) => {
      if (drag?.id === e.pointerId) redraw(rect(e));
    };
    c.onpointerup = (e) => {
      if (drag?.id !== e.pointerId) return;
      const m = rect(e);
      if ((m.r - m.x) * c.width > 1 && (m.b - m.y) * c.height > 1)
        marks.push(m);
      drag = null;
      redraw();
      update();
    };
    c.onpointercancel = c.onlostpointercapture = () => {
      if (drag) {
        drag = null;
        redraw();
        update();
      }
    };
    load();
  }
  update();
  const profile = $("imageQuality");
  const ok = await answer;
  alive = false;
  if (preview) preview.width = 0;
  if (!ok) return;
  const output = await batch(
    t("Preparing copy…", "آماده‌سازی کپی…"),
    async (checkpoint) => {
      const images = [],
        points = [],
        dimensions = [];
      let size = 0;
      for (let i = 1; i <= doc.numPages; i++) {
        checkpoint();
        $("progress").textContent =
          t("Rendering page ", "تبدیل صفحهٔ ") +
          num(i) +
          " / " +
          num(doc.numPages);
        const [scale,quality]=({balanced:[1.75,0.82],small:[1.25,0.68]})[profile?.value] || [2.25,0.95];
        const c = await render(i, scale, doc, 0);
        try {
          paint(c, i);
          const jpeg = await bytesOf(c, "image/jpeg",quality);
          size += jpeg.byteLength;
          if (size > 268435456)
            throw Error(
              t(
                "Image data exceeds 256 MiB. Extract a smaller range.",
                "حجم تصاویر بیشتر از ۲۵۶ مگابایت است. تعداد صفحه‌های کمتری انتخاب کنید.",
              ),
            );
          images.push(jpeg);
          points.push(c.points);
          dimensions.push([c.width, c.height]);
        } finally {
          c.width = 0;
        }
      }
      checkpoint();
      const output = await process("images", images, { dimensions, points });
      checkpoint();
      if (mask) {
        images.length = 0;
        $("progress").textContent = t(
          "Verifying the flattened copy…",
          "بررسی نسخهٔ تصویری…",
        );
        const task = pdf.getDocument({
          data: output.slice(),
          enableXfa: false,
        });
        const failure = t(
          "Mask verification failed. No file was saved.",
          "بررسی پوشش ناموفق بود. فایلی ذخیره نشد.",
        );
        try {
          const copy = await task.promise;
          if (copy.numPages !== doc.numPages || (await copy.getAttachments()))
            throw Error(failure);
          for (let i = 1; i <= copy.numPages; i++) {
            checkpoint();
            const page = await copy.getPage(i);
            if (
              (await page.getTextContent()).items.some((x) => x.str) ||
              (await page.getAnnotations()).length
            )
              throw Error(failure);
            const zones = marks.filter((m) => m.n === i);
            if (!zones.length) continue;
            const c = await render(i, 2.25, copy, 0);
            try {
              const ctx = c.getContext("2d", { willReadFrequently: true });
              for (const m of zones) {
                for (const u of [0.25, 0.5, 0.75])
                  for (const v of [0.25, 0.5, 0.75]) {
                    const x = Math.floor(c.width * (m.x + (m.r - m.x) * u)),
                      y = Math.floor(c.height * (m.y + (m.b - m.y) * v));
                    const rgba = ctx.getImageData(x, y, 1, 1).data;
                    if (rgba[3] < 250 || Math.max(...rgba.slice(0, 3)) > 60)
                      throw Error(failure);
                  }
              }
            } finally {
              c.width = 0;
            }
          }
        } finally {
          await task.destroy().catch(() => {});
        }
      }
      checkpoint();
      return output;
    },
  );
  if (output) await save(output);
}
