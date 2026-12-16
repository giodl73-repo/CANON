const assert = require("node:assert/strict");
const crypto = require("node:crypto");
const fs = require("node:fs/promises");
const http = require("node:http");
const path = require("node:path");
const { chromium } = require(path.resolve(process.argv[3]));

const site = path.resolve(process.argv[2]);
const mime = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json", ".css": "text/css" };
const names = ["canon", "fauna", "flora", "genes", "rite", "storm"];

async function serve(request, response) {
  const pathname = new URL(request.url, "http://localhost").pathname;
  const file = path.resolve(site, "." + pathname + (pathname.endsWith("/") ? "index.html" : ""));
  try {
    if (!file.startsWith(site + path.sep)) {
      response.writeHead(404).end();
      return;
    }
    const buffer = await fs.readFile(file);
    response.writeHead(200, { "Content-Type": mime[path.extname(file)] ?? "application/octet-stream" }).end(buffer);
  } catch {
    response.writeHead(404).end();
  }
}

async function check(browser, base, name) {
  const page = await browser.newPage();
  try {
    const wasm = page.waitForResponse(response => response.ok() && response.url().endsWith(".wasm"));
    assert.equal((await page.goto(base + "/" + name + "/")).status(), 200);
    assert.equal((await wasm).status(), 200);
    await page.locator("#engine-status").filter({ hasText: "Rust engine ready" }).waitFor();
    await page.locator("#check").click();
    await page.locator("#save-report:enabled").waitFor();
    const raw = await page.locator("#raw").textContent();
    assert.ok(JSON.parse(raw));
    const download = page.waitForEvent("download");
    await page.locator("#save-report").click();
    assert.equal((await fs.readFile(await (await download).path(), "utf8")), raw);
    const links = await page.locator("a[href]").evaluateAll(anchors => anchors.map(anchor => anchor.getAttribute("href")));
    for (const link of new Set(links)) {
      if (!link.startsWith("http") && !link.startsWith("#")) {
        assert.ok((await page.request.get(new URL(link, page.url()).href)).ok(), name + " " + link);
      }
    }
    const provenance = JSON.parse(await fs.readFile(path.join(site, name, "build.json"), "utf8"));
    const zip = await fs.readFile(path.join(site, name, "source.zip"));
    assert.equal(crypto.createHash("sha256").update(zip).digest("hex"), provenance.source_zip_sha256);
    assert.deepEqual(Object.keys(provenance.runtime_sha256).sort(), [...provenance.runtime_files].sort());
    for (const [file, expected] of Object.entries(provenance.runtime_sha256)) {
      const response = await page.request.get(new URL(file, page.url()).href);
      assert.ok(response.ok(), name + " " + file);
      assert.equal(crypto.createHash("sha256").update(await response.body()).digest("hex"), expected, file);
    }
    console.log(name + " loaded WASM, validated its example, and exported the exact report");
  } finally {
    await page.close();
  }
}

async function checkFloraReadiness(browser, base) {
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, isMobile: true });
  try {
    await page.route(base + "/readiness-test", route => route.fulfill({
      contentType: "text/html",
      body: `<script>
        window.states = [];
        addEventListener("message", event => {
          if (event.origin === location.origin && event.source === document.querySelector("iframe").contentWindow &&
              event.data?.type === "portfolio.workbench.status.v1" && event.data.project === "FLORA") {
            window.states.push(event.data.state);
          }
        });
      </script><iframe title="FLORA" src="/flora/"></iframe>`,
    }));
    const wasm = "**/*.wasm";
    await page.route(wasm, route => route.fulfill({ status: 503, body: "unavailable" }));
    await page.goto(base + "/readiness-test");
    await page.waitForFunction(() => window.states.at(-1) === "error");
    const flora = page.frameLocator("iframe");
    assert.ok(await flora.locator("#save-report").isDisabled());
    await page.unroute(wasm);
    await flora.locator("#restart").press("Enter");
    await page.waitForFunction(() => window.states.at(-1) === "ready");
    assert.ok(await flora.locator("#save-report").isDisabled());
    const run = async () => {
      await flora.locator("#check:enabled").press("Enter");
      await flora.locator("#save-report:enabled").waitFor();
      const raw = await flora.locator("#raw").textContent();
      const pending = page.waitForEvent("download");
      await flora.locator("#save-report").press("Enter");
      assert.equal(await fs.readFile(await (await pending).path(), "utf8"), raw);
      return raw;
    };
    const original = await run();
    const example = flora.locator("#example");
    const originalExample = await example.inputValue();
    await example.selectOption("duplicate");
    await flora.locator("#load-example").press("Enter");
    assert.ok(await flora.locator("#save-report").isDisabled());
    assert.match(await run(), /duplicate_plant_id/);
    await example.selectOption(originalExample);
    await flora.locator("#load-example").press("Enter");
    assert.equal(await run(), original);
    assert.deepEqual(await page.evaluate(() => window.states), ["error", "ready"]);
    console.log("FLORA embedded readiness, duplicate recovery, and exact downloads passed");
  } finally {
    await page.close();
  }
}

async function main() {
  const server = http.createServer(serve);
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  let browser;
  try {
    const channel = process.env.CANON_TEST_BROWSER;
    browser = await chromium.launch(channel ? { channel } : {});
    const base = "http://127.0.0.1:" + server.address().port;
    const home = await browser.newPage();
    assert.equal((await home.goto(base)).status(), 200);
    for (const name of names) {
      assert.equal(await home.locator('a[href="' + name + '/"]').count(), 1);
      await check(browser, base, name);
    }
    await home.close();
    await checkFloraReadiness(browser, base);
  } finally {
    if (browser) await browser.close();
    server.close();
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
