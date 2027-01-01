import puppeteer from "puppeteer";
const browser = await puppeteer.launch({ args: ["--no-sandbox"] });
const page = await browser.newPage();
await page.setViewport({ width: 1440, height: 810 });
await page.goto("http://127.0.0.1:8099/", { waitUntil: "networkidle0" });
await page.evaluate(() => { const b = document.querySelector('button[aria-label="Mods"]'); if (b) b.click(); });
await new Promise((r) => setTimeout(r, 1000));
const info = await page.evaluate(() => {
  const pts = [[500,200],[480,180],[300,420],[40,400]];
  const out = pts.map(([x,y]) => {
    const el = document.elementFromPoint(x,y);
    const cs = el ? getComputedStyle(el) : null;
    return { x, y, tag: el?.tagName, cls: (el?.className||"").toString().slice(0,90), bg: cs?.backgroundColor, rect: el ? JSON.stringify(el.getBoundingClientRect()) : null };
  });
  const nav = document.querySelector('nav[aria-label="Main"]');
  const ncs = nav ? getComputedStyle(nav) : null;
  return { out, nav: ncs ? { bg: ncs.backgroundColor, border: ncs.borderColor, rect: JSON.stringify(nav.getBoundingClientRect()) } : null };
});
console.log(JSON.stringify(info, null, 1));
await browser.close();
