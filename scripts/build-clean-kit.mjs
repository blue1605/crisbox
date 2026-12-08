import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

const homeDir = os.homedir();
const cargoHome = process.env.CARGO_HOME || path.join(homeDir, '.cargo');
const rustupHome = process.env.RUSTUP_HOME || path.join(homeDir, '.rustup');
const projectRoot = path.resolve(import.meta.dirname, '..');

const mappings = [
  [cargoHome, '/cargo'],
  [rustupHome, '/rustup'],
  [homeDir, '/user'],
  [projectRoot, '/src'],
];

const remapFlags = [];
const seen = new Set();

for (const [src, dst] of mappings) {
  const candidates = [src];
  try {
    if (fs.existsSync(src)) {
      candidates.push(fs.realpathSync.native(src));
    }
  } catch {
    // Ignore errors resolving native realpath
  }
  for (const cand of candidates) {
    const flag = `--remap-path-prefix=${cand}=${dst}`;
    if (!seen.has(flag)) {
      seen.add(flag);
      remapFlags.push(flag);
    }
  }
}

const env = { ...process.env };
const existingFlags = [];
if (env.CARGO_ENCODED_RUSTFLAGS) {
  existingFlags.push(...env.CARGO_ENCODED_RUSTFLAGS.split('\x1f').filter(Boolean));
} else if (env.RUSTFLAGS) {
  existingFlags.push(...env.RUSTFLAGS.split(/\s+/).filter(Boolean));
}
delete env.RUSTFLAGS;
env.CARGO_ENCODED_RUSTFLAGS = [...existingFlags, ...remapFlags].join('\x1f');

const cargoBin = path.join(homeDir, '.cargo', 'bin');
const pathKey = Object.keys(env).find((k) => k.toLowerCase() === 'path') || 'PATH';
const currentPath = env[pathKey] || '';
if (!currentPath.split(path.delimiter).some((p) => p.toLowerCase() === cargoBin.toLowerCase())) {
  env[pathKey] = currentPath ? `${cargoBin}${path.delimiter}${currentPath}` : cargoBin;
}

const tauriCliPath = path.join(projectRoot, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');
if (!fs.existsSync(tauriCliPath)) {
  console.error(`Tauri CLI entry point not found: ${tauriCliPath}`);
  process.exit(1);
}

const args = [tauriCliPath, 'build', ...process.argv.slice(2)];
const res = spawnSync(process.execPath, args, {
  cwd: projectRoot,
  env,
  stdio: 'inherit',
  shell: false,
});

if (res.error) {
  console.error(res.error);
  process.exit(1);
}
process.exit(res.status ?? 1);
