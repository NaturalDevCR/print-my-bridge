<script setup lang="ts">
const props = withDefaults(defineProps<{
  id?: string;
  label?: string;
  modelValue?: string | number;
  type?: string;
  placeholder?: string;
  error?: string;
  hint?: string;
  disabled?: boolean;
  required?: boolean;
}>(), {
  type: "text",
});

const emit = defineEmits<{ "update:modelValue": [string] }>();
const inputId = props.id || `input-${Math.random().toString(36).slice(2)}`;
</script>

<template>
  <label class="grid gap-1.5 text-sm" :for="inputId">
    <span v-if="label" class="font-medium text-[var(--text)]">{{ label }}</span>
    <input
      :id="inputId"
      :type="type"
      :value="modelValue"
      :placeholder="placeholder"
      :disabled="disabled"
      :required="required"
      :aria-invalid="Boolean(error)"
      :aria-required="required"
      :aria-describedby="error ? `${inputId}-error` : hint ? `${inputId}-hint` : undefined"
      class="h-10 rounded-[var(--radius-control)] border bg-[var(--surface)] px-3 text-sm text-[var(--text)] outline-none transition placeholder:text-[var(--muted)] focus:border-brand-500 focus:ring-2 focus:ring-[var(--ring)] disabled:cursor-not-allowed disabled:opacity-60"
      @input="emit('update:modelValue', ($event.target as HTMLInputElement).value)"
    />
    <span v-if="hint && !error" :id="`${inputId}-hint`" class="text-xs text-[var(--muted)]">{{ hint }}</span>
    <span v-if="error" :id="`${inputId}-error`" class="text-xs text-red-600 dark:text-red-300">{{ error }}</span>
  </label>
</template>
