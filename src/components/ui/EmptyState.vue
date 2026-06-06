<script setup lang="ts">
defineProps<{
  title: string;
  description?: string;
}>();
</script>

<template>
  <div class="grid place-items-center rounded-[var(--radius-card)] border border-dashed bg-[var(--surface)] px-6 py-12 text-center">
    <div class="mx-auto grid max-w-sm gap-3">
      <div v-if="$slots.icon" class="mx-auto grid h-11 w-11 place-items-center rounded-[var(--radius-control)] bg-[var(--surface-muted)] text-[var(--muted-strong)]">
        <slot name="icon" />
      </div>
      <h3 class="text-base font-semibold text-[var(--text-strong)]">{{ title }}</h3>
      <p v-if="description" class="text-sm leading-6 text-[var(--muted)]">{{ description }}</p>
      <div v-if="$slots.default" class="mt-2 flex justify-center">
        <slot />
      </div>
    </div>
  </div>
</template>
