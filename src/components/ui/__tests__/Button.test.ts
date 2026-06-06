import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";
import Button from "../Button.vue";

describe("Button", () => {
  it("renders label and emits click", async () => {
    const wrapper = mount(Button, { slots: { default: "Save" } });

    expect(wrapper.text()).toContain("Save");
    await wrapper.trigger("click");
    expect(wrapper.emitted("click")).toBeTruthy();
  });

  it("does not emit when disabled", async () => {
    const wrapper = mount(Button, { props: { disabled: true }, slots: { default: "Save" } });

    await wrapper.trigger("click");

    expect(wrapper.emitted("click")).toBeFalsy();
  });
});
