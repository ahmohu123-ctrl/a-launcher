import puppeteer from "puppeteer";
const base = process.argv[2] || "http://127.0.0.1:8099/";
const out = process.argv[3] || "/downloads";
const browser = await puppeteer.launch({ args: ["--no-sandbox", "--font-render-hinting=none"] });
const page = await browser.newPage();
await page.setViewport({ width: 1440, height: 810, deviceScaleFactor: 1 });
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
await page.goto(base, { waitUntil: "networkidle0" });
await page.evaluate(() => document.querySelector('button[aria-label="Mods"]')?.click());
await wait(1800);

const box = await page.evaluate(() => {
  const el = document.querySelector(".mods-scroll");
  const r = el.getBoundingClientRect();
  return { x: r.x, y: r.y, w: r.width, h: r.height };
});
await page.mouse.move(box.x + box.w / 2, box.y + 60);
await wait(300);
await page.screenshot({ path: `${out}/scroll-1-bar.png` });

const before = await page.evaluate(() => document.querySelector(".mods-scroll").scrollTop);
await page.mouse.wheel({ deltaY: 600 });
await wait(250);
await page.mouse.wheel({ deltaY: 600 });
await wait(250);
const afterWheel = await page.evaluate(() => document.querySelector(".mods-scroll").scrollTop);

// keep wheeling to the end the way a person would, then measure the last card
for (let i = 0; i < 8; i++) {
  await page.mouse.wheel({ deltaY: 700 });
  await wait(120);
}
await wait(400);
const info = await page.evaluate(() => {
  const el = document.querySelector(".mods-scroll");
  const cards = [...el.querySelectorAll("article")];
  const last = cards[cards.length - 1];
  const lr = last.getBoundingClientRect();
  const er = el.getBoundingClientRect();
  return {
    cards: cards.length,
    scrollTop: Math.round(el.scrollTop),
    maxScroll: Math.round(el.scrollHeight - el.clientHeight),
    lastCardBottom: Math.round(lr.bottom),
    viewportBottom: Math.round(er.bottom),
    lastCardFullyVisible: lr.bottom <= er.bottom + 0.5 && lr.top >= er.top - 0.5,
  };
});
await page.screenshot({ path: `${out}/scroll-2-end.png` });
await browser.close();
console.log(JSON.stringify({ box, before, afterWheel, ...info }, null, 1));
