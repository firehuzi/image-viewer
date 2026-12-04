import { defineConfig } from "vitest/config";

// Only the pure logic lives in *.test.ts and runs under node. Component tests
// that need a DOM are intentionally out of scope for V1.0 (SPEC §14.4); the
// desktop UI automation gap is recorded in TESTING, not papered over here.
export default defineConfig({
  test: {
    environment: "node",
    include: ["src/**/*.test.ts"],
  },
});
