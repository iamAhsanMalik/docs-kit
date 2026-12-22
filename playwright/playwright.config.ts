import { defineConfig, devices } from "@playwright/test";

const host = process.env.HOST || "127.0.0.1";
const port = Number(process.env.PORT || 4173);
const rawBase = (process.env.BASE_PATH || "").replace(/^\/+|\/+$/g, "");
const basePath = rawBase ? `/${rawBase}/` : "/";

export default defineConfig({
  testDir: ".",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  workers: process.env.CI ? 4 : undefined,
  reporter: process.env.CI ? [["list"]] : "list",
  timeout: 15_000,
  expect: {
    timeout: 6_000,
  },
  use: {
    baseURL: `http://${host}:${port}${basePath}`,
    trace: "on-first-retry",
  },
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"] },
    },
  ],
  webServer: {
    command: "node serve.mjs",
    url: `http://${host}:${port}${basePath}`,
    reuseExistingServer: !process.env.CI,
    timeout: 10_000,
    stdout: "pipe",
    stderr: "pipe",
  },
});
