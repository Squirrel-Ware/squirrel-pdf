import { guide } from "./guide.js";
import { catalog, explainHome, describeToolbar, shortcuts } from "./catalog.js";
import { studio, studioTools, standalone } from "./studio.js";
import { workspace } from "./workbench.js";
import {
  queueDraft,
  cancelDraft,
  readDraft,
  listDrafts,
  removeDraft,
  enabled,
  setRecovery,
  settle,
} from "./recovery.js";
let restoredKey = null;
import * as pdf from "./pdf/pdf.min.mjs";
import {
  PDFViewer,
  EventBus,
  PDFLinkService,
  PDFFindController,
} from "./pdf/pdf_viewer.mjs";
import { msg, localize, language, englishTitle, localText, languages } from "./language.js";
const $ = (id) => document.getElementById(id),
  all = (s) => [...document.querySelectorAll(s)],
  enc = new TextEncoder(),
  dec = new TextDecoder();
function icon(node, key) {
  const el = node.tagName === "I" ? node : document.createElement("i");
  el.style.setProperty("--icon", 'url("icons/' + key + '.svg")');
  if (el !== node) {
    node.prepend(el);
    if (node.title) node.setAttribute("aria-label", node.title);
  }
}
const inBrowser = document.body.dataset.browser === "1";
if (inBrowser) {
  $("recovery").hidden=true;
  if (!localStorage.getItem("avan.theme.v2"))
    localStorage.setItem(
      "avan.theme.v2",
      location.hash.endsWith("light") ? "0" : "1",
    );
  localize(
    localStorage.getItem("avan.language") ||
      location.hash.slice(1).split("-")[0],
  );
  setInterval(
    () =>
      request("ping", new Uint8Array([0])).catch(() =>
        notify("Browser session expired. Reopen Squirrel PDF."),
      ),
    30000,
  );
  window.addEventListener("beforeunload", (e) => {
    if (dirty) {
      e.preventDefault();
      e.returnValue = "";
    }
  });
} else localize(language());
all("[data-icon]").forEach((n) => icon(n, n.dataset.icon));
const action = (id, fn) => ($(id).onclick = () => guard(fn));
let toastTimer;
function notify(msg) {
  clearTimeout(toastTimer);
  $("toast").hidden = false;
  $("toast").textContent = msg;
  toastTimer = setTimeout(() => ($("toast").hidden = true), 4500);
}
async function guard(fn) {
  try {
    await fn();
  } catch (err) {
    console.error(err);
    notify(err?.message || String(err));
  }
}
async function busy(text, fn) {
  $("progress").textContent = text;
  $("busy").hidden = false;
  try {
    return await fn();
  } finally {
    $("busy").hidden = true;
  }
}
function dialog(title, html) {
  $("heading").textContent = title;
  $("content").innerHTML = html;
  $("modal").showModal();
  $("modal").scrollTop=0;
}
action("cancel", () => $("modal").close());
const apply = (label = msg("ذخیرهٔ کپی")) =>
  '<button class="primary" id="apply">' + label + "</button>";
function ask(title, html, label, read = () => true) {
  return new Promise((resolve) => {
    dialog(title, html + apply(label));
    let answer = null;
    $("modal").onclose = () => {
      if ($("modal").open) return;
      $("modal").onclose = null;
      $("content").replaceChildren();
      resolve(answer);
    };
    action("apply", () => {
      answer = read();
      if (answer !== null) $("modal").close();
    });
    const first = $("content").querySelector("input");
    if (first) {
      first.focus();
      first.onkeydown = (e) => {
        if (e.key === "Enter") $("apply").click();
      };
    }
  });
}
function files(types, multi = false) {
  return new Promise((resolve) => {
    const el = document.createElement("input");
    el.type = "file";
    el.accept = types;
    el.multiple = multi;
    el.onchange = () => resolve([...el.files]);
    el.oncancel = () => resolve([]);
    el.click();
  });
}
async function request(path, data) {
  const r = await fetch("./api/" + path, {
    method: "POST",
    headers: {
      "X-Avan": "1",
      "X-Squirrel-PDF-Lang": language(),
      "Content-Type": "application/octet-stream",
    },
    body: data,
  });
  if (!r.ok) throw Error(msg(await r.text()) || msg("عملیات انجام نشد"));
  return new Uint8Array(await r.arrayBuffer());
}
async function process(op, parts, params = {}, endpoint = "process") {
  const sizes = parts.map((p) => p.byteLength);
  if (sizes.reduce((a, b) => a + b, 0) > 268435456)
    throw Error(msg("مجموع ورودی‌ها باید حداکثر ۲۵۶ مگابایت باشد"));
  const h = enc.encode(JSON.stringify({ op, sizes, ...params }));
  const len = new DataView(new ArrayBuffer(4));
  len.setUint32(0, h.length, true);
  return request(endpoint, await new Blob([len, h, ...parts]).arrayBuffer());
}
async function save(data, ext = "pdf") {
  if (inBrowser) {
    if (window.showSaveFilePicker) {
      try {
        const handle = await showSaveFilePicker({
          suggestedName: "Squirrel-PDF-copy." + ext,
        });
        if ((await handle.getFile()).size > 0)
          throw Error(
            localText("Choose a new file name.", "نام تازه انتخاب کنید."),
          );
        const stream = await handle.createWritable();
        await stream.write(data);
        await stream.close();
        return true;
      } catch (e) {
        if (e.name === "AbortError") return false;
        if (e.name !== "SecurityError" && e.name !== "NotAllowedError") throw e;
      }
    }
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([data]));
    a.download = "Squirrel-PDF-copy." + ext;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 60000);
    notify(
      localText(
        "Download requested. Check your Downloads folder.",
        "درخواست دانلود ارسال شد. پوشهٔ دانلود را بررسی کنید.",
      ),
    );
    return false;
  }
  const ok = (await request("save/" + ext, data))[0] === 1;
  if (ok) notify(msg("فایل جدید ذخیره شد"));
  return ok;
}
const bus = new EventBus(),
  links = new PDFLinkService({ eventBus: bus });
// Keep the character count unchanged so PDF.js can map each hit back to the text layer.
class LocalFindController extends PDFFindController {
  match(query, content, index) {
    const fold = (s) =>
      latin(s).replace(/[يى]/g, "ی").replace(/ك/g, "ک").replace(/[ۀە]/g, "ه");
    if (typeof query !== "string") return super.match(query, content, index);
    const q = fold(query),
      line = fold(content);
    const direct = super.match(q, line, index);
    if (direct?.length || !/[آ-ی]/.test(q)) return direct;
    // Some RTL text runs are exposed in visual order, including OCR words.
    const words = q
      .split(/\s+/)
      .map((w) => (/[آ-ی]/.test(w) ? [...w].reverse().join("") : w));
    const alternative = [
      ...new Set([words.join(" "), words.reverse().join(" ")]),
    ];
    return super.match(alternative, line, index);
  }
}
const finder = new LocalFindController({ eventBus: bus, linkService: links });
links.addLinkAttributes = (a, url) => {
  a.title = url;
  a.href = "#";
  a.onclick = (e) => {
    e.preventDefault();
    dialog(
      msg("پیوند خارجی"),
      msg(
        '<p>نشانی را برای باز کردن در مرورگر کپی کنید.</p><textarea id="url" readonly dir="ltr"></textarea>',
      ),
    );
    $("url").value = url;
    $("url").select();
  };
};
const viewer = new PDFViewer({
  container: $("container"),
  viewer: $("viewer"),
  eventBus: bus,
  linkService: links,
  findController: finder,
  imageResourcesPath: "pdf/images/",
  enablePermissions: true,
  enableAutoLinking: false,
  annotationEditorHighlightColors:
    "yellow=#fff066,green=#80ed99,pink=#ffb3c6,blue=#92d9ff",
  maxCanvasPixels: 16777216,
});
links.setViewer(viewer);
let currentTask,
  doc,
  dirty = false,
  edited = false,
  thumbObserver,
  marks = [],
  key = "",
  fileSize = 0,
  mode = 0,
  permissions = null;
