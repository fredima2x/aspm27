import test from "node:test";
import assert from "node:assert/strict";
import { readFile, access } from "node:fs/promises";

const root = new URL("../", import.meta.url);

test("web manifest declares an installable standalone app and real icons", async () => {
  const manifest = JSON.parse(await readFile(new URL("manifest.json", root), "utf8"));

  assert.equal(manifest.display, "standalone");
  assert.equal(manifest.start_url, "/");
  assert.ok(manifest.name);
  assert.ok(manifest.short_name);
  assert.ok(manifest.icons.length >= 1);
  for (const icon of manifest.icons) {
    assert.match(icon.src, /^\//);
    await access(new URL(`public${icon.src}`, root));
  }
});

test("HTML includes iOS Home Screen metadata and an Apple touch icon", async () => {
  const html = await readFile(new URL("index.html", root), "utf8");

  assert.match(html, /name="apple-mobile-web-app-capable"\s+content="yes"/);
  assert.match(html, /name="apple-mobile-web-app-status-bar-style"/);
  assert.match(html, /rel="apple-touch-icon"/);
  assert.match(html, /name="viewport"[^>]*viewport-fit=cover/);
});
