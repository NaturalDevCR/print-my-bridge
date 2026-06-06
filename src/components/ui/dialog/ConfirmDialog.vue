<script setup lang="ts">
import Button from "../Button.vue";
import Modal from "../Modal.vue";

withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    message: string;
    confirmLabel?: string;
    cancelLabel?: string;
    danger?: boolean;
  }>(),
  {
    confirmLabel: "Confirm",
    cancelLabel: "Cancel",
    danger: false,
  },
);

const emit = defineEmits<{
  confirm: [];
  cancel: [];
}>();
</script>

<template>
  <Modal :open="open" :title="title" size="sm" @close="emit('cancel')">
    <p class="text-sm leading-6 text-[var(--muted)]">{{ message }}</p>

    <template #footer>
      <div class="flex justify-end gap-2">
        <Button variant="secondary" @click="emit('cancel')">{{ cancelLabel }}</Button>
        <Button :variant="danger ? 'danger' : 'primary'" @click="emit('confirm')">
          {{ confirmLabel }}
        </Button>
      </div>
    </template>
  </Modal>
</template>
