// Collects what the installer builds made: node scripts/release.mjs <folder of the builds> <folder to fill>
//
// The README links to these file names, so they stay the same in every version. latest.json is what installed apps
// read to find updates. It's only written if the builds were signed.
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [from, to] = process.argv.slice(2);
const FILES = [
  [".dmg", "Yapadoo-Mac.dmg", []],
  [".app.tar.gz", "Yapadoo-Mac-update.tar.gz", ["darwin-aarch64", "darwin-x86_64"]],
  [".exe", "Yapadoo-Windows.exe", ["windows-x86_64"]],
  [".deb", "Yapadoo-Linux.deb", ["linux-x86_64-deb"]],
  [".rpm", "Yapadoo-Linux.rpm", ["linux-x86_64-rpm"]],
  [".AppImage", "Yapadoo-Linux.AppImage", ["linux-x86_64-appimage"]],
];

const { version } = JSON.parse(readFileSync(new URL("../apps/desktop/tauri.conf.json", import.meta.url)));
const built = readdirSync(from, { recursive: true });
const signed = built.some((file) => file.endsWith(".sig"));
const platforms = {};
const sums = [];
mkdirSync(to, { recursive: true });
for (const [ending, name, targets] of FILES) {
  const found = built.filter((file) => file.endsWith(ending));
  // Only signed builds have the Mac update.
  if (!found.length && ending === ".app.tar.gz" && !signed) continue;
  if (found.length !== 1) throw new Error(`expected one ${ending} file, found ${found.length}`);
  const file = join(from, found[0]);
  copyFileSync(file, join(to, name));
  sums.push(`${createHash("sha256").update(readFileSync(file)).digest("hex")}  ${name}\n`);
  if (!signed || !targets.length) continue;
  const signature = readFileSync(`${file}.sig`, "utf8");
  const url = `https://github.com/${process.env.DOWNLOADS}/releases/download/v${version}/${name}`;
  for (const target of targets) platforms[target] = { signature, url };
}
writeFileSync(join(to, "SHA256SUMS.txt"), sums.join(""));
if (signed) writeFileSync(join(to, "latest.json"), JSON.stringify({ version, pub_date: new Date().toISOString(), platforms }, null, 2));