const page = () => viewer.currentPageNumber;
const allow = (p) => !permissions || permissions.has(pdf.PermissionFlag[p]);
const check = (p) => {
  if (!allow(p)) throw Error(msg("مجوز این عملیات در سند وجود ندارد"));
};
const num = (n) => n.toLocaleString(language() === "fa" ? "fa-IR" : "en-US");
const latin = (s) =>
  s
    .replace(/[۰-۹٠-٩]/g, (ch) => String(ch.charCodeAt(0) % 16))
    .replaceAll("،", ",");
function setDirty(value) {
  dirty = value;
  if (!value) cancelDraft();
  $("changed").hidden = !value;
  window.ipc?.postMessage(value ? "dirty" : "clean");
}
async function canLeave() {
  return (
    !dirty ||
    (await ask(
      msg("تغییرات ذخیره نشده"),
      msg("<p>تغییرات این سند کنار گذاشته شود؟</p>"),
      msg("کنار گذاشتن تغییرات"),
    ))
  );
}
function shutdown() {
  restoredKey = null;
  thumbObserver?.disconnect();
  hideFind();
  setDirty(false);
  document.body.classList.remove("reading", "night");
  $("night").classList.remove("on");
  $("filename").textContent = "";
  $("query").value = "";
  $("custom").hidden = true;
  if (doc) {
    const old = currentTask;
    doc = null;
    currentTask = null;
    viewer.setDocument(null);
    links.setDocument(null);
    old.destroy().catch(console.warn);
  }
  for (const id of ["thumbs", "toc", "marks"]) $(id).replaceChildren();
}
async function pick(actionAfter) {
  const [f] = await files(".pdf");
  if (f) await open(f, actionAfter);
}
async function open(file, actionAfter) {
  if (file.size > 268435456)
    throw Error(msg("حداکثر حجم ورودی ۲۵۶ مگابایت است"));
  if (!(await canLeave())) return;
  await busy(msg("باز کردن سند…"), async () => {
    const base = new URL("./pdf/", location.href).href;
    if (!pdf.GlobalWorkerOptions.workerSrc) {
      const worker = await fetch(base + "pdf.worker.min.mjs");
      pdf.GlobalWorkerOptions.workerSrc = URL.createObjectURL(
        new Blob([await worker.arrayBuffer()], { type: "text/javascript" }),
      );
    }
    const task = pdf.getDocument({
      enableHWA: true,
      data: await file.arrayBuffer(),
      cMapUrl: base + "cmaps/",
      standardFontDataUrl: base + "standard_fonts/",
      wasmUrl: base + "wasm/",
      iccUrl: base + "iccs/",
      useWorkerFetch: false,
      enableXfa: false,
      stopAtErrors: false,
    });
    let cancelled = false;
    task.onPassword = async (update, reason) => {
      const pass = await ask(
        reason === 2 ? msg("رمز درست نیست") : msg("سند رمزدار است"),
        msg(
          '<input id="pass" type="password" dir="auto" placeholder="رمز ورود" autocomplete="off">',
        ),
        msg("باز کردن"),
        () => $("pass").value,
      );
      cancelled = pass === null;
      update(cancelled ? Error("cancelled") : pass);
    };
    let incoming;
    try {
      incoming = await task.promise;
      await incoming.getPage(1);
    } catch (e) {
      await task.destroy().catch(() => {});
      if (cancelled) return;
      throw Error(msg("باز کردن سند ممکن نشد. ") + e.message);
    }
    shutdown();
    currentTask = task;
    doc = incoming;
    fileSize = file.size;
    edited = false;
    key = "avan-" + doc.fingerprints[0];
    const saved = JSON.parse(localStorage.getItem(key) || "{}");
    marks = saved.marks || [];
    permissions = await doc.getPermissions();
    doc.annotationStorage.onSetModified = () => {
      edited = true;
      setDirty(true);
      backup();
    };
    $("filename").textContent = file.name;
    $("filename").title = file.name;
    $("total").textContent = doc.numPages;
    document.body.classList.add("reading");
    const ready = new Promise((resolve) =>
      bus.on("pagesinit", resolve, { once: true }),
    );
    links.setDocument(doc);
    viewer.setDocument(doc);
    await ready;
    viewer.currentScaleValue = "auto";
    viewer.currentPageNumber = Math.min(saved.page || 1, doc.numPages);
    showMode(0);
    showTab("thumbs");
    thumbnails();
    updatePage();
    outline(doc);
    $("spread").classList.remove("on");
    if (actionAfter) setTimeout(() => guard(() => tool(actionAfter)), 100);
  });
}
action("open", () => pick());
action("browse", () => pick());
action("close", async () => {
  if (await canLeave()) shutdown();
});
window.ondragover = (e) => {
  e.preventDefault();
  if (!doc && e.dataTransfer.types.includes("Files")) $("dropbox").classList.add("ready");
};
window.addEventListener("dragleave", (e) => {
  if (!e.relatedTarget) $("dropbox").classList.remove("ready");
});
window.ondrop = (e) => {
  $("dropbox").classList.remove("ready");
  if (e.defaultPrevented) return;
  e.preventDefault();
  if (!$("busy").hidden || $("modal").open) return;
  const f = e.dataTransfer.files[0];
  if (f) guard(() => open(f));
};
function remember() {
  if (doc) localStorage.setItem(key, JSON.stringify({ marks, page: page() }));
}
function updatePage() {
  if (!doc) return;
  $("page").value = page();
  document.querySelector("footer").style.setProperty("--read", (100 * page() / doc.numPages) + "%");
  $("prev").disabled = page() <= 1;
  $("next").disabled = page() >= doc.numPages;
  $("status").textContent =
    msg("صفحهٔ ") + num(page()) + msg(" از ") + num(doc.numPages);
  const target = $("thumbs").children[page() - 1];
  $("thumbs").querySelector(".on")?.classList.remove("on");
  if (target) {
    target.classList.add("on");
    target.scrollIntoView({ block: "nearest" });
  }
  $("mark").classList.toggle("on", marks.includes(page()));
  remember();
}
bus.on("pagechanging", updatePage);
bus.on(
  "scalechanging",
  (e) => ($("scale").textContent = Math.round(e.scale * 100) + "%"),
);
bus.on("pagerendered", (e) => {
  if (e.error) notify(msg("خطا در نمایش صفحهٔ ") + num(e.pageNumber));
});
function jump(n) {
  if (doc && Number.isInteger(n) && n >= 1 && n <= doc.numPages)
    viewer.currentPageNumber = n;
  else $("page").value = page();
}
$("page").onchange = () => jump(Number(latin($("page").value)));
$("page").onkeydown = (e) => {
  if (e.key === "Enter") $("page").blur();
};
action("prev", () => jump(page() - 1));
action("next", () => jump(page() + 1));
action("in", () => viewer.increaseScale());
action("out", () => viewer.decreaseScale());
action("scale", () => (viewer.currentScaleValue = "page-actual"));
action("width", () => (viewer.currentScaleValue = "page-width"));
action("fit", () => (viewer.currentScaleValue = "page-fit"));
action("rotate", () => {
  viewer.pagesRotation = (viewer.pagesRotation + 90) % 360;
  notify(msg("فقط نما چرخید. برای ذخیرهٔ چرخش از مدیریت صفحات استفاده کنید."));
});
action("spread", () => {
  viewer.spreadMode = viewer.spreadMode ? 0 : 1;
  $("spread").classList.toggle("on", !!viewer.spreadMode);
  viewer.currentScaleValue = "page-width";
});
action("night", () =>
  $("night").classList.toggle("on", document.body.classList.toggle("night")),
);
function updateThemeButton() {
  const dark = document.body.classList.contains("dark");
  const label = msg(dark ? "نمایش روشن" : "نمایش تیره");
  $("theme").title = label;
  $("theme").setAttribute("aria-label", label);
  icon($("theme").firstChild, dark ? "sun" : "moon");
}
function theme(dark) {
  document.body.classList.toggle("dark", dark);
  localStorage.setItem("avan.theme.v2", dark ? "1" : "0");
  updateThemeButton();
  window.ipc?.postMessage(dark ? "theme:dark" : "theme:light");
}
theme(localStorage.getItem("avan.theme.v2") !== "0");
action("theme", () => theme(!document.body.classList.contains("dark")));
action("side", () => {
  const a = document.querySelector("aside");
  a.hidden = !a.hidden;
  viewer.currentScaleValue = viewer.currentScaleValue;
  viewer.update();
});
function showTab(tab) {
  all("[data-tab]").forEach((b) => {
    const show = b.dataset.tab === tab;
    b.classList.toggle("on", show);
    $(b.dataset.tab).hidden = !show;
  });
  if (tab === "thumbs")
    $("thumbs").querySelector(".on")?.scrollIntoView({ block: "nearest" });
  if (tab === "marks") renderMarks();
}
all("[data-tab]").forEach((b) => (b.onclick = () => showTab(b.dataset.tab)));
function thumbnails() {
  const current = doc;
  thumbObserver = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const b = entry.target;
        if (!entry.isIntersecting) {
          b.dataset.visible = "";
          const old = b.querySelector("canvas");
          if (old) {
            b.style.minHeight = b.offsetHeight + "px";
            old.width = 0;
            old.remove();
          }
          continue;
        }
        b.dataset.visible = "1";
        if (b.dataset.busy || b.querySelector("canvas")) continue;
        b.dataset.busy = "1";
        guard(async () => {
          const p = await current.getPage(+b.dataset.page);
          if (doc !== current || !b.dataset.visible) return;
          const v = p.getViewport({ scale: 1 }),
            vp = p.getViewport({
              scale: Math.min(236 / v.width, 316 / v.height),
            });
          const canvas = document.createElement("canvas");
          canvas.width = vp.width;
          canvas.height = vp.height;
          await p.render({ canvas, viewport: vp }).promise;
          if (doc === current && b.dataset.visible) b.prepend(canvas);
          else canvas.width = 0;
        }).finally(() => {
          b.dataset.busy = "";
        });
      }
    },
    { root: $("thumbs"), rootMargin: "180px" },
  );
  for (let i = 1; i <= doc.numPages; i++) {
    const b = document.createElement("button");
    b.textContent = num(i);
    b.dataset.page = i;
    b.onclick = () => jump(i);
    $("thumbs").append(b);
    thumbObserver.observe(b);
  }
}
async function outline(current) {
  const entries = await current.getOutline().catch(() => null);
  if (current !== doc) return;
  function draw(items, depth) {
    for (const item of items) {
      const b = document.createElement("button");
      b.textContent = item.title;
      b.style.marginInlineStart = Math.min(depth * 9, 45) + "px";
      b.onclick = () =>
        guard(() =>
          item.dest
            ? links.goToDestination(item.dest)
            : notify(msg("این عنوان مقصد داخلی ندارد")),
        );
      $("toc").append(b);
      if (item.items?.length && depth < 32) draw(item.items, depth + 1);
    }
  }
  if (entries?.length) draw(entries, 0);
  else $("toc").textContent = msg("این سند فهرست ندارد.");
}
function toggleMark(n) {
  marks = marks.includes(n)
    ? marks.filter((m) => m !== n)
    : [...marks, n].sort((a, b) => a - b);
  updatePage();
  renderMarks();
}
action("mark", () => toggleMark(page()));
function renderMarks() {
  $("marks").innerHTML = msg("<small>نشانک‌های محلی این سند</small>");
  for (const n of marks) {
    const row = document.createElement("div");
    row.className = "row";
    row.innerHTML =
      msg("<button>صفحهٔ ") +
      num(n) +
      msg('</button><button title="حذف"></button>');
    row.firstChild.onclick = () => jump(n);
    icon(row.lastChild, "x");
    row.lastChild.onclick = () => toggleMark(n);
    $("marks").append(row);
  }
}
function find(again = false, reverse = false) {
  bus.dispatch("find", {
    source: window,
    type: again ? "again" : "",
    query: $("query").value,
    caseSensitive: false,
    entireWord: $("whole").checked,
    highlightAll: true,
    findPrevious: reverse,
    matchDiacritics: false,
  });
}
function hideFind() {
  $("searchbar").hidden = true;
  $("count").textContent = "";
  bus.dispatch("findbarclose", { source: window });
}
action("find", () => {
  $("searchbar").hidden = false;
  $("query").focus();
  $("query").select();
  find();
});
action("stop", hideFind);
action("up", () => find(true, true));
action("down", () => find(true));
$("query").oninput = $("whole").onchange = () => find();
$("query").onkeydown = (e) => {
  if (e.key === "Enter") find(true, e.shiftKey);
};
for (const name of ["updatefindmatchescount", "updatefindcontrolstate"])
  bus.on(name, ({ matchesCount: m, state }) => {
    $("count").textContent =
      state === 1
        ? msg("پیدا نشد")
        : m?.total
          ? num(m.current) + msg(" از ") + num(m.total)
          : "";
  });
