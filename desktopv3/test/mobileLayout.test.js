import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const readSource = (path) => readFile(new URL(path, import.meta.url), "utf8");

test("mobile shell supports dynamic viewport and iPhone safe areas", async () => {
  const app = await readSource("../src/App.vue");
  const chat = await readSource("../src/views/chat/Chat.vue");

  assert.match(app, /100dvh/);
  assert.match(app, /visualViewport/);
  assert.match(app, /safe-area-inset-bottom/);
  assert.match(chat, /height:\s*100%/);
});

test("mobile settings card fits within the available width", async () => {
  const settings = await readSource("../src/views/settings/Settings.vue");

  assert.match(settings, /width:\s*calc\(100% - 24px\)/);
});

test("mobile controls avoid input zoom and expose keyboard focus", async () => {
  const styles = await readSource("../src/assets/styles/general.css");

  assert.match(styles, /font-size:\s*16px/);
  assert.match(styles, /:focus-visible/);
  assert.match(styles, /min-height:\s*44px/);
});
