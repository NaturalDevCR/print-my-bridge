<script setup lang="ts">
withDefaults(defineProps<{
  tone?: "neutral" | "success" | "warning" | "danger" | "info" | "brand";
}>(), {
  tone: "neutral",
});

const tones = {
  neutral: "bg-[var(--surface-muted)] text-[var(--muted-strong)] ring-[var(--border)]",
  success: "bg-emerald-500/12 text-emerald-700 ring-emerald-500/20 dark:text-emerald-300",
  warning: "bg-amber-500/12 text-amber-700 ring-amber-500/20 dark:text-amber-300",
  danger: "bg-red-500/12 text-red-700 ring-red-500/20 dark:text-red-300",
  info: "bg-sky-500/12 text-sky-700 ring-sky-500/20 dark:text-sky-300",
  brand: "bg-brand-500/12 text-brand-700 ring-brand-500/20 dark:text-brand-300",
};
</script>

<template>
  <span :class="['inline-flex items-center rounded-md px-2 py-1 text-xs font-medium ring-1 ring-inset', tones[tone]]">
    <slot />
  </span>
</template>