const params = {
  3: ["#145484", 16, 6, 64, 12, 11, "روی صفحه کلیک کنید و بنویسید."],
  9: ["#fff066", 12, 4, 36, 31, 32, "متن را انتخاب کنید یا روی صفحه بکشید."],
  15: [
    "#1551a1",
    2,
    1,
    18,
    21,
    22,
    "برای نوشتن یا طراحی، قلم را روی صفحه بکشید.",
  ],
  13: ["", 0, 0, 0, 0, 0, "تصویر را جابه‌جا کنید یا اندازهٔ آن را تغییر دهید."],
};
function option(type, value) {
  bus.dispatch("switchannotationeditorparams", { source: window, type, value });
}
function showMode(m) {
  mode = m;
  all("[data-mode]").forEach((b) =>
    b.classList.toggle("on", +b.dataset.mode === m),
  );
  $("custom").hidden = !m;
  if (!params[m]) return;
  const [color, size, min, max, c, s, hint] = params[m];
  $("hint").textContent = msg(hint);
  $("color").hidden = $("size").hidden = m === 13;
  if (m === 13) return;
  $("color").value = color;
  $("size").min = min;
  $("size").max = max;
  $("size").value = size;
  option(c, color);
  option(s, size);
}
function setMode(m) {
  if (viewer.annotationEditorMode === -1) {
    if (m) throw Error(msg("امکان ویرایش این سند وجود ندارد"));
    return;
  }
  if (viewer.annotationEditorMode !== m)
    viewer.annotationEditorMode = { mode: m };
  else showMode(m);
}
$("color").oninput = () => {
  params[mode][0] = $("color").value;
  option(params[mode][4], $("color").value);
};
$("size").oninput = () => {
  params[mode][1] = +$("size").value;
  option(params[mode][5], +$("size").value);
};
bus.on("annotationeditormodechanged", (e) => showMode(e.mode));
bus.on("switchannotationeditormode", (e) => (viewer.annotationEditorMode = e));
all("[data-mode]").forEach(
  (b) => (b.onclick = () => guard(() => setMode(+b.dataset.mode))),
);
action("done", () => setMode(0));
for (const name of ["undo", "redo"])
  action(name, () => bus.dispatch("editingaction", { source: window, name }));
