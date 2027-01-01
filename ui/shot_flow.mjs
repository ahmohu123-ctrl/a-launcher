import puppeteer from "puppeteer";
const base = process.argv[2] || "http://127.0.0.1:8099/";
const out = process.argv[3] || "/downloads";
const browser = await puppeteer.launch({ args: ["--no-sandbox", "--font-render-hinting=none"] });
const page = await browser.newPage();
await page.setViewport({ width: 1440, height: 810, deviceScaleFactor: 1 });
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const clickText = (t) =>
  page.evaluate((text) => {
    const b = [...document.querySelectorAll("button")].find((el) => el.textContent.trim().startsWith(text));
    if (b) b.click();
    return !!b;
  }, t);

await page.goto(base, { waitUntil: "networkidle0" });
await page.evaluate(() => document.querySelector('button[aria-label="Mods"]')?.click());
await wait(1200);
await clickText("Create");
await wait(500);
await page.screenshot({ path: `${out}/flow-1-new-profile.png` });

await page.type('input[placeholder="Name this profile"]', "Modded");
await clickText("Forge");
await wait(350);
await page.screenshot({ path: `${out}/flow-2-forge.png` });

await clickText("Fabric");
await wait(350);
await page.screenshot({ path: `${out}/flow-3-fabric.png` });

const page2 = await browser.newPage();
await page2.setViewport({ width: 1440, height: 810, deviceScaleFactor: 1 });
await page2.goto(base + "?profiles=none", { waitUntil: "networkidle0" });
await page2.evaluate(() => document.querySelector('button[aria-label="Mods"]')?.click());
await wait(1500);
await page2.evaluate(() => {
  const b = [...document.querySelectorAll("button")].find((el) => el.textContent.trim() === "Install");
  if (b) b.click();
});
await wait(700);
await page2.screenshot({ path: `${out}/flow-4-install-no-profile.png` });
await browser.close();
console.log("frames saved");
