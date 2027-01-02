import { describe, expect, it } from "vitest";
import { oneAtATime } from "./save";

/** A run the test ends by hand, counting how many started. */
function controlledRun() {
  const ends: (() => void)[] = [];
  const run = () => new Promise<void>((resolve) => ends.push(resolve));
  const end = (index: number) => ends[index]?.();
  return { run, end, started: () => ends.length };
}

describe("oneAtATime", () => {
  it("runs once when called once", async () => {
    const { run, end, started } = controlledRun();
    const call = oneAtATime(run);
    const done = call();
    end(0);
    await done;
    expect(started()).toBe(1);
  });

  it("runs a call made during a run once that run ends", async () => {
    const { run, end, started } = controlledRun();
    const call = oneAtATime(run);
    const first = call();
    await call();
    expect(started()).toBe(1);
    end(0);
    await Promise.resolve();
    await Promise.resolve();
    expect(started()).toBe(2);
    end(1);
    await first;
    expect(started()).toBe(2);
  });

  it("merges the calls made during one run into a single run", async () => {
    const { run, end, started } = controlledRun();
    const call = oneAtATime(run);
    const first = call();
    await call();
    await call();
    await call();
    end(0);
    await Promise.resolve();
    await Promise.resolve();
    end(1);
    await first;
    expect(started()).toBe(2);
  });

  it("runs again after a run that failed", async () => {
    let calls = 0;
    const call = oneAtATime(async () => {
      calls += 1;
      if (calls === 1) {
        throw new Error("disk full");
      }
    });
    await expect(call()).rejects.toThrow("disk full");
    await call();
    expect(calls).toBe(2);
  });
});