async function stamp(file) {
  if (viewer.annotationEditorMode !== 13) {
    const ready = new Promise((resolve) => {
      const listener = (e) => {
        if (e.mode === 13) {
          bus.off("annotationeditormodechanged", listener);
          resolve();
        }
      };
      bus.on("annotationeditormodechanged", listener);
    });
    setMode(13);
    await Promise.race([
      ready,
      new Promise((_, reject) =>
        setTimeout(() => reject(Error(msg("درج تصویر انجام نشد"))), 4500),
      ),
    ]);
  }
  option(2, { bitmapFile: file });
}
action("stamp", async () => {
  const [f] = await files("image/png,image/jpeg");
  if (f) {
    if (!["image/png", "image/jpeg"].includes(f.type) || f.size > 33554432)
      throw Error(msg("تصویر JPG یا PNG تا ۳۲ مگابایت انتخاب کنید"));
    await stamp(f);
  }
});
action("sign", () => {
  dialog(
    msg("امضای دستی"),
    msg(
      '<p>با ماوس یا قلم امضا کنید. امضا مانند تصویر درج می‌شود و گواهی دیجیتال ندارد.</p><canvas width="960" height="340" id="pad"></canvas><div class="row"><button id="clear">پاک کردن</button>',
    ) +
      apply(msg("درج امضا")) +
      "</div>",
  );
  const pad = $("pad"),
    ctx = pad.getContext("2d");
  let active = false,
    drawn = false;
  ctx.lineWidth = 4;
  ctx.lineCap = "round";
  ctx.strokeStyle = "#122f62";
  function point(e) {
    const r = pad.getBoundingClientRect();
    return [
      ((e.clientX - r.left) * 960) / r.width,
      ((e.clientY - r.top) * 340) / r.height,
    ];
  }
  pad.onpointerdown = (e) => {
    pad.setPointerCapture(e.pointerId);
    active = true;
    ctx.beginPath();
    ctx.moveTo(...point(e));
  };
  pad.onpointermove = (e) => {
    if (active) {
      ctx.lineTo(...point(e));
      ctx.stroke();
      drawn = true;
    }
  };
  pad.onpointercancel = pad.onpointerup = () => (active = false);
  action("clear", () => {
    ctx.clearRect(0, 0, 960, 340);
    drawn = false;
  });
  action("apply", async () => {
    if (!drawn) return;
    const blob = await new Promise((r) => pad.toBlob(r));
    $("modal").close();
    await stamp(new File([blob], "signature.png", { type: "image/png" }));
  });
});
async function snapshot() {
  document.activeElement?.blur();
  setMode(0);
  await new Promise((resolve) => setTimeout(resolve, 150));
  await settle();
  try {
    return await (edited || doc.annotationStorage.size
      ? doc.saveDocument()
      : doc.getData());
  } finally {
    backup();
  }
}
action("save", () =>
  busy(msg("ذخیرهٔ سند…"), async () => {
    if (await save(await snapshot())) {
      setDirty(false);
      if (restoredKey) await removeDraft(restoredKey);
      restoredKey = null;
    } else backup();
  }),
);
const tools = {
  board: ["layout-grid", "چیدمان تصویری"],
  compare: ["arrow-left-right", "مقایسهٔ تصویری"],
  mask: ["shield-check", "پوشاندن ناحیه"],
  ocr: ["scan-text", "تشخیص متن دسته‌ای"],
  pngzip: ["images", "تصاویر در ZIP"],
  flat: ["file-output", "فقط تصویر"],
  crop: ["layout-grid", "برش حاشیه"],
  watermark: ["type", "واترمارک"],
  numbers: ["file-text", "شماره‌گذاری"],
  assemble: ["layout-grid", "مدیریت صفحات"],
  merge: ["file-stack", "ادغام فایل‌ها"],
  images: ["images", "تصویر به PDF"],

  text: ["file-text", "استخراج متن سند"],
  png: ["image-down", "صفحه به PNG"],
  protect: ["lock-keyhole", "رمزگذاری"],
  compress: ["minimize", "فشرده‌سازی"],
  metadata: ["notebook-pen", "ویرایش مشخصات"],
  info: ["info", "مشخصات سند"],
  split: ["file-output", "تفکیک به ZIP"],
  docx: ["file-text", "متن به Word"],
};
function launchFromDialog(id) {
  const modal=$("modal");
  modal.addEventListener("close",()=>guard(()=>tool(id)),{once:true});
  modal.close();
}
function updateHome() {
  explainHome(localText);
  shortcuts({t:localText,tools,studioTools,english:englishTitle,icon,launch:id=>guard(()=>tool(id))});
}
action("searchHome", () => $("more").click());
action("learn", () => $("help").click());
window.addEventListener("storage",e=>{
  if(e.key==="avan.favoriteTools.v1")updateHome();
  if(e.key==="avan.largerText")document.body.classList.toggle("readable",e.newValue==="1");
});
action("openTools", () => $("more").click());
action("allActions", () => $("more").click());
action("studioActions", () => {
  $("more").click();
  $("group-studio").click();
  $("toolFilter").focus();
});
action("more", () => {
  dialog(
    msg("ابزارها"),
    msg(
      '<div class="tools" id="tools"></div><small>خروجی در فایل تازه ذخیره می‌شود. بازنویسی سند ممکن است اعتبار امضای دیجیتال را از بین ببرد.</small>',
    ),
  );
  catalog({
    root: $("tools"), t: localText, tools, studioTools, english: englishTitle, icon, num,
    launch: launchFromDialog, onChange: updateHome,
  });
});
all("[data-go]").forEach(
  (b) => (b.onclick = () => guard(() => tool(b.dataset.go))),
);
action("info", () => tool("info"));
const note = () =>
  msg(
    "<small>این عملیات ممکن است فهرست، پیوندها، فرم‌های تعاملی و امضای دیجیتال را حفظ نکند. برای حذف امن اطلاعات حساس مناسب نیست.</small>",
  );
