# Fase 2 — Rediseño UI/UX — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Reemplazar la estética genérica por un design system propio con dark mode, una librería de componentes consistente y accesible, y eliminar todos los diálogos nativos (`alert/confirm/prompt`).

**Architecture:** Tokens de diseño definidos en CSS con `@theme` de Tailwind v4 (se elimina `tailwind.config.js`, ignorado en v4). Primitivas reutilizables en `src/components/ui/` (Button, Card, Modal con focus-trap, Toast, ConfirmDialog, PromptDialog, Table, Badge, inputs, EmptyState, Spinner). Cada página se rehace sobre esas primitivas. Onboarding/first-run nuevo. Objetivo de accesibilidad WCAG 2.1 AA.

**Tech Stack:** Vue 3 `<script setup>`, Tailwind v4 (`@theme`), Vitest + @vue/test-utils, Heroicons.

**Spec de referencia:** [../specs/2026-06-04-print-my-bridge-redesign-design.md](../specs/2026-06-04-print-my-bridge-redesign-design.md) §6 — resuelve **U1, U2, U4, U5, U7, U8, B1, U6 (logo/favicon)**.

**Precondición:** Fase 1 completa (eventos, stores honestos, first-run backend). Rama `fase-2-rediseno`.

> **Nota de diseño:** las decisiones de paleta/tipografía concretas (valores hex finales, par tipográfico, logotipo) conviene validarlas visualmente con el usuario o con la skill de diseño antes de congelarlas. Este plan fija la **estructura** del design system; los valores son un punto de partida ajustable.

---

## Mapa de archivos

- Delete: `tailwind.config.js` (B1).
- Modify: `src/style.css` — tokens `@theme`, modo claro/oscuro, primitivas base.
- Create: `src/components/ui/{Button,IconButton,Card,Modal,Drawer,Badge,StatusDot,Input,Select,Toggle,Checkbox,EmptyState,Spinner,Tooltip,Table,CodeBlock}.vue`.
- Create: `src/components/ui/toast/{ToastHost.vue,useToast.ts}`.
- Create: `src/components/ui/dialog/{ConfirmDialog.vue,PromptDialog.vue,useDialog.ts}`.
- Create: `src/composables/useTheme.ts` — claro/oscuro persistido en prefs UI.
- Create: `src/pages/Setup.vue` — onboarding/first-run.
- Modify: `src/App.vue`, `src/components/{Header,Sidebar}.vue` — branding, ToastHost, tema.
- Modify: `src/pages/{Dashboard,Printers,Jobs,Tokens,Cors,Settings,Docs}.vue` — usar primitivas.
- Create: `src/assets/logo.svg`, `public/favicon.svg` — branding (U6).
- Create: tests en `src/components/ui/__tests__/`.

---

### Task 1: Tokens del design system (`@theme`) + dark mode (U1, U7, B1)

**Files:**
- Delete: `tailwind.config.js`
- Modify: `src/style.css`
- Create: `src/composables/useTheme.ts`

- [ ] **Step 1: Eliminar la config v3 muerta**

```bash
git rm tailwind.config.js
```

- [ ] **Step 2: Definir tokens en `style.css`**

Reescribir `style.css` con `@import "tailwindcss";` + `@theme` (valores iniciales ajustables) y variables por tema:

```css
@import "tailwindcss";
@custom-variant dark (&:where(.dark, .dark *));

@theme {
  --font-sans: "Inter", system-ui, sans-serif;
  --radius-card: 0.75rem;
  /* Paleta de marca (ajustable) */
  --color-brand-50:#eef2ff; --color-brand-100:#e0e7ff; --color-brand-300:#a5b4fc;
  --color-brand-500:#6366f1; --color-brand-600:#4f46e5; --color-brand-700:#4338ca;
}

@layer base {
  :root {
    --bg: #f8fafc; --surface: #ffffff; --text: #0f172a; --muted: #64748b;
    --border: #e2e8f0; --ring: var(--color-brand-500);
  }
  .dark {
    --bg: #0b1120; --surface: #111827; --text: #e5e7eb; --muted: #94a3b8;
    --border: #1f2937; --ring: var(--color-brand-300);
  }
  html, body { background: var(--bg); color: var(--text); }
  body { font-family: var(--font-sans); }
  * { border-color: var(--border); }
}
```

