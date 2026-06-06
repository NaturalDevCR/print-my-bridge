<script setup lang="ts">
import { ClipboardIcon } from "@heroicons/vue/24/outline";
import IconButton from "./IconButton.vue";

withDefaults(
  defineProps<{
    code: string;
    language?: string;
    copyLabel?: string;
  }>(),
  {
    language: "text",
    copyLabel: "Copy code",
  },
);

const emit = defineEmits<{
  copy: [code: string];
}>();
</script>

<template>
  <div class="overflow-hidden rounded-[var(--radius-control)] border border-[var(--border)] bg-[#0c1110] text-sm text-slate-100">
    <div class="flex items-center justify-between border-b border-white/10 px-3 py-2">
      <span class="text-xs uppercase tracking-wide text-slate-400">{{ language }}</span>
      <IconButton :label="copyLabel" variant="ghost" size="sm" @click="emit('copy', code)">
        <ClipboardIcon class="h-4 w-4" aria-hidden="true" />
      </IconButton>
    </div>
    <pre class="max-h-96 overflow-auto p-3 font-mono text-xs leading-6"><code>{{ code }}</code></pre>
  </div>
</template>