async function combine(images) {
  const accept = images ? "image/jpeg,image/png" : ".pdf";
  const list = await files(accept, true);
  if (!list.length) return;
  dialog(
    images ? msg("ساخت PDF از عکس‌ها") : msg("ادغام فایل‌های PDF"),
    msg(
      '<p>فایل‌ها از بالا به پایین در خروجی قرار می‌گیرند.</p><div id="queue"></div><button id="addfile" class="sub">افزودن فایل</button>',
    ) +
      (images ? "" : note()) +
      apply(msg("ساخت فایل جدید")),
  );
  function draw() {
    $("queue").replaceChildren();
    $("apply").disabled = list.length < (images ? 1 : 2);
    list.forEach((f, i) => {
      const row = document.createElement("div");
      row.className = "row";
      const label = document.createElement("bdi");
      label.textContent = f.name;
      label.className = "grow";
      row.append(label);
      for (const [delta, key] of [
        [-1, "move-up"],
        [1, "move-down"],
        [0, "trash-2"],
      ]) {
        const b = document.createElement("button");
        b.disabled = i + delta < 0 || i + delta >= list.length;
        icon(b, key);
        b.title =
          delta === 0 ? msg("حذف") : delta > 0 ? msg("پایین") : msg("بالا");
        b.onclick = () => {
          list.splice(i, 1);
          if (delta) list.splice(i + delta, 0, f);
          draw();
        };
        row.append(b);
      }
      $("queue").append(row);
    });
  }
  draw();
  action("addfile", async () => {
    list.push(...(await files(accept, true)));
    draw();
  });
  action("apply", async () => {
    $("modal").close();
    await busy(msg("ساخت سند…"), async () => {
      if (list.reduce((a, f) => a + f.size, 0) > 268435456)
        throw Error(msg("مجموع حجم ورودی‌ها بیشتر از ۲۵۶ مگابایت است"));
      const parts = [],
        dimensions = [];
      for (const f of list) {
        if (!images) {
          parts.push(await f.arrayBuffer());
          continue;
        }
        if (!["image/png", "image/jpeg"].includes(f.type))
          throw Error(msg("تصویر JPG یا PNG انتخاب کنید"));
        const bitmap = await createImageBitmap(f);
        const scale = Math.min(1, 4000 / Math.max(bitmap.width, bitmap.height));
        const c = document.createElement("canvas");
        c.width = Math.max(1, Math.round(bitmap.width * scale));
        c.height = Math.max(1, Math.round(bitmap.height * scale));
        const ctx = c.getContext("2d");
        ctx.fillStyle = "white";
        ctx.fillRect(0, 0, c.width, c.height);
        ctx.drawImage(bitmap, 0, 0, c.width, c.height);
        bitmap.close();
        parts.push(
          await (
            await new Promise((r) => c.toBlob(r, "image/jpeg", 0.94))
          ).arrayBuffer(),
        );
        dimensions.push([c.width, c.height]);
        c.width = 0;
      }
      await save(
        await process(images ? "images" : "assemble", parts, { dimensions }),
      );
    });
  });
}
async function render(n, scale = 2, source = doc, turn = viewer.pagesRotation) {
  const p = await source.getPage(n);
  const vp = p.getViewport({ scale: 1 });
  scale = Math.min(
    scale,
    5000 / Math.max(vp.width, vp.height),
    Math.sqrt(15000000 / (vp.width * vp.height)),
  );
  const viewport = p.getViewport({
    scale,
    rotation: (p.rotate + turn) % 360,
  });
  const canvas = document.createElement("canvas");
  canvas.width = Math.ceil(viewport.width);
  const actual = p.getViewport({ scale: 1, rotation: (p.rotate + turn) % 360 });
  canvas.points = [actual.width, actual.height];
  canvas.height = Math.ceil(viewport.height);
  await p.render({
    canvas,
    viewport,
    intent: "print",
    annotationMode: pdf.AnnotationMode.ENABLE_STORAGE,
  }).promise;
  return canvas;
}
async function batch(title, fn) {
  const stop = $("abortJob");
  let cancelled = false;
  stop.textContent = localText("Cancel", "لغو");
  stop.hidden = false;
  stop.disabled = false;
  stop.onclick = () => {
    cancelled = true;
    stop.disabled = true;
    stop.textContent = localText("Stopping…", "در حال توقف…");
  };
  const checkpoint = () => {
    if (cancelled) throw new DOMException("Cancelled", "AbortError");
  };
  try {
    return await busy(title, () => fn(checkpoint));
  } catch (e) {
    if (!cancelled) throw e;
    notify(localText("Cancelled", "لغو شد"));
    return null;
  } finally {
    stop.onclick = null;
    stop.hidden = true;
  }
}
const rangeInput = () =>
  "<label>" +
  localText(
    "Pages in order, up to 100 (e.g. 3, 5-7)",
    "ترتیب صفحه‌ها، حداکثر ۱۰۰ صفحه (مثلاً ۳،۵-۷)",
  ) +
  '<input id="range" dir="ltr" value="' +
  page() +
  '"></label><small id="rangeError" role="alert"></small>';
