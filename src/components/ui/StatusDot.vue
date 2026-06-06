<script setup lang="ts">
withDefaults(defineProps<{
  tone?: "neutral" | "success" | "warning" | "danger" | "info" | "brand";
}>(), {
  tone: "neutral",
});

const tones = {
  neutral: "bg-slate-400",
  success: "bg-emerald-500",
  warning: "bg-amber-500",
  danger: "bg-red-500",
  info: "bg-sky-500",
  brand: "bg-brand-500",
};
</script>

<template>
  <span class="inline-flex items-center gap-2">
    <span :class="['h-2.5 w-2.5 rounded-full', tones[tone]]" aria-hidden="true" />
    <slot />
  </span>
</template>
