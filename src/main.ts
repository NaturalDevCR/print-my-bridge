import { createApp } from "vue";
import { createRouter, createWebHistory } from "vue-router";
import { createPinia } from "pinia";
import App from "./App.vue";
import "./style.css";

// Import pages
import Dashboard from "./pages/Dashboard.vue";
import Printers from "./pages/Printers.vue";
import Jobs from "./pages/Jobs.vue";
import Tokens from "./pages/Tokens.vue";
import Cors from "./pages/Cors.vue";
import Audit from "./pages/Audit.vue";
import Docs from "./pages/Docs.vue";
import Settings from "./pages/Settings.vue";
import Setup from "./pages/Setup.vue";
import { initializeTheme } from "./composables/useTheme";
import { invoke } from "@tauri-apps/api/core";

initializeTheme();

// Router configuration
const routes = [
  { path: "/", name: "Dashboard", component: Dashboard },
  { path: "/printers", name: "Printers", component: Printers },
  { path: "/jobs", name: "Jobs", component: Jobs },
  { path: "/tokens", name: "Tokens", component: Tokens },
  { path: "/cors", name: "Cors", component: Cors },
  { path: "/audit", name: "Audit", component: Audit },
  { path: "/docs", name: "Docs", component: Docs },
  { path: "/settings", name: "Settings", component: Settings },
  { path: "/setup", name: "Setup", component: Setup },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

router.beforeEach(async (to) => {
  if (to.path === "/setup") return true;

  try {
    const isFirstRun = await invoke<boolean>("get_first_run_status");
    if (isFirstRun) return "/setup";
  } catch (error) {
    console.warn("First-run route guard unavailable outside Tauri:", error);
  }

  return true;
});

// Pinia store configuration
const pinia = createPinia();

// Create and mount app
const app = createApp(App);
app.use(router);
app.use(pinia);
app.mount("#app");