function rangeValue() {
  const output = new Set();
  for (const item of latin($("range").value).split(",")) {
    const m = /^\s*(\d+)\s*(?:-\s*(\d+)\s*)?$/.exec(item);
    const a = Number(m?.[1]),
      b = Number(m?.[2] ?? a);
    if (
      !(a >= 1 && a <= doc.numPages && b >= 1 && b <= doc.numPages) ||
      Math.abs(b - a) >= 100
    ) {
      $("rangeError").textContent = msg("بازهٔ صفحات معتبر نیست.");
      return null;
    }
    for (let i = 0; i <= Math.abs(b - a); i++)
      output.add(a + i * (b < a ? -1 : 1));
    if (output.size > 100) {
      $("rangeError").textContent = msg("بازهٔ صفحات معتبر نیست.");
      return null;
    }
  }
  return [...output];
}
async function pngzip() {
  check("COPY");
  const pages = await ask(
    msg("تصاویر در ZIP"),
    rangeInput(),
    msg("ساخت فایل ZIP"),
    rangeValue,
  );
  if (!pages) return;
  const output = await batch(msg("تهیهٔ خروجی…"), async (checkpoint) => {
    const images = [];
    let total = 0;
    for (const n of pages) {
      checkpoint();
      $("progress").textContent =
        "PNG  •  " + num(images.length + 1) + " / " + num(pages.length);
      const canvas = await render(n);
      try {
        const blob = await new Promise((r) => canvas.toBlob(r));
        if (!blob || (total += blob.size) > 268435456)
          throw Error(msg("مجموع ورودی‌ها باید حداکثر ۲۵۶ مگابایت باشد"));
        images.push(await blob.arrayBuffer());
      } finally {
        canvas.width = 0;
      }
    }
    checkpoint();
    const bytes = await process("pngzip", images, { indices: pages });
    checkpoint();
    return bytes;
  });
  if (output) await save(output, "zip");
}
async function ocr(entire = false) {
  check("COPY");
  const selection = await ask(
    msg("تشخیص متن دسته‌ای"),
    msg(
      '<p>زبان متن روی تصویر را انتخاب کنید. نتیجه را پیش از استفاده بررسی کنید.</p><select id="lang"><option value="fas+eng">فارسی و انگلیسی</option><option value="fas">فارسی</option><option value="eng">انگلیسی</option></select>',
    ) +
      rangeInput() +
      '<label class="inlineCheck"><input id="allOCR" type="checkbox"' + (entire ? " checked" : "") + '>' +
      localText(
        "Entire document • overrides range",
        "کل سند • بدون محدودیت بازه",
      ) +
      "</label><small>" +
      localText(
        "Large outputs are limited by memory and 256 MiB per export.",
        "خروجی‌های بزرگ به حافظه و سقف ۲۵۶ مگابایت هر خروجی محدودند.",
      ) +
      "</small><label>" +
      localText("Output", "خروجی") +
      '<select id="ocrFormat"><option value="text">' +
      localText("Review text • TXT or Word", "بازبینی متن • TXT یا Word") +
      '</option><option value="pdf">' +
      localText("Searchable PDF", "PDF قابل جست‌وجو") +
      "</option></select></label><small>" +
      localText(
        "Searchable PDF creates a new copy with page images and an OCR text layer. Review recognition errors. Links, forms and signatures are flattened.",
        "در PDF قابل جست‌وجو تصویر صفحه‌ها و لایهٔ متن تشخیص‌داده‌شده در کپی تازه ذخیره می‌شوند. خطاهای متن را بازبینی کنید. پیوندها، فرم‌ها و امضاها به تصویر تبدیل می‌شوند.",
      ) +
      "</small>",
    msg("شروع تشخیص"),
    () => {
      const pages = $("allOCR").checked
        ? Array.from({ length: doc.numPages }, (_, i) => i + 1)
        : rangeValue();
      return pages
        ? {
            lang: $("lang").value,
            pages,
            searchable: $("ocrFormat").value === "pdf",
          }
        : null;
    },
  );
  if (!selection) return;
  const { lang, pages, searchable } = selection;
  if (searchable && (await doc.getMetadata()).info.EncryptFilterName)
    throw Error(msg("این عملیات برای فایل رمزدار فعال نیست."));
  const text = await batch(msg("در حال تحلیل تصویر…"), async (checkpoint) => {
    const results = [],
      points = [];
    let current = "",
      totalBytes = 0,
      anyText = false;
    const local = async (file) => {
      const r = await fetch("./ocr/" + file);
      if (!r.ok) throw Error(msg("مدل تشخیص متن پیدا نشد"));
      return r.arrayBuffer();
    };
    const langs = await Promise.all(
      lang.split("+").map(async (code) => ({
        code,
        data: new Uint8Array(await local(code + ".traineddata.gz")),
      })),
    );
    const source = URL.createObjectURL(
      new Blob(
        [
          await local("tesseract-core-lstm.wasm.js"),
          "\n;",
          await local("worker.min.js"),
        ],
        { type: "text/javascript" },
      ),
    );
    let worker;
    try {
      worker = await Tesseract.createWorker(langs, 1, {
        workerPath: source,
        workerBlobURL: false,
        cacheMethod: "none",
        logger: (m) => {
          if (m.status === "recognizing text")
            $("progress").textContent =
              current +
              msg("تشخیص متن ") +
              num(Math.round(m.progress * 100)) +
              msg("٪");
        },
        errorHandler: console.error,
      });
      for (const n of pages) {
        checkpoint();
        current = num(results.length + 1) + " / " + num(pages.length) + "  •  ";
        $("progress").textContent = current + msg("در حال تحلیل تصویر…");
        const canvas = await render(n, 3);
        try {
          checkpoint();
          if (searchable) {
            const data = (
              await worker.recognize(
                canvas,
                { user_defined_dpi: "216" },
                { pdf: true, text: true },
              )
            ).data;
            if (!data.pdf?.length)
              throw Error(
                localText(
                  "Could not create an OCR page.",
                  "تولید صفحهٔ قابل جست‌وجو ممکن نشد.",
                ),
              );
            anyText ||= !!data.text?.trim();
            totalBytes += data.pdf.byteLength;
            if (totalBytes > 268435456)
              throw Error(msg("مجموع ورودی‌ها باید حداکثر ۲۵۶ مگابایت باشد"));
            results.push(data.pdf);
            points.push(canvas.points);
          } else results.push((await worker.recognize(canvas)).data.text);
        } finally {
          canvas.width = 0;
        }
      }
      checkpoint();
      if (searchable) {
        if (!anyText)
          throw Error(
            localText(
              "No text recognized. Check the language or choose a different range.",
              "متنی شناسایی نشد. زبان یا بازه را تغییر دهید.",
            ),
          );
        $("progress").textContent = localText(
          "Building searchable PDF…",
          "ساخت PDF قابل جست‌وجو…",
        );
        const chunks = [];
        for (let start = 0; start < results.length; start += 100) {
          checkpoint();
          chunks.push(
            await process("ocr", results.slice(start, start + 100), {
              points: points.slice(start, start + 100),
            }),
          );
          results.fill(null, start, start + 100);
        }
        while (chunks.length > 500) {
          const part = chunks.splice(0, 500);
          chunks.unshift(await process("assemble", part));
          checkpoint();
        }
        const data =
          chunks.length === 1 ? chunks[0] : await process("assemble", chunks);
        checkpoint();
        return data;
      }
      return results.join("\n\f\n");
    } finally {
      await worker?.terminate();
      URL.revokeObjectURL(source);
    }
  });
  if (text === null) return;
  if (searchable) return save(text);
  dialog(
    msg("متن شناسایی‌شده"),
    msg(
      '<textarea id="result" rows="11" dir="auto" placeholder="متنی پیدا نشد"></textarea>',
    ) +
      '<button id="wordOCR" class="sub">' +
      msg("متن به Word") +
      "</button>" +
      apply(msg("ذخیرهٔ متن")),
  );
  $("result").value = text;
  action("wordOCR", async () => {
    const t = $("result").value;
    if (
      t.trim() &&
      (await save(await process("docx", [enc.encode(t)]), "docx"))
    )
      $("modal").close();
  });
  action("apply", async () => {
    const t = $("result").value;
    if (t.trim()) {
      if (await save(enc.encode("\ufeff" + t), "txt")) $("modal").close();
    }
  });
}
async function tool(id) {
  if (id === "merge" || id === "images") return combine(id === "images");
  if (id in studioTools) {
    if (!doc && !standalone.has(id)) return pick(id);
    return studio(id, {
      $,
      doc,
      page,
      check,
      files,
      run: (op, parts, params) => process(op, parts, params, "studio"),
      ask,
      dialog,
      save,
      busy,
      t: localText,
      render,
      notify,
      guard,
      snapshot,
      dirty,
    });
  }
  if (!doc) return pick(id);
  if (
    id === "docx" &&
    !(await ask(
      msg("تبدیل متن به Word"),
      msg(
        "<p>فقط متن و مرز صفحه‌ها منتقل می‌شود. تصویر، جدول و چیدمان اصلی بازسازی نمی‌شوند.</p>",
      ),
      msg("استخراج متن"),
    ))
  )
    return;
  if (id === "ocr") return ocr();
  if (id === "pngzip") return pngzip();
  if (["board", "mask", "flat", "compare"].includes(id)) {
    if (id !== "compare" && (await doc.getMetadata()).info.EncryptFilterName)
      throw Error(msg("این عملیات برای فایل رمزدار فعال نیست."));
    check(id === "board" ? "ASSEMBLE" : "COPY");
    if (["mask", "flat"].includes(id)) check("MODIFY_CONTENTS");
    document.activeElement?.blur();
    setMode(0);
    return workspace(id, {
      $,
      t: localText,
      num,
      latin,
      pdf,
      doc,
      page,
      render,
      files,
      dialog,
      ask,
      apply,
      busy,
      batch,
      save,
      process,
      snapshot,
      note,
      guard,
      notify,
    });
  }
  if (id === "png" || id === "text" || id === "docx") {
    check("COPY");
    const result = await busy(msg("تهیهٔ خروجی…"), async () => {
      if (id === "png") {
        const c = await render(page());
        const blob = await new Promise((r) => c.toBlob(r));
        return save(await blob.arrayBuffer(), "png");
      }
      let text = "";
      for (let n = 1; n <= doc.numPages; n++) {
        $("progress").textContent =
          msg("استخراج صفحهٔ ") + num(n) + msg(" از ") + num(doc.numPages);
        const content = await (await doc.getPage(n)).getTextContent();
        if (n > 1 && id === "docx") text += "\f";
        text +=
          content.items
            .map((i) => (i.str || "") + (i.hasEOL ? "\n" : ""))
            .join("") + "\n\n";
      }
      if (!text.trim()) return "scan";
      if (id === "docx")
        await save(await process("docx", [enc.encode(text)]), "docx");
      else await save(enc.encode("\ufeff" + text), "txt");
    });
    if (result === "scan" && await ask(
      localText("No selectable text", "متن قابل انتخاب پیدا نشد"),
      localText("<p>Try Batch OCR for printed scans. It may misread handwriting and formulas. Review the text before saving.</p>",
        "<p>برای اسکن چاپی از تشخیص متن دسته‌ای استفاده کنید. دست‌خط و فرمول‌ها ممکن است اشتباه خوانده شوند. پیش از ذخیره، متن را بررسی کنید.</p>"),
      localText("Open Batch OCR", "باز کردن تشخیص متن دسته‌ای"),
    )) return ocr(true);
    return;
  }
  const { info } = await doc.getMetadata();
  let options = {};
  if (id === "info") {
    dialog(msg("مشخصات سند"), '<div id="details"></div>');
    for (const [k, v] of Object.entries({
      نام: $("filename").textContent,
      عنوان: info.Title,
      نویسنده: info.Author,
      موضوع: info.Subject,
      سازنده: info.Producer,
      "نسخهٔ PDF": info.PDFFormatVersion,
      صفحات: num(doc.numPages),
      حجم: num(Math.ceil(fileSize / 1024)) + " KB",
      رمزگذاری: info.EncryptFilterName ? msg("دارد") : msg("ندارد"),
    })) {
      const row = document.createElement("p");
      row.textContent = msg(k) + "  •  " + (v || "—");
      $("details").append(row);
    }
    return;
  }
  if (info.EncryptFilterName)
    throw Error(msg("این عملیات برای فایل رمزدار فعال نیست."));
  if (["numbers", "watermark", "crop"].includes(id)) {
    check("MODIFY_CONTENTS");
    let html = localText(
      "<p>Apply to all pages and save a new PDF.</p>",
      "<p>روی همهٔ صفحه‌ها اعمال و یک فایل تازه ذخیره می‌شود.</p>",
    );
    if (id === "crop")
      html +=
        localText(
          "<label>Trim each edge by (% of page size)",
          "<label>درصد برش از هر لبه",
        ) +
        '<input id="margin" type="number" value="5" min="1" max="35"></label>' +
        localText(
          "<small>Crop hides content. The original content can still be recovered.</small>",
          "<small>برش فقط محتوا را پنهان می‌کند و اطلاعات قابل بازیابی است.</small>",
        );
    if (id === "watermark")
      html +=
        localText("<label>Watermark text", "<label>متن واترمارک") +
        '<input id="wm" dir="auto" maxlength="70" value="DRAFT"></label>';
    const value = await ask(msg(tools[id][1]), html, msg("ذخیرهٔ کپی"), () => {
      if (id === "watermark") return $("wm").value.trim() || null;
      if (id === "crop") {
        const n = Number($("margin").value);
        if (!Number.isInteger(n) || n < 1 || n > 35) {
          $("margin").reportValidity();
          return null;
        }
        return n;
      }
      return true;
    });
    if (!value) return;
    return busy(msg("پردازش سند…"), async () => {
      const parts = [await snapshot()];
      if (id === "watermark") {
        const c = document.createElement("canvas");
        c.width = 1200;
        c.height = 200;
        const ctx = c.getContext("2d");
        ctx.font = "bold 150px Vazir, Segoe UI, sans-serif";
        ctx.textAlign = "center";
        ctx.textBaseline = "middle";
        ctx.direction = /[آ-ی]/.test(value) ? "rtl" : "ltr";
        ctx.fillText(value, 600, 100, 1160);
        const pixels = ctx.getImageData(0, 0, 1200, 200).data;
        const alpha = new Uint8Array(240000);
        for (let i = 0; i < alpha.length; i++)
          alpha[i] = Math.round(pixels[4 * i + 3] * 0.27);
        parts.push(alpha);
      }
      await save(
        await process(id, parts, id === "crop" ? { margin: value } : {}),
      );
    });
  }
  if (id === "split") {
    check("ASSEMBLE");
    if (doc.numPages > 100)
      throw Error(
        msg("برای سند بزرگ‌تر از ۱۰۰ صفحه ابتدا بازهٔ کوچک‌تری استخراج کنید"),
      );
    if (
      await ask(
        msg("تفکیک صفحات"),
        msg("<p>هر صفحه به شکل یک PDF جداگانه در فایل ZIP قرار می‌گیرد.</p>") +
          note(),
        msg("ساخت فایل ZIP"),
      )
    )
      await busy(msg("تفکیک صفحات…"), async () =>
        save(await process("split", [await snapshot()]), "zip"),
      );
    return;
  }
  if (id === "assemble") {
    check("ASSEMBLE");
    options = await ask(
      language() !== "fa"
        ? localText("Organize pages","مدیریت صفحات")+" (" + num(doc.numPages) + ")"
        : "مدیریت " + num(doc.numPages) + " صفحه",
      msg(
        '<p>شمارهٔ صفحه‌ها را به ترتیب دلخواه وارد کنید. فقط صفحه‌های نوشته‌شده در خروجی می‌آیند. برای انتخاب همه، کادر را خالی بگذارید.</p><label>ترتیب یا بازه (مثلاً 3,1-2)<input id="order" dir="ltr" placeholder="1-',
      ) +
        doc.numPages +
        msg(
          '"></label><label>چرخش ساعت‌گرد در خروجی<select id="angle"><option value="0">بدون چرخش</option><option value="90">۹۰ درجه</option><option value="180">۱۸۰ درجه</option><option value="270">۲۷۰ درجه</option></select></label>',
        ) +
        note(),
      msg("ذخیرهٔ خروجی"),
      () => ({ order: latin($("order").value), rotation: +$("angle").value }),
    );
  } else {
    check("MODIFY_CONTENTS");
    if (id === "metadata") {
      const pending = ask(
        msg("ویرایش مشخصات"),
        msg(
          '<label>عنوان<input dir="auto" id="title"></label><label>نویسنده<input id="author" dir="auto"></label><label>موضوع<input id="subject" dir="auto"></label><small>مشخصات اصلی PDF تغییر می‌کند. فرادادهٔ XMP ممکن است باقی بماند.</small>',
        ),
        msg("ذخیرهٔ کپی"),
        () => ({
          title: $("title").value,
          author: $("author").value,
          subject: $("subject").value,
        }),
      );
      $("title").value = info.Title || "";
      $("author").value = info.Author || "";
      $("subject").value = info.Subject || "";
      options = await pending;
    }
    if (id === "protect")
      options = await ask(
        msg("رمزگذاری PDF"),
        msg(
          '<p>برای باز کردن کپی به این رمز نیاز دارید. امکان بازیابی رمز در Squirrel PDF وجود ندارد.</p><input type="password" dir="auto" id="first" autocomplete="new-password" placeholder="حداقل ۸ نویسه"><input type="password" dir="auto" id="second" autocomplete="new-password" placeholder="تکرار رمز"><small id="warn"></small>',
        ),
        msg("ذخیرهٔ کپی رمزدار"),
        () => {
          const value = $("first").value;
          if (
            value !== $("second").value ||
            value.trim().length < 8 ||
            enc.encode(value).length > 127
          ) {
            $("warn").textContent = msg(
              "رمزها باید یکسان و بین ۸ نویسه و ۱۲۷ بایت باشند.",
            );
            return null;
          }
          return { password: value };
        },
      );
  }
  if (!options) return;
  await busy(msg("پردازش سند…"), async () => {
    const data = await process(id, [await snapshot()], options);
    await save(data);
  });
}
action("print", async () => {
  if (!allow("PRINT") && !allow("PRINT_HIGH_QUALITY"))
    throw Error(msg("چاپ مجاز نیست"));
  const range = await ask(
    msg("چاپ سند"),
    msg(
      '<p>هر دسته می‌تواند حداکثر ۱۰۰ صفحه داشته باشد.</p><div class="row"><label>از صفحه<input id="from" value="1"></label><label>تا صفحه<input id="to" value="',
    ) +
      Math.min(100, doc.numPages) +
      '"></label></div><small id="warn"></small>',
    msg("پیش‌نمایش چاپ"),
    () => {
      const a = Number(latin($("from").value)),
        b = Number(latin($("to").value));
      if (
        !Number.isInteger(a) ||
        !Number.isInteger(b) ||
        a < 1 ||
        b > doc.numPages ||
        b < a ||
        b - a >= 100
      ) {
        $("warn").textContent = msg("بازهٔ صفحات معتبر نیست.");
        return null;
      }
      return [a, b];
    },
  );
  if (!range) return;
  const prints = $("prints");
  const cleanup = () => {
    for (const img of prints.children) URL.revokeObjectURL(img.src);
    prints.replaceChildren();
  };
  cleanup();
  try {
    await busy(msg("آماده‌سازی چاپ…"), async () => {
      for (let n = range[0]; n <= range[1]; n++) {
        $("progress").textContent = msg("آماده‌سازی صفحهٔ ") + num(n);
        const c = await render(n, allow("PRINT_HIGH_QUALITY") ? 2 : 1.5);
        const img = new Image();
        img.src = URL.createObjectURL(
          await new Promise((r) => c.toBlob(r, "image/jpeg", 0.96)),
        );
        c.width = 0;
        prints.append(img);
        await img.decode();
      }
    });
    window.addEventListener("afterprint", cleanup, { once: true });
    window.print();
  } catch (e) {
    cleanup();
    throw e;
  }
});
action("help", () => {
  dialog(msg("راهنمای Squirrel PDF ۰٫۸٫۱"),"");
  guide({root:$("content"),t:localText,icon,launch:launchFromDialog,browser:inBrowser});
  const btn=document.createElement("button");
  btn.id="licenses";
  btn.className = "sub";
  btn.textContent = msg("مجوزهای نرم‌افزار");
  btn.onclick = () =>
    guard(async () => {
      const response = await fetch("./notices.txt.gz");
      const text = await new Response(
        response.body.pipeThrough(new DecompressionStream("gzip")),
      ).text();
      $("heading").textContent = msg("مجوزهای نرم‌افزار");
      const pre = document.createElement("pre");
      pre.dir = "ltr";
      pre.textContent = text;
      $("content").replaceChildren(pre);
    });
  $("content").append(btn);
});
action("language", () => {
  dialog(localText("Choose language","انتخاب زبان"),'<div id="localeList"></div>');
  for(const [code,name] of Object.entries(languages)){
    const item=document.createElement("button");
    item.id="locale-"+code;
    item.lang=code;
    item.setAttribute("aria-pressed",String(code===language()));
    item.textContent=name;
    if(code===language())icon(item,"check");
    item.onclick=()=>{
      $("modal").close();
      $("content").replaceChildren();
      applyLanguage(code);
    };
    $("localeList").append(item);
  }
  $("locale-"+language()).focus();
});
function applyLanguage(code){
  localize(code);
  updateHome();
  updateThemeButton();
  $("toast").hidden = true;
  if (!doc) return;
  updatePage();
  renderMarks();
  if (!$("toc").querySelector("button"))
    $("toc").textContent = msg("این سند فهرست ندارد.");
  for (const b of $("thumbs").children)
    b.lastChild.textContent = num(+b.dataset.page);
  if (params[mode]) $("hint").textContent = msg(params[mode][6]);
  if (!$("searchbar").hidden) {
    $("count").textContent = "";
    find();
  }
  viewer.update();
}
window.addEventListener("keydown", (e) => {
  if (!$("busy").hidden) return;
  if ($("modal").open) {
    if (e.ctrlKey && e.code==="KeyK" && $("toolFilter")) {
      e.preventDefault();
      $("toolFilter").focus();
      $("toolFilter").select();
    }
    return;
  }
  if (e.key === "F1") {
    e.preventDefault();
    $("help").click();
    return;
  }
  if (e.ctrlKey && !e.altKey) {
    const k = {
      KeyO: "open",
      KeyF: "find",
      KeyK: "more",
      KeyS: "save",
      KeyP: "print",
      KeyW: "close",
      Equal: "in",
      Minus: "out",
      Digit0: "scale",
      NumpadAdd: "in",
      NumpadSubtract: "out",
    }[e.code];
    if (k) {
      e.preventDefault();
      if (doc || k === "open" || k === "more") $(k).click();
    }
  }
  if (!doc) return;
  if (e.key === "Escape") {
    if (!$("searchbar").hidden) hideFind();
    else setMode(0);
  }
  if (
    !e.target.matches("input,textarea,select") &&
    !e.target.isContentEditable &&
    !mode &&
    !e.ctrlKey
  ) {
    if (e.key === "Home") jump(1);
    if (e.key === "End") jump(doc.numPages);
  }
});
$("container").addEventListener(
  "wheel",
  (e) => {
    if (e.ctrlKey) {
      e.preventDefault();
      $(e.deltaY < 0 ? "in" : "out").click();
    }
  },
  { passive: false },
);

