const MAX_UPLOAD_BYTES = 5 * 1024 * 1024;
const MAX_DIMENSION = 512;
const ACCEPTED_TYPES = new Set(["image/jpeg", "image/png", "image/webp"]);

export async function preparePicture(file) {
  if (!ACCEPTED_TYPES.has(file?.type)) {
    throw new Error("Choose a JPEG, PNG, or WebP picture.");
  }

  const bitmap = await createImageBitmap(file);
  try {
    const scale = Math.min(1, MAX_DIMENSION / Math.max(bitmap.width, bitmap.height));
    const width = Math.max(1, Math.round(bitmap.width * scale));
    const height = Math.max(1, Math.round(bitmap.height * scale));
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;

    const context = canvas.getContext("2d");
    if (!context) throw new Error("Could not prepare this picture.");
    context.drawImage(bitmap, 0, 0, width, height);

    const blob = await new Promise((resolve) => canvas.toBlob(resolve, "image/webp", 0.82));
    if (!blob) throw new Error("Could not encode this picture.");
    if (blob.size > MAX_UPLOAD_BYTES) {
      throw new Error("Encoded picture still exceeds the 5 MiB upload limit.");
    }

    return new File([blob], "picture.webp", { type: blob.type || "image/webp" });
  } finally {
    bitmap.close?.();
  }
}
