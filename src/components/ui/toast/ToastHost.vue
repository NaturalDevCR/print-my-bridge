<script setup lang="ts">
import {
  CheckCircleIcon,
  ExclamationCircleIcon,
  ExclamationTriangleIcon,
  InformationCircleIcon,
  XMarkIcon,
} from "@heroicons/vue/24/outline";
import IconButton from "../IconButton.vue";
import { type ToastType, useToast } from "./useToast";

const { toasts, dismiss } = useToast();

const styles: Record<ToastType, { icon: typeof InformationCircleIcon; class: string }> = {
  success: {
    icon: CheckCircleIcon,
    class: "text-emerald-600 dark:text-emerald-300",
  },
  error: {
    icon: ExclamationCircleIcon,
    class: "text-red-600 dark:text-red-300",
  },
  info: {
    icon: InformationCircleIcon,
    class: "text-brand-600 dark:text-brand-300",
  },
  warning: {
    icon: ExclamationTriangleIcon,
    class: "text-amber-600 dark:text-amber-300",
  },
};
</script>

<template>
  <div
    class="pointer-events-none fixed right-4 top-4 z-[70] flex w-[calc(100vw-2rem)] max-w-sm flex-col gap-3 sm:right-6 sm:top-6"
    aria-live="polite"
    aria-atomic="true"
  >
    <TransitionGroup
      enter-active-class="transition duration-150 ease-out motion-reduce:transition-none"
      enter-from-class="translate-y-2 opacity-0"
      enter-to-class="translate-y-0 opacity-100"
      leave-active-class="transition duration-100 ease-in motion-reduce:transition-none"
      leave-from-class="translate-y-0 opacity-100"
      leave-to-class="translate-y-2 opacity-0"
    >
      <article
        v-for="toast in toasts"
        :key="toast.id"
        class="pointer-events-auto flex gap-3 rounded-[var(--radius-card)] border border-[var(--border)] bg-[var(--surface-elevated)] p-4 text-sm text-[var(--text)] shadow-xl"
        role="status"
      >
        <component
          :is="styles[toast.type].icon"
          :class="['mt-0.5 h-5 w-5 flex-none', styles[toast.type].class]"
          aria-hidden="true"
        />
        <div class="min-w-0 flex-1">
          <p v-if="toast.title" class="font-semibold">{{ toast.title }}</p>
          <p class="text-[var(--muted)]">{{ toast.message }}</p>
        </div>
        <IconButton
          :label="`Dismiss ${toast.type} notification`"
          size="sm"
          variant="ghost"
          @click="dismiss(toast.id)"
        >
          <XMarkIcon class="h-4 w-4" aria-hidden="true" />
        </IconButton>
      </article>
    </TransitionGroup>
  </div>
</template>
