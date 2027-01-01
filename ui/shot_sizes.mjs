import puppeteer from "puppeteer";
const browser = await puppeteer.launch({ args: ["--no-sandbox", "--font-render-hinting=none"] });
for (const [w, h] of [[1280, 720], [1366, 768]]) {
  const page = await browser.newPage();
  await page.setViewport({ width: w, height: h, deviceScaleFactor: 1 });
  await page.goto("http://127.0.0.1:8099/", { waitUntil: "networkidle0" });
  await page.evaluate(() => document.querySelector('button[aria-label="Mods"]')?.click());
  await new Promise((r) => setTimeout(r, 1500));
  const box = await page.evaluate(() => {
    const stage = document.querySelector(".fixed.inset-0 > div");
    const r = stage.getBoundingClientRect();
    return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) };
  });
  await page.screenshot({ path: `/downloads/size-${w}x${h}.png` });
  console.log(w, h, JSON.stringify(box));
  await page.close();
}
await browser.close();