function backup() {
  if (doc && dirty && fileSize <= 64 * 1024 * 1024)
    queueDraft(doc, $("filename").textContent, page(), () =>
      notify(
        localText("Draft could not be saved.", "ذخیرهٔ پیش‌نویس ممکن نشد."),
      ),
    );
}
async function drafts() {
  const rows = await listDrafts();
  dialog(
    localText("Recovery drafts", "بازیابی پیش‌نویس"),
    '<button id="autosave" class="sub"></button><small id="policy"></small><div id="drafts"></div>',
  );
  const refresh = () => {
    $("autosave").textContent =
      localText("Local recovery", "بازیابی محلی") +
      " • " +
      (enabled() ? localText("On", "روشن") : localText("Off", "خاموش"));
  };
  refresh();
  $("policy").textContent = localText(
    "After an edit, Squirrel PDF saves a local draft of unencrypted PDFs up to 64 MB. Drafts remain in your Windows profile until saved or removed. Check restored edits before saving a copy.",
    "پس از ویرایش، برای سندهای بدون رمز تا ۶۴ مگابایت پیش‌نویس محلی ساخته می‌شود. پیش‌نویس تا ذخیره یا حذف در حساب ویندوز شما می‌ماند. نسخهٔ بازیابی‌شده را بررسی کنید.",
  );
  action("autosave", () => {
    setRecovery(!enabled());
    refresh();
    if (enabled()) backup();
    else cancelDraft();
  });
  if (!rows.length)
    $("drafts").textContent = localText(
      "No drafts found.",
      "پیش‌نویسی پیدا نشد.",
    );
  for (const row of rows) {
    const line = document.createElement("div");
    line.className = "draft";
    const title = document.createElement("bdi");
    title.textContent =
      row.name + " • " + new Date(row.time).toLocaleString(language());
    const restore = document.createElement("button");
    restore.className = "primary";
    restore.textContent = localText("Restore", "بازیابی");
    restore.onclick = () =>
      guard(async () => {
        const draft = await readDraft(row.key);
        if (!draft) return;
        $("modal").close();
        const prev = doc;
        await open(
          new File([draft.data], draft.name, { type: "application/pdf" }),
        );
        if (doc && doc !== prev) {
          jump(draft.page);
          setDirty(true);
          restoredKey = row.key;
          notify(
            localText(
              "Draft restored. Save a copy to keep it.",
              "پیش‌نویس بازیابی شد. یک کپی ذخیره کنید.",
            ),
          );
        }
      });
    const del = document.createElement("button");
    del.textContent = localText("Remove", "حذف");
    del.onclick = () =>
      guard(async () => {
        if (del.dataset.confirm !== "1") {
          del.dataset.confirm = "1";
          del.textContent = localText("Confirm removal", "تأیید حذف");
          return;
        }
        await removeDraft(row.key);
        line.remove();
      });
    line.append(title, restore, del);
    $("drafts").append(line);
  }
}
action("recovery", drafts);

