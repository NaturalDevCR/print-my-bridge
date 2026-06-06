<script setup lang="ts">
withDefaults(
  defineProps<{
    caption?: string;
  }>(),
  {
    caption: "",
  },
);
</script>

<template>
  <div class="overflow-hidden rounded-[var(--radius-card)] border bg-[var(--surface)] shadow-[var(--shadow-soft)]">
    <div v-if="$slots.header" class="border-b border-[var(--border)] px-5 py-4">
      <slot name="header" />
    </div>
    <div class="overflow-x-auto">
      <table class="min-w-full divide-y divide-[var(--border)] text-sm">
        <caption v-if="caption" class="sr-only">{{ caption }}</caption>
        <slot />
      </table>
    </div>
    <div v-if="$slots.footer" class="border-t border-[var(--border)] px-5 py-4">
      <slot name="footer" />
    </div>
  </div>
</template>
