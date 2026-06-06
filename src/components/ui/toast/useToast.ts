import { readonly, ref } from "vue";

export type ToastType = "success" | "error" | "info" | "warning";

export interface ToastInput {
  type?: ToastType;
  title?: string;
  message: string;
  duration?: number;
}

export interface Toast extends Required<Omit<ToastInput, "duration">> {
  id: string;
}

const toasts = ref<Toast[]>([]);
const timers = new Map<string, number>();

function dismiss(id: string) {
  toasts.value = toasts.value.filter((toast) => toast.id !== id);
  const timer = timers.get(id);

  if (timer !== undefined) {
    window.clearTimeout(timer);
    timers.delete(id);
  }
}

function push(input: ToastInput) {
  const id = crypto.randomUUID?.() ?? Math.random().toString(36).slice(2);
  const toast: Toast = {
    id,
    type: input.type ?? "info",
    title: input.title ?? "",
    message: input.message,
  };

  toasts.value = [...toasts.value, toast];

  if (input.duration !== 0) {
    const timer = window.setTimeout(() => dismiss(id), input.duration ?? 4200);
    timers.set(id, timer);
  }

  return id;
}

export function useToast() {
  return {
    toasts: readonly(toasts),
    push,
    dismiss,
    success: (message: string, title?: string) => push({ type: "success", title, message }),
    error: (message: string, title?: string) => push({ type: "error", title, message }),
    info: (message: string, title?: string) => push({ type: "info", title, message }),
    warning: (message: string, title?: string) => push({ type: "warning", title, message }),
  };
}
