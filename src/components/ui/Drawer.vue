<script setup lang="ts">
import { computed } from "vue";
import Modal from "./Modal.vue";

const props = withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    side?: "left" | "right";
  }>(),
  {
    side: "left",
  },
);

defineEmits<{
  close: [];
}>();

const placement = computed(() =>
  props.side === "left" ? "mr-auto rounded-l-none" : "ml-auto rounded-r-none",
);
</script>

<template>
  <Modal :open="open" :title="title" size="sm" @close="$emit('close')">
    <div :class="['min-h-[60dvh]', placement]">
      <slot />
    </div>
  </Modal>
</template>
