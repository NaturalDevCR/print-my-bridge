<script setup lang="ts">
withDefaults(
  defineProps<{
    text: string;
    side?: "top" | "bottom";
  }>(),
  {
    side: "top",
  },
);
</script>

<template>
  <span class="group relative inline-flex">
    <slot />
    <span
      :class="[
        'pointer-events-none absolute left-1/2 z-20 w-max max-w-64 -translate-x-1/2 rounded-[var(--radius-control)] bg-[var(--text-strong)] px-2 py-1 text-xs font-medium text-[var(--bg)] opacity-0 shadow-lg transition group-hover:opacity-100 group-focus-within:opacity-100',
        side === 'top' ? 'bottom-full mb-2' : 'top-full mt-2',
      ]"
      role="tooltip"
    >
      {{ text }}
    </span>
  </span>
</template>
