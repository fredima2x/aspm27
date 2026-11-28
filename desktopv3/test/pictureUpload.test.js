import assert from "node:assert/strict";
import test from "node:test";
import { preparePicture } from "../src/util/pictureUpload.js";

function withCanvasImageEnvironment({ width, height, encodedBlob }, callback) {
  const previousBitmap = globalThis.createImageBitmap;
  const previousDocument = globalThis.document;
  let canvasSize;
  let drawArguments;
  let encodeArguments;

  globalThis.createImageBitmap = async () => ({ width, height, close() {} });
  globalThis.document = {
    createElement(tagName) {
      assert.equal(tagName, "canvas");
      return {
        set width(value) { canvasSize = { ...canvasSize, width: value }; },
        set height(value) { canvasSize = { ...canvasSize, height: value }; },
        getContext(contextType) {
          assert.equal(contextType, "2d");
          return { drawImage(...args) { drawArguments = args; } };
        },
        toBlob(resolve, type, quality) {
          encodeArguments = { type, quality };
          resolve(encodedBlob);
        },
      };
    },
  };

  return Promise.resolve()
    .then(callback)
    .finally(() => {
      globalThis.createImageBitmap = previousBitmap;
      globalThis.document = previousDocument;
    })
    .then((result) => ({ result, canvasSize, drawArguments, encodeArguments }));
}

test("preparePicture resizes a large photo and encodes a WebP upload", async () => {
  const source = new File(["original"], "camera.jpg", { type: "image/jpeg" });
  const encoded = new Blob(["small webp"], { type: "image/webp" });

  const { result, canvasSize, drawArguments, encodeArguments } = await withCanvasImageEnvironment(
    { width: 4000, height: 2000, encodedBlob: encoded },
    () => preparePicture(source),
  );

  assert.deepEqual(canvasSize, { width: 512, height: 256 });
  assert.equal(drawArguments[0].width, 4000);
  assert.equal(drawArguments[0].height, 2000);
  assert.deepEqual(encodeArguments, { type: "image/webp", quality: 0.82 });
  assert.equal(result.name, "picture.webp");
  assert.equal(result.type, "image/webp");
  assert.equal(result.size, encoded.size);
});

test("preparePicture rejects an encoded image that still exceeds the server limit", async () => {
  const source = new File(["original"], "camera.jpg", { type: "image/jpeg" });
  const oversizedBlob = new Blob([new Uint8Array(5 * 1024 * 1024 + 1)], { type: "image/webp" });

  await withCanvasImageEnvironment(
    { width: 512, height: 512, encodedBlob: oversizedBlob },
    async () => assert.rejects(preparePicture(source), /5 MiB/),
  );
});
