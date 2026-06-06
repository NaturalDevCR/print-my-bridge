<script setup lang="ts">
const props = defineProps<{
  id?: string;
  modelValue?: boolean;
  label?: string;
  disabled?: boolean;
}>();

const emit = defineEmits<{ "update:modelValue": [boolean] }>();
const checkboxId = props.id || `checkbox-${Math.random().toString(36).slice(2)}`;
</script>

<template>
  <label class="inline-flex items-center gap-2 text-sm font-medium text-[var(--text)]" :for="checkboxId">
    <input
      :id="checkboxId"
      type="checkbox"
      :checked="modelValue"
      :disabled="disabled"
      class="h-4 w-4 rounded border-[var(--border-strong)] text-brand-600 focus:ring-[var(--ring)] disabled:cursor-not-allowed disabled:opacity-60"
      @change="emit('update:modelValue', ($event.target as HTMLInputElement).checked)"
    />
    <span v-if="label">{{ label }}</span>
  </label>
</template>
