// Local recovery snapshots for ordinary, unencrypted PDFs only.
let dbPromise;
function db() {
  if (!dbPromise)
    dbPromise = new Promise((resolve, reject) => {
      const op = indexedDB.open("SquirrelRecovery", 1);
      op.onupgradeneeded = () =>
        op.result.createObjectStore("drafts", { keyPath: "key" });
      op.onsuccess = () => resolve(op.result);
      op.onerror = () => reject(op.error);
    });
  return dbPromise;
}
async function run(mode, fn) {
  const d = await db();
  return new Promise((resolve, reject) => {
    const tx = d.transaction("drafts", mode),
      req = fn(tx.objectStore("drafts"));
    tx.oncomplete = () => resolve(req.result);
    tx.onabort = () => reject(tx.error);
  });
}
export const removeDraft = (key) => run("readwrite", (s) => s.delete(key));
export const readDraft = (key) => run("readonly", (s) => s.get(key));
export async function listDrafts() {
  const d = await db();
  return new Promise((resolve, reject) => {
    const tx = d.transaction("drafts", "readonly");
    const req = tx.objectStore("drafts").openCursor();
    const rows = [];
    req.onsuccess = () => {
      const cursor = req.result;
      if (cursor) {
        const { name, key, time } = cursor.value;
        rows.push({ name, key, time });
        cursor.continue();
      }
    };
    tx.oncomplete = () => resolve(rows.sort((a, b) => b.time - a.time));
    tx.onabort = () => reject(tx.error);
  });
}
export const enabled = () => !document.body.dataset.browser && localStorage.getItem("recovery") !== "off";
export function setRecovery(on) {
  localStorage.setItem("recovery", on ? "on" : "off");
}
let timer, pending, key;
export function cancelDraft() {
  clearTimeout(timer);
  const old = key;
  key = null;
  if (old) removeDraft(old).catch(console.warn);
}
export function queueDraft(document, name, page, notify) {
  clearTimeout(timer);
  if (!enabled()) return;
  const token = (key ??= crypto.randomUUID());
  timer = setTimeout(async () => {
    try {
      if (pending) await pending;
      if (token !== key || !enabled()) return;
      const { info } = await document.getMetadata();
      if (info.EncryptFilterName || token !== key || !enabled()) return;
      pending = (async () => {
        const data = await document.saveDocument();
        if (token === key && enabled())
          await run("readwrite", (s) =>
            s.put({ key: token, name, page, time: Date.now(), data }),
          );
      })();
      await pending;
    } catch (e) {
      if (token === key) notify();
      console.warn(e);
    } finally {
      pending = null;
    }
  }, 3000);
}
export async function settle() {
  clearTimeout(timer);
  if (pending) await pending.catch(() => {});
}
