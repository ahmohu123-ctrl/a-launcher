import puppeteer from "puppeteer";
const url = process.argv[2] || "http://127.0.0.1:8099/";
const out = process.argv[3] || "mods.png";
const browser = await puppeteer.launch({ args: ["--no-sandbox", "--font-render-hinting=none"] });
const page = await browser.newPage();
await page.setViewport({ width: 1440, height: 810, deviceScaleFactor: 1 });
await page.goto(url, { waitUntil: "networkidle0" });
await new Promise((r) => setTimeout(r, 500));
await page.evaluate(() => {
  const b = document.querySelector('button[aria-label="Mods"]');
  if (b) b.click();
});
await new Promise((r) => setTimeout(r, 1200));
await page.screenshot({ path: out });
await browser.close();
console.log("saved", out);