(Las primitivas `.btn-*`/`.card` antiguas se sustituyen por componentes en Task 2; eliminarlas de `style.css`.)

- [ ] **Step 3: Composable de tema**

Crear `src/composables/useTheme.ts` que lea/guarde `theme: 'light'|'dark'|'system'` (en una pequeña store de preferencias UI persistida en localStorage — único uso permitido de localStorage) y aplique/quite la clase `.dark` en `document.documentElement`, respetando `prefers-color-scheme` cuando es `system`.

- [ ] **Step 4: Build**

Run: `npm run build`
Expected: compila; la app respeta el tema.

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat(ui): design tokens via @theme + dark mode; drop v3 config (U1,U7,B1)"
```

---

### Task 2: Primitivas base (Button, Card, Badge, Input, Spinner, EmptyState)

**Files:**
- Create: `src/components/ui/Button.vue`, `Card.vue`, `Badge.vue`, `StatusDot.vue`, `Input.vue`, `Select.vue`, `Toggle.vue`, `Checkbox.vue`, `Spinner.vue`, `EmptyState.vue`, `IconButton.vue`
- Create: `src/components/ui/__tests__/Button.test.ts`

- [ ] **Step 1: Test de Button**

Crear `src/components/ui/__tests__/Button.test.ts`:

```ts
import { mount } from "@vue/test-utils";
import { describe, it, expect } from "vitest";
import Button from "../Button.vue";

describe("Button", () => {
  it("renders label and emits click", async () => {
    const wrapper = mount(Button, { slots: { default: "Save" } });
    expect(wrapper.text()).toContain("Save");
    await wrapper.trigger("click");
    expect(wrapper.emitted("click")).toBeTruthy();
  });
  it("does not emit when disabled", async () => {
    const wrapper = mount(Button, { props: { disabled: true } });
    await wrapper.trigger("click");
    expect(wrapper.emitted("click")).toBeFalsy();
  });
});
```

- [ ] **Step 2: Implementar Button**

Crear `src/components/ui/Button.vue` con `variant` (`primary|secondary|danger|ghost`), `size`, `loading`, `disabled`, slot de icono; estados de foco visibles (`focus-visible:ring`), soporte dark, `:disabled` real.

```vue
<script setup lang="ts">
import Spinner from "./Spinner.vue";
const props = withDefaults(defineProps<{
  variant?: "primary" | "secondary" | "danger" | "ghost";
  size?: "sm" | "md"; loading?: boolean; disabled?: boolean; type?: "button" | "submit";
}>(), { variant: "primary", size: "md", type: "button" });
const emit = defineEmits<{ click: [MouseEvent] }>();
const base = "inline-flex items-center justify-center gap-2 rounded-lg font-medium transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--ring)] disabled:opacity-50 disabled:cursor-not-allowed";
const variants: Record<string,string> = {
  primary: "bg-brand-600 text-white hover:bg-brand-700",
  secondary: "bg-transparent text-[var(--text)] border border-[var(--border)] hover:bg-black/5 dark:hover:bg-white/5",
  danger: "bg-red-600 text-white hover:bg-red-700",
  ghost: "bg-transparent text-[var(--muted)] hover:text-[var(--text)] hover:bg-black/5 dark:hover:bg-white/5",
};
const sizes: Record<string,string> = { sm: "h-8 px-3 text-sm", md: "h-10 px-4 text-sm" };
function onClick(e: MouseEvent){ if(!props.disabled && !props.loading) emit("click", e); }
</script>
<template>
  <button :type="type" :disabled="disabled || loading" :class="[base, variants[variant], sizes[size]]" @click="onClick">
    <Spinner v-if="loading" class="h-4 w-4" /><slot />
  </button>
</template>
```

- [ ] **Step 3: Implementar el resto de primitivas**

`Card` (superficie + borde + radius token), `Badge` (variantes semánticas), `StatusDot`, `Input`/`Select`/`Toggle`/`Checkbox` (con label asociado y `focus-visible:ring`, dark), `Spinner` (SVG accesible con `role="status"`), `EmptyState` (icono + título + descripción + slot de acción), `IconButton` (con `aria-label` requerido — resuelve U8). Mantener cada archivo enfocado.

- [ ] **Step 4: Tests + build**

Run: `npm test && npm run build`
Expected: tests de Button pasan; build limpio.

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat(ui): base component primitives (U4)"
```

