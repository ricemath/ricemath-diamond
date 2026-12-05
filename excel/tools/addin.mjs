/** Offline metadata and sideload build; standard library only. */
import {
  readFileSync,
  readdirSync,
  mkdirSync,
  writeFileSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { dirname, resolve, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: "number",
  dimensionality: type === "number[][]" ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .sort()
    .filter((f) => f.endsWith(".ts"))) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*(number(?:\[\]\[\])?)/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!description) fail(`${id}: missing description`);
      const parameters = match[3]
        .split(",")
        .map((p) => p.trim())
        .filter(Boolean)
        .map((p) => {
          const [name, type] = p.split(/:\s*/);
          const text = new RegExp(`@param\\s+${name}\\b([^@]*)`).exec(doc)?.[1].trim();
          if (!text) fail(`${id}: missing @param ${name} description`);
          return { name, description: text.replace(/\s+/g, " "), ...shape(type) };
        });
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  functions.sort((a, b) => a.id.localeCompare(b.id, "en"));
  if (new Set(functions.map((f) => f.id)).size !== functions.length) fail("duplicate function id");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const text = `${JSON.stringify(data, null, 2)}\n`;
  const path = resolve(root, "excel/generated/functions.json");
  if (check) {
    const old = readFileSync(path, "utf8").split("\n");
    const lines = text.split("\n");
    const index = lines.findIndex((line, i) => line !== old[i]);
    if (index >= 0 || old.length !== lines.length) {
      const line = index < 0 ? lines.length : index;
      const id = /"id": "([^"]+)"/g;
      const preceding = [
        ...lines
          .slice(0, line + 1)
          .join("\n")
          .matchAll(id),
      ].at(-1)?.[1];
      fail(`${preceding ?? "functions.json"}: differs at line ${line + 1}`);
    }
  } else {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  }
}
const assets = ["excel/src/functions.html", "excel/generated/functions.json", "excel/manifest.xml"];
const outputs = [...assets, "excel/src/register.js", "icon.svg"];
function checkManifest() {
  const xml = read("excel/manifest.xml");
  const clean = xml.replace(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>/g, "");
  const stack = [];
  let roots = 0;
  for (const token of clean.match(/<[^>]*>|[^<]+/g) ?? []) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token)
      )
        fail("malformed XML text");
      continue;
    }
    const tag = /^<(\/)?([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*\s*)(\/?)>$/.exec(
      token,
    );
    if (!tag) fail("malformed XML tag");
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) fail("malformed XML closing tag");
    } else {
      if (!stack.length) roots++;
      const names = [...tag[3].matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
      if (new Set(names).size !== names.length) fail("duplicate XML attribute");
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1 || clean.endsWith("<")) fail("malformed XML document");
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    fail("manifest Id must be a GUID");
  if (!xml.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`))
    fail("manifest Version differs from package.json");
  if (!/<bt:String\s+id="Namespace"\s+DefaultValue="DIAMOND"\s*\/>/.test(xml))
    fail("manifest namespace must be DIAMOND");
  for (const match of xml.matchAll(
    /<(?:bt:Url|SourceLocation|IconUrl)\b[^>]*\bDefaultValue="([^"]+)"/g,
  )) {
    const url = new URL(match[1]);
    if (url.origin !== "https://localhost:3000" || !outputs.includes(url.pathname.slice(1)))
      fail(`manifest resource missing: ${match[1]}`);
  }
  const ids = new Set([...xml.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]));
  for (const match of xml.matchAll(/\bresid="([^"]+)"/g))
    if (!ids.has(match[1])) fail(`missing resource ${match[1]}`);
  for (const asset of assets)
    if (!existsSync(resolve(root, asset))) fail(`missing manifest file ${asset}`);
}
function build(out) {
  if (!out) fail("build requires an output directory");
  checkManifest();
  functionsJson(true);
  const dir = resolve(out);
  const rel = relative(root, dir);
  if (!rel || rel.startsWith("..") || rel === "excel" || rel.startsWith("excel/"))
    fail("output must be a build directory inside the repository");
  execFileSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dir],
    { stdio: "inherit" },
  );
  for (const path of [...assets, "wasm/js/diamond.js", "wasm/js/package.json"]) {
    const dest = resolve(dir, path);
    mkdirSync(dirname(dest), { recursive: true });
    copyFileSync(resolve(root, path), dest);
  }
  writeFileSync(resolve(dir, "package.json"), '{"type":"module"}\n');
  writeFileSync(
    resolve(dir, "icon.svg"),
    '<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><path fill="#246" d="M16 0 32 16 16 32 0 16Z"/></svg>\n',
  );
  const wasm = resolve(root, "target/wasm/ricemath_diamond_wasm.wasm");
  if (!existsSync(wasm))
    fail("required wasm module missing: target/wasm/ricemath_diamond_wasm.wasm");
  copyFileSync(wasm, resolve(dir, "excel/src/ricemath_diamond_wasm.wasm"));
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  if (extra.length) fail("unexpected arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
