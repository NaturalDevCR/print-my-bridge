<script setup lang="ts">
withDefaults(defineProps<{
  modelValue?: boolean;
  label?: string;
  disabled?: boolean;
}>(), {
  modelValue: false,
});

const emit = defineEmits<{ "update:modelValue": [boolean] }>();
</script>

<template>
  <button
    type="button"
    role="switch"
    :aria-checked="modelValue"
    :disabled="disabled"
    class="inline-flex items-center gap-3 rounded-[var(--radius-control)] text-sm font-medium text-[var(--text)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--ring)] disabled:cursor-not-allowed disabled:opacity-60"
    @click="emit('update:modelValue', !modelValue)"
  >
    <span
      :class="[
        'relative h-6 w-11 rounded-full border transition',
        modelValue ? 'border-brand-500 bg-brand-600' : 'border-[var(--border)] bg-[var(--surface-muted)]',
      ]"
    >
      <span
        :class="[
          'absolute top-0.5 h-[1.125rem] w-[1.125rem] rounded-full bg-[var(--surface)] shadow transition',
          modelValue ? 'left-[1.375rem]' : 'left-0.5',
        ]"
      />
    </span>
    <span v-if="label">{{ label }}</span>
  </button>
</template>