---

### Task 3: Modal con focus-trap + Toast + Confirm/Prompt (U2, U3, U8)

**Files:**
- Create: `src/components/ui/Modal.vue`
- Create: `src/components/ui/toast/{useToast.ts,ToastHost.vue}`
- Create: `src/components/ui/dialog/{useDialog.ts,ConfirmDialog.vue,PromptDialog.vue}`
- Modify: `src/App.vue` (montar `ToastHost` y host de diálogos)
- Create: `src/components/ui/__tests__/Modal.test.ts`

- [ ] **Step 1: Test de Modal (Esc cierra, scrim presente)**

```ts
import { mount } from "@vue/test-utils";
import { describe, it, expect } from "vitest";
import Modal from "../Modal.vue";

describe("Modal", () => {
  it("emits close on Escape", async () => {
    const wrapper = mount(Modal, { props: { open: true, title: "T" } });
    await wrapper.get("[data-testid=modal-panel]").trigger("keydown", { key: "Escape" });
    expect(wrapper.emitted("close")).toBeTruthy();
  });
});
```

- [ ] **Step 2: Implementar Modal**

`Modal.vue` con: scrim `bg-black/50` (sintaxis v4 — resuelve U3), `role="dialog"` `aria-modal`, focus-trap (enfocar el panel al abrir, atrapar Tab), cierre con `Esc` y click en scrim, bloqueo de scroll del body, `<Teleport to="body">`, transición respetando `prefers-reduced-motion`. Panel con `data-testid="modal-panel"` y `tabindex="-1"`.

- [ ] **Step 3: Toast**

`useToast.ts` (store ligero con `push({type,message})` y auto-dismiss) + `ToastHost.vue` (lista de toasts en una esquina, `role="status"`/`aria-live="polite"`, botón cerrar). Variantes success/error/info/warning.

- [ ] **Step 4: Confirm/Prompt programáticos**

`useDialog.ts` que expone `confirm({title,message,danger?})→Promise<boolean>` y `prompt({title,label,placeholder?})→Promise<string|null>`, resueltos por un host. `ConfirmDialog.vue`/`PromptDialog.vue` construidos sobre `Modal`. Montar el host en `App.vue`.

- [ ] **Step 5: Montar hosts en App.vue**

En `App.vue`, añadir `<ToastHost />` y el host de diálogos al final del template.

- [ ] **Step 6: Tests + build**

Run: `npm test && npm run build`
Expected: pasan.

- [ ] **Step 7: Commit**

```bash
git add -A
git commit -m "feat(ui): accessible Modal + Toast + Confirm/Prompt dialogs (U2,U3,U8)"
```

---

### Task 4: Erradicar `alert/confirm/prompt` nativos (U2)

**Files:**
- Modify: `src/pages/{Printers,Tokens,Cors,Settings,Docs}.vue`

- [ ] **Step 1: Reemplazar llamadas**

Sustituir cada `alert(msg)` por `toast.push({type, message})`; cada `confirm(msg)` por `await confirm({...})`; el `prompt(...)` de "Test Origin" en `Cors.vue` por `await prompt({...})`. Importar `useToast`/`useDialog` en cada página.

- [ ] **Step 2: Confirmar que no quedan diálogos nativos**

Run: `grep -rn "\balert(\|\bconfirm(\|\bprompt(" src/`
Expected: sin coincidencias en código de app (salvo dentro de los componentes de diálogo propios, que no usan los nativos).

- [ ] **Step 3: Build + verificación visual**

