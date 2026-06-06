<script setup lang="ts">
import { ref, watch } from "vue";
import Button from "../Button.vue";
import Input from "../Input.vue";
import Modal from "../Modal.vue";

const props = withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    label: string;
    message?: string;
    placeholder?: string;
    initialValue?: string;
    confirmLabel?: string;
    cancelLabel?: string;
    required?: boolean;
  }>(),
  {
    initialValue: "",
    confirmLabel: "Continue",
    cancelLabel: "Cancel",
    required: false,
  },
);

const emit = defineEmits<{
  submit: [value: string];
  cancel: [];
}>();

const value = ref(props.initialValue);

watch(
  () => props.open,
  (open) => {
    if (open) {
      value.value = props.initialValue;
    }
  },
);

function submit() {
  const normalized = value.value.trim();

  if (props.required && !normalized) {
    return;
  }

  emit("submit", normalized);
}
</script>

<template>
  <Modal :open="open" :title="title" size="sm" @close="emit('cancel')">
    <form class="space-y-4" @submit.prevent="submit">
      <p v-if="message" class="text-sm leading-6 text-[var(--muted)]">{{ message }}</p>
      <Input
        v-model="value"
        :label="label"
        :placeholder="placeholder"
        :required="required"
      />
    </form>

    <template #footer>
      <div class="flex justify-end gap-2">
        <Button variant="secondary" @click="emit('cancel')">{{ cancelLabel }}</Button>
        <Button :disabled="required && !value.trim()" @click="submit">
          {{ confirmLabel }}
        </Button>
      </div>
    </template>
  </Modal>
</template>
