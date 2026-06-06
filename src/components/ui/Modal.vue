<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";
import { XMarkIcon } from "@heroicons/vue/24/outline";
import IconButton from "./IconButton.vue";

const props = withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    description?: string;
    size?: "sm" | "md" | "lg" | "xl";
    closeLabel?: string;
  }>(),
  {
    size: "md",
    closeLabel: "Close dialog",
  },
);

const emit = defineEmits<{
  close: [];
}>();

const dialogRef = ref<HTMLDialogElement | null>(null);
const panelRef = ref<HTMLElement | null>(null);
const previousActiveElement = ref<HTMLElement | null>(null);
const titleId = `modal-title-${Math.random().toString(36).slice(2)}`;
const descriptionId = `modal-description-${Math.random().toString(36).slice(2)}`;
const inlineTeleport = import.meta.env.MODE === "test";

const sizeClass = computed(
  () =>
    ({
      sm: "max-w-md",
      md: "max-w-xl",
      lg: "max-w-3xl",
      xl: "max-w-5xl",
    })[props.size],
);

const focusableSelector = [
  "a[href]",
  "button:not([disabled])",
  "textarea:not([disabled])",
  "input:not([disabled])",
  "select:not([disabled])",
  "[tabindex]:not([tabindex='-1'])",
].join(",");

function getFocusableElements() {
  return Array.from(
    panelRef.value?.querySelectorAll<HTMLElement>(focusableSelector) ?? [],
  ).filter((element) => !element.hasAttribute("disabled") && element.offsetParent !== null);
}

function restoreFocus() {
  previousActiveElement.value?.focus?.();
  previousActiveElement.value = null;
}

async function openDialog() {
  previousActiveElement.value = document.activeElement as HTMLElement | null;
  document.body.style.overflow = "hidden";
  await nextTick();

  if (dialogRef.value && !dialogRef.value.open) {
    if (typeof dialogRef.value.showModal === "function") {
      dialogRef.value.showModal();
    } else {
      dialogRef.value.setAttribute("open", "");
    }
  }

  await nextTick();
  const [firstFocusable] = getFocusableElements();
  (firstFocusable ?? panelRef.value)?.focus();
}

function closeDialog() {
  document.body.style.overflow = "";

  if (dialogRef.value?.open) {
    if (typeof dialogRef.value.close === "function") {
      dialogRef.value.close();
    } else {
      dialogRef.value.removeAttribute("open");
    }
  }

  restoreFocus();
}

function handleKeydown(event: KeyboardEvent) {
  if (event.key === "Escape") {
    event.preventDefault();
    emit("close");
    return;
  }

  if (event.key !== "Tab") {
    return;
  }

  const focusableElements = getFocusableElements();
  if (focusableElements.length === 0) {
    event.preventDefault();
    panelRef.value?.focus();
    return;
  }

  const first = focusableElements[0];
  const last = focusableElements[focusableElements.length - 1];

  if (event.shiftKey && document.activeElement === first) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault();
    first.focus();
  }
}

watch(
  () => props.open,
  (open) => {
    if (open) {
      void openDialog();
    } else {
      closeDialog();
    }
  },
  { immediate: true },
);

onBeforeUnmount(closeDialog);
</script>

<template>
  <Teleport to="body" :disabled="inlineTeleport">
    <dialog
      ref="dialogRef"
      class="fixed inset-0 z-50 m-0 h-dvh max-h-none w-dvw max-w-none overflow-hidden bg-transparent p-0 text-[var(--text)] backdrop:bg-black/50"
      role="dialog"
      aria-modal="true"
      :aria-labelledby="titleId"
      :aria-describedby="description ? descriptionId : undefined"
      @cancel.prevent="emit('close')"
    >
      <div
        v-if="open"
        class="fixed inset-0 bg-black/55 motion-safe:animate-[fade-in_140ms_ease-out]"
        data-testid="modal-scrim"
        aria-hidden="true"
        @click="emit('close')"
      />

      <div
        v-if="open"
        class="fixed inset-0 flex items-center justify-center overflow-y-auto p-4 sm:p-6"
      >
        <section
          ref="panelRef"
          :class="[
            'relative flex max-h-[calc(100dvh-2rem)] w-full flex-col overflow-hidden rounded-[var(--radius-card)] border border-[var(--border)] bg-[var(--surface)] shadow-2xl outline-none focus-visible:ring-2 focus-visible:ring-[var(--ring)] motion-safe:animate-[modal-in_160ms_ease-out]',
            sizeClass,
          ]"
          tabindex="-1"
          data-testid="modal-panel"
          @keydown="handleKeydown"
        >
          <header class="flex items-start justify-between gap-4 border-b border-[var(--border)] px-5 py-4">
            <div class="min-w-0">
              <h2 :id="titleId" class="text-base font-semibold text-[var(--text)]">
                {{ title }}
              </h2>
              <p
                v-if="description"
                :id="descriptionId"
                class="mt-1 text-sm text-[var(--muted)]"
              >
                {{ description }}
              </p>
            </div>
            <IconButton :label="closeLabel" variant="ghost" size="sm" @click="emit('close')">
              <XMarkIcon class="h-5 w-5" aria-hidden="true" />
            </IconButton>
          </header>

          <div class="overflow-y-auto px-5 py-5">
            <slot />
          </div>

          <footer v-if="$slots.footer" class="border-t border-[var(--border)] px-5 py-4">
            <slot name="footer" />
          </footer>
        </section>
      </div>
    </dialog>
  </Teleport>
</template>