Run: `npm run build` y prueba manual de crear/borrar token, borrar dominio, test origin.
Expected: todo usa los componentes nuevos.

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "refactor(ui): replace native alert/confirm/prompt with components (U2)"
```

---

### Task 5: Branding — logo, favicon, ventana (U6, U5)

**Files:**
- Create: `src/assets/logo.svg`, `public/favicon.svg`
- Modify: `index.html` (favicon), `src/components/Sidebar.vue` (logo), `src-tauri/tauri.conf.json` (tamaño/min de ventana)

- [ ] **Step 1: Assets de marca**

Añadir `logo.svg` y `favicon.svg` (placeholder profesional si no hay marca final). En `index.html` cambiar `href="/vite.svg"` → `href="/favicon.svg"`. En `Sidebar.vue` usar el logo en vez del `PrinterIcon` genérico.

- [ ] **Step 2: Ventana adecuada**

En `tauri.conf.json` `app.windows[0]`, fijar `"width": 1200, "height": 800, "minWidth": 1024, "minHeight": 700, "resizable": true` (resuelve U5).

- [ ] **Step 3: Build**

Run: `npm run build`
Expected: compila; favicon y logo correctos.

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "feat(ui): brand logo/favicon + proper window sizing (U6,U5)"
```

---

### Task 6: Rediseño de páginas sobre las primitivas (U1, U4)

**Files:**
- Modify: `src/pages/{Dashboard,Printers,Jobs,Tokens,Cors,Settings,Docs}.vue`
- Modify: `src/components/{Header,Sidebar}.vue`

- [ ] **Step 1: Layout, Header y Sidebar**

Migrar a tokens/primitivas: superficies con `var(--surface)`, navegación activa con color de marca, toggle de tema en Header, indicadores de estado por evento (Fase 1C). Sidebar con logo y versión (`__APP_VERSION__`).

- [ ] **Step 2: Migrar cada página a `Card`/`Table`/`Badge`/`Button`/`EmptyState`**

Recorrer Dashboard, Printers, Jobs, Tokens, Cors, Settings, Docs reemplazando `bg-white rounded-lg shadow`/`.card`/`.btn-*` y tablas/markup ad-hoc por los componentes. Unificar estados loading (`Spinner`), vacío (`EmptyState`) y error (banner consistente). Eliminar métricas duplicadas del Dashboard (U11). Construir `Table` con orden/paginación para Jobs.

- [ ] **Step 3: Verificación visual por página**

Run: `npm run tauri dev` y revisar cada ruta en claro y oscuro.
Expected: consistencia visual, sin restos de estilos viejos.

- [ ] **Step 4: Commit (uno por página o agrupado)**

```bash
git add -A
git commit -m "feat(ui): redesign pages on shared component system (U1,U4)"
```

---

### Task 7: Onboarding / first-run (consume backend de Fase 1C)

**Files:**
- Create: `src/pages/Setup.vue`
- Modify: `src/main.ts` (ruta `/setup`), `src/App.vue` (redirigir a setup si `get_first_run_status`)

- [ ] **Step 1: Pantalla de setup**

`Setup.vue`: detecta first-run, botón "Generar token de administrador" → `invoke("complete_first_run")`, muestra el token **una sola vez** (con copiar), guía para registrar el primer origen CORS, y un "imprimir página de prueba". Usa Modal/Toast/Button.

- [ ] **Step 2: Guard de ruta**

En `App.vue`/router, si `get_first_run_status` es true, redirigir a `/setup` antes de mostrar el resto.

- [ ] **Step 3: Build + verificación**

Run: `npm run tauri dev` con DB nueva.
Expected: arranca en Setup, genera token, y tras completar entra a la app.

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "feat(ui): first-run setup/onboarding flow"
```

---

### Task 8: Auditoría de accesibilidad AA (U8)

**Files:**
- (ajustes transversales)

- [ ] **Step 1: Revisión**

Verificar: foco visible en todo control; `Esc`/focus-trap en modales; `aria-label` en botones solo-icono; contraste AA en claro y oscuro (usar un verificador); estados no solo por color; navegación por teclado completa; `prefers-reduced-motion` respetado.

- [ ] **Step 2: Corregir hallazgos** y revalidar.

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "a11y: WCAG AA pass across redesigned UI (U8)"
```

---

## Self-review (cobertura)

| Requisito spec §6 | Tarea |
|---|---|
| Tokens + dark mode (U1,U7,B1) | 1 |
| Librería de componentes (U4) | 2,3 |
| Modal v4 correcto (U3) | 3 |
| Erradicar alert/confirm/prompt (U2) | 4 |
| Branding + ventana (U6,U5) | 5 |
| Rediseño de páginas (U1,U4,U11) | 6 |
| Onboarding/first-run | 7 |
| Accesibilidad AA (U8) | 8 |