guard(async () => {
  const arg = await request("initial", new Uint8Array([0]));
  const pos = arg.indexOf(0);
  if (pos > 0) {
    await open(
      new File([arg.subarray(pos + 1)], dec.decode(arg.subarray(0, pos)), {
        type: "application/pdf",
      }),
    );
    if (doc && window.avanPage) jump(Math.min(doc.numPages, window.avanPage));
    if (doc && window.avanPrint) $("print").click();
    else if (doc && window.avanTools) $("more").click();
  } else if (["merge", "board", "images", "ocr"].includes(window.avanQuick)) {
    const quick = window.avanQuick;
    const multi = quick === "merge" || quick === "images";
    const prompt = quick === "images"
      ? localText("Choose JPG or PNG images to assemble into one PDF.", "تصویرهای JPG یا PNG را برای ساخت یک PDF انتخاب کنید.")
      : quick === "merge"
        ? localText("Choose the PDFs you want to combine.", "فایل‌های PDF را برای ادغام انتخاب کنید.")
        : quick === "ocr"
          ? localText("Choose a PDF to recognize English or Persian text.", "یک PDF برای تشخیص متن فارسی یا انگلیسی انتخاب کنید.")
          : localText("Choose a PDF to reorder, extract or rotate its pages.", "یک PDF برای چیدمان، استخراج یا چرخش صفحه‌ها انتخاب کنید.");
    if (await ask(msg(tools[quick][1]), "<p>" + prompt + "</p>",
      multi ? localText("Choose files", "انتخاب فایل‌ها") : msg("انتخاب فایل"))) {
      await tool(quick);
    }
  } else if (window.avanTools) $("more").click();
  else if (!inBrowser && (await listDrafts()).length) await drafts();
});

document.body.classList.toggle("readable",localStorage.getItem("avan.largerText")==="1");
updateHome();
describeToolbar(localText);
document.body.classList.add("initialized");
