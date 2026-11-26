import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";

const directory = new URL("./", import.meta.url);
execFileSync("rustc", [
    "--edition=2021", "--crate-type=cdylib", "--target=wasm32-unknown-unknown",
    "-C", "opt-level=z", "-C", "panic=abort", "-C", "strip=symbols",
    "password-generator.rs", "-o", "password-generator.wasm",
], { cwd: directory, stdio: "inherit" });

const bytes = readFileSync(new URL("password-generator.wasm", directory));
const digest = createHash("sha256").update(bytes).digest("hex");
writeFileSync(new URL("password-generator.sha256", directory), `${digest}\n`);
process.stdout.write(`password-generator.wasm · ${bytes.byteLength} bytes\n`);
