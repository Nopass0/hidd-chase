import { execSync } from "child_process";
import * as fs from "fs";
import * as path from "path";

interface BuildConfig {
  platform: string;
  arch: string;
  target: string;
  extension: string;
  executableName: string;
}

const COLORS = {
  green: "\x1b[32m",
  yellow: "\x1b[33m",
  red: "\x1b[31m",
  cyan: "\x1b[36m",
  reset: "\x1b[0m",
} as const;

function log(message: string, color: keyof typeof COLORS = "reset"): void {
  console.log(`${COLORS[color]}${message}${COLORS.reset}`);
}

function getBuildConfigs(): BuildConfig[] {
  return [
    {
      platform: "windows",
      arch: "x64",
      target: "x86_64-pc-windows-msvc",
      extension: ".exe",
      executableName: "hidd.exe",
    },
    {
      platform: "linux",
      arch: "x64",
      target: "x86_64-unknown-linux-gnu",
      extension: "",
      executableName: "hidd",
    },
  ];
}

async function buildForPlatform(config: BuildConfig): Promise<void> {
  log(`Building for ${config.platform} (${config.arch})...`, "yellow");

  const releaseDir = path.join(
    "release_build",
    `${config.platform}-${config.arch}`
  );
  fs.mkdirSync(releaseDir, { recursive: true });

  try {
    // Use native cargo for Linux builds when on Linux
    if (process.platform === "linux" && config.platform === "linux") {
      execSync(`cargo build --target ${config.target} --release`, { stdio: 'inherit' });
    } else {
      // Use cross for cross-compilation
      execSync(`cross build --target ${config.target} --release`, { stdio: 'inherit' });
    }

    const sourceFile = path.join(
      "target",
      config.target,
      "release",
      config.executableName
    );

    const targetFile = path.join(releaseDir, config.executableName);

    if (fs.existsSync(sourceFile)) {
      fs.copyFileSync(sourceFile, targetFile);

      // Set executable permissions for Unix-like systems
      if (config.platform !== "windows") {
        fs.chmodSync(targetFile, 0o755);
      }

      log(
        `Build for ${config.platform} (${config.arch}) completed successfully`,
        "green"
      );
    } else {
      throw new Error(`Executable not found: ${sourceFile}`);
    }
  } catch (error) {
    log(
      `Error building for ${config.platform} (${config.arch}): ${error}`,
      "red"
    );
  }
}

async function main() {
  log("Starting release build process...", "cyan");

  // Clean build directory
  if (fs.existsSync("release_build")) {
    fs.rmSync("release_build", { recursive: true, force: true });
  }

  // Get build configurations
  const configs = getBuildConfigs();

  // Build for all platforms
  for (const config of configs) {
    await buildForPlatform(config);
  }

  log("Build process completed", "cyan");
}

main().catch((error) => {
  log(`An error occurred: ${error}`, "red");
  process.exit(1);
});