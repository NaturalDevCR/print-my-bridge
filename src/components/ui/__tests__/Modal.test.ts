import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";
import Modal from "../Modal.vue";

describe("Modal", () => {
  it("emits close on Escape", async () => {
    const wrapper = mount(Modal, { props: { open: true, title: "T" } });

    await wrapper
      .get("[data-testid=modal-panel]")
      .trigger("keydown", { key: "Escape" });

    expect(wrapper.emitted("close")).toBeTruthy();
  });
});
