<script setup lang="ts">
import ConfirmDialog from "./ConfirmDialog.vue";
import PromptDialog from "./PromptDialog.vue";
import { useDialog } from "./useDialog";

const { state, resolveConfirm, resolvePrompt } = useDialog();
</script>

<template>
  <ConfirmDialog
    :open="Boolean(state.confirm)"
    :title="state.confirm?.title ?? ''"
    :message="state.confirm?.message ?? ''"
    :confirm-label="state.confirm?.confirmLabel"
    :cancel-label="state.confirm?.cancelLabel"
    :danger="state.confirm?.danger"
    @confirm="resolveConfirm(true)"
    @cancel="resolveConfirm(false)"
  />

  <PromptDialog
    :open="Boolean(state.prompt)"
    :title="state.prompt?.title ?? ''"
    :label="state.prompt?.label ?? ''"
    :message="state.prompt?.message"
    :placeholder="state.prompt?.placeholder"
    :initial-value="state.prompt?.initialValue"
    :confirm-label="state.prompt?.confirmLabel"
    :cancel-label="state.prompt?.cancelLabel"
    :required="state.prompt?.required"
    @submit="resolvePrompt"
    @cancel="resolvePrompt(null)"
  />
</template>
