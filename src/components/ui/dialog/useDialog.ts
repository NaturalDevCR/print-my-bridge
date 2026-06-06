import { readonly, reactive } from "vue";

export interface ConfirmOptions {
  title: string;
  message: string;
  confirmLabel?: string;
  cancelLabel?: string;
  danger?: boolean;
}

export interface PromptOptions {
  title: string;
  label: string;
  message?: string;
  placeholder?: string;
  initialValue?: string;
  confirmLabel?: string;
  cancelLabel?: string;
  required?: boolean;
}

interface ConfirmRequest extends ConfirmOptions {
  resolve: (value: boolean) => void;
}

interface PromptRequest extends PromptOptions {
  resolve: (value: string | null) => void;
}

const state = reactive<{
  confirm: ConfirmRequest | null;
  prompt: PromptRequest | null;
}>({
  confirm: null,
  prompt: null,
});

function confirm(options: ConfirmOptions) {
  return new Promise<boolean>((resolve) => {
    state.confirm = { ...options, resolve };
  });
}

function prompt(options: PromptOptions) {
  return new Promise<string | null>((resolve) => {
    state.prompt = { ...options, resolve };
  });
}

function resolveConfirm(value: boolean) {
  state.confirm?.resolve(value);
  state.confirm = null;
}

function resolvePrompt(value: string | null) {
  state.prompt?.resolve(value);
  state.prompt = null;
}

export function useDialog() {
  return {
    state: readonly(state),
    confirm,
    prompt,
    resolveConfirm,
    resolvePrompt,
  };
}
