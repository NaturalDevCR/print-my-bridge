<script setup lang="ts">
import Spinner from "./Spinner.vue";

const props = withDefaults(defineProps<{
  variant?: "primary" | "secondary" | "danger" | "ghost";
  size?: "sm" | "md";
  loading?: boolean;
  disabled?: boolean;
  type?: "button" | "submit" | "reset";
}>(), {
  variant: "primary",
  size: "md",
  type: "button",
});

const emit = defineEmits<{ click: [MouseEvent] }>();

const base = "inline-flex shrink-0 items-center justify-center gap-2 rounded-[var(--radius-control)] font-medium transition duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--ring)] focus-visible:ring-offset-2 focus-visible:ring-offset-[var(--bg)] disabled:cursor-not-allowed disabled:opacity-50 active:translate-y-px";
const variants: Record<NonNullable<typeof props.variant>, string> = {
  primary: "bg-brand-600 text-white shadow-[0_10px_24px_rgb(15_143_107_/_0.22)] hover:bg-brand-700 dark:bg-brand-500 dark:text-slate-950 dark:hover:bg-brand-400",
  secondary: "border bg-[var(--surface)] text-[var(--text)] hover:bg-[var(--surface-muted)]",
  danger: "bg-red-600 text-white shadow-[0_10px_24px_rgb(194_65_58_/_0.2)] hover:bg-red-700 dark:bg-red-500 dark:text-white",
  ghost: "text-[var(--muted-strong)] hover:bg-[var(--surface-muted)] hover:text-[var(--text)]",
};
const sizes: Record<NonNullable<typeof props.size>, string> = {
  sm: "h-8 px-3 text-xs",
  md: "h-10 px-4 text-sm",
};

function onClick(event: MouseEvent): void {
  if (props.disabled || props.loading) return;
  emit("click", event);
}
</script>

<template>
  <button
    :type="type"
    :disabled="disabled || loading"
    :class="[base, variants[variant], sizes[size]]"
    @click="onClick"
  >
    <Spinner v-if="loading" class="h-4 w-4" />
    <slot />
  </button>
</template>
