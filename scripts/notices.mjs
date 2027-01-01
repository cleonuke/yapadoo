// Collects the licenses of everything the app contains, which have to travel with it:
// node scripts/notices.mjs <file to write>
import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const root = new URL("..", import.meta.url);
const output = execFileSync("cargo", ["metadata", "--format-version", "1", "--locked"], { cwd: root, maxBuffer: 2 ** 28 });
const { packages, resolve } = JSON.parse(output);
const byId = new Map(packages.map((found) => [found.id, found]));
const needs = new Map(resolve.nodes.map((node) => [node.id, node.deps]));

// What the app needs at run time, on any of the systems.
const used = new Set();
const visit = (id) => {
  if (used.has(id)) return;
  used.add(id);
  for (const { pkg, dep_kinds } of needs.get(id)) if (dep_kinds.some(({ kind }) => kind === null)) visit(pkg);
};
visit(packages.find(({ name }) => name === "yapadoo-desktop").id);

const SKIA = `Copyright (c) 2011 Google Inc. All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the
following conditions are met:

  * Redistributions of source code must retain the above copyright notice, this list of conditions and the following
    disclaimer.
  * Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following
    disclaimer in the documentation and/or other materials provided with the distribution.
  * Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote
    products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.`;
const font = readFileSync(new URL("apps/desktop/ui/fonts/LICENSE", root), "utf8");

// The same text only once, under the names of everything it covers.
const texts = new Map([
  [SKIA, ["Skia"]],
  [font.trim(), ["Hind Siliguri, the Bangla font"]],
]);
const without = [];
for (const id of used) {
  const { name, version, license, authors, manifest_path } = byId.get(id);
  if (name.startsWith("yapadoo-")) continue;
  const folder = dirname(manifest_path);
  const files = readdirSync(folder, { withFileTypes: true }).filter((file) => file.isFile() && /^(licen[sc]e|copying|copyright|notice)/i.test(file.name));
  if (!files.length) without.push(`${name} ${version}: ${license ?? "see its source"}${authors.length ? `, by ${authors.join(", ")}` : ""}`);
  for (const file of files) {
    const text = readFileSync(join(folder, file.name), "utf8").replaceAll("\r\n", "\n").trim();
    texts.set(text, [...(texts.get(text) ?? []), `${name} ${version}`]);
  }
}
const line = "=".repeat(80);
const parts = [...texts].map(([text, names]) => `${line}\n${names.sort().join(", ")}\n${line}\n\n${text}\n`);
writeFileSync(
  process.argv[2],
  `Yapadoo contains the work of many others. These are their licenses.\n\nWithout a license file of their own:\n\n${without.sort().join("\n")}\n\n${parts.join("\n")}`,
);
console.log(`${used.size} packages, ${texts.size} texts, ${without.length} without a file`);
