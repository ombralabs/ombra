import assert from "node:assert/strict";
import path from "node:path";
import { describe, it } from "node:test";
import { runCli } from "../dist/esm/cli.js";
import { SDK_VERSION } from "../dist/esm/index.js";
import { makeFakeEngine, withIsolatedEnv } from "./helpers.js";

describe("CLI engine version selection", () => {
  it("selects the same install revision for spaced and equals version flags", async () => {
    await withIsolatedEnv(async ({ cacheDir }) => {
      const pinned = makeFakeEngine(path.join(cacheDir, "engines", "151.0.7922.108-7"), { version: "151.0.7922.108-7" });
      makeFakeEngine(path.join(cacheDir, "engines", "151.0.7922.108-9"), { version: "151.0.7922.108-9" });
      const output: string[] = [];
      const errors: string[] = [];
      const io = { stdout: (line: string) => output.push(line), stderr: (line: string) => errors.push(line) };
      for (const args of [["install", "--version", "151.0.7922.108-7"], ["install", "--version=151.0.7922.108-7"]]) {
        output.length = 0;
        assert.equal(await runCli(args, io), 0, errors.join("\n"));
        assert.deepEqual(output, [pinned]);
      }
      output.length = 0;
      assert.equal(await runCli(["--version"], io), 0);
      assert.deepEqual(output, [SDK_VERSION]);
      assert.equal(await runCli(["install", "--version"], io), 1);
      assert.match(errors.join("\n"), /--version.*value/);
    });
  });

  it("reports external app and env binary overrides during CLI update", async () => {
    await withIsolatedEnv(async ({ tmpRoot, appEnginesDir }) => {
      const appBin = makeFakeEngine(path.join(appEnginesDir, "versions", "159.0.8154.58-1"), {
        version: "159.0.8154.58-1",
      });
      const output: string[] = [];
      const errors: string[] = [];
      const io = { stdout: (line: string) => output.push(line), stderr: (line: string) => errors.push(line) };
      assert.equal(await runCli(["update"], io), 0, errors.join("\n"));
      assert.match(output.join("\n"), new RegExp(`source=app.*skipped`));
      assert.ok(output.join("\n").includes(appBin));

      const envBin = makeFakeEngine(path.join(tmpRoot, "env-engine"), { version: "159.0.8154.58-1" });
      process.env.OMBRA_BINARY_PATH = envBin;
      output.length = 0;
      assert.equal(await runCli(["update"], io), 0, errors.join("\n"));
      assert.match(output.join("\n"), new RegExp(`source=env.*skipped`));
      assert.ok(output.join("\n").includes(envBin));
    });
  });
});
