<script setup lang="ts">
const props = defineProps<{
  id?: string;
  label?: string;
  modelValue?: string | number;
  error?: string;
  disabled?: boolean;
}>();

const emit = defineEmits<{ "update:modelValue": [string] }>();
const selectId = props.id || `select-${Math.random().toString(36).slice(2)}`;
</script>

<template>
  <label class="grid gap-1.5 text-sm" :for="selectId">
    <span v-if="label" class="font-medium text-[var(--text)]">{{ label }}</span>
    <select
      :id="selectId"
      :value="modelValue"
      :disabled="disabled"
      :aria-invalid="Boolean(error)"
      class="h-10 rounded-[var(--radius-control)] border bg-[var(--surface)] px-3 text-sm text-[var(--text)] outline-none transition focus:border-brand-500 focus:ring-2 focus:ring-[var(--ring)] disabled:cursor-not-allowed disabled:opacity-60"
      @change="emit('update:modelValue', ($event.target as HTMLSelectElement).value)"
    >
      <slot />
    </select>
    <span v-if="error" class="text-xs text-red-600 dark:text-red-300">{{ error }}</span>
  </label>
</template>
