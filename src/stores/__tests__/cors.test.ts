import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

const invokeMock = vi.hoisted(() => vi.fn());

vi.mock("@tauri-apps/api/core", () => ({
  invoke: invokeMock,
}));

import { useCorsStore } from "../cors";

describe("cors store updates", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    invokeMock.mockReset();
  });

  it("updates domain description without passing the domain as description", async () => {
    invokeMock.mockResolvedValue({
      id: "d1",
      domain: "app.example.com",
      description: "Production app",
      isActive: true,
      createdAt: "2026-06-05T00:00:00Z",
      lastUsed: null,
    });
    const store = useCorsStore();
    store.domains = [
      {
        id: "d1",
        domain: "app.example.com",
        isActive: true,
        createdAt: "2026-06-05T00:00:00Z",
      },
    ];

    await store.updateDomainDescription("d1", "Production app");

    expect(invokeMock).toHaveBeenCalledWith("update_cors_domain", {
      domainId: "d1",
      description: "Production app",
    });
    expect(store.domains[0].domain).toBe("app.example.com");
    expect(store.domains[0].description).toBe("Production app");
  });
});
