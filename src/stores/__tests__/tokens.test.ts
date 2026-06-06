import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

const invokeMock = vi.hoisted(() => vi.fn());

vi.mock("@tauri-apps/api/core", () => ({
  invoke: invokeMock,
}));

import { useTokenStore } from "../tokens";

describe("token store honesty", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    invokeMock.mockReset();
  });

  it("propagates create errors and does not fabricate dev tokens", async () => {
    invokeMock.mockRejectedValue(new Error("backend down"));
    const store = useTokenStore();

    await expect(store.createToken("X", ["print"])).rejects.toThrow("backend down");

    expect(store.tokens.find((token) => token.token?.startsWith("pk_dev_"))).toBeUndefined();
    expect(store.tokens).toHaveLength(0);
  });
});
