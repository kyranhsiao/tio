import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const directory = path.dirname(fileURLToPath(import.meta.url));
const manifestPath = path.join(directory, "manifest.json");
const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));

for (const pkg of manifest.packages) {
    const source = `${pkg.id}.rs`;
    const relativeOutput = path.join("tools", pkg.id, pkg.version, pkg.asset);
    const outputPath = path.join(directory, relativeOutput);
    mkdirSync(path.dirname(outputPath), { recursive: true });

    execFileSync(
        "rustc",
        [
            "--edition=2021",
            "--crate-type=cdylib",
            "--target=wasm32-unknown-unknown",
            "-C",
            "opt-level=z",
            "-C",
            "panic=abort",
            "-C",
            "strip=symbols",
            source,
            "-o",
            outputPath,
        ],
        { cwd: directory, stdio: "inherit" }
    );

    const bytes = readFileSync(outputPath);
    const digest = createHash("sha256").update(bytes).digest("hex");
    pkg.sha256 = digest;
    process.stdout.write(`${relativeOutput} · ${bytes.byteLength} bytes · ${digest}\n`);
}

writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 4)}\n`);
