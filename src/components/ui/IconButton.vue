<script setup lang="ts">
withDefaults(defineProps<{
  label: string;
  variant?: "default" | "danger" | "ghost";
  disabled?: boolean;
  type?: "button" | "submit" | "reset";
}>(), {
  variant: "default",
  type: "button",
});

const emit = defineEmits<{ click: [MouseEvent] }>();

const base = "inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-[var(--radius-control)] transition duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--ring)] focus-visible:ring-offset-2 focus-visible:ring-offset-[var(--bg)] disabled:cursor-not-allowed disabled:opacity-50 active:translate-y-px";
const variants = {
  default: "border bg-[var(--surface)] text-[var(--muted-strong)] hover:bg-[var(--surface-muted)] hover:text-[var(--text)]",
  danger: "bg-red-600 text-white hover:bg-red-700",
  ghost: "text-[var(--muted-strong)] hover:bg-[var(--surface-muted)] hover:text-[var(--text)]",
};
</script>

<template>
  <button
    :type="type"
    :aria-label="label"
    :title="label"
    :disabled="disabled"
    :class="[base, variants[variant]]"
    @click="(event) => !disabled && emit('click', event)"
  >
    <slot />
  </button>
</template>
