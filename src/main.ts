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
import Docs from "./pages/Docs.vue";
import Settings from "./pages/Settings.vue";
import { initializeTheme } from "./composables/useTheme";

initializeTheme();

// Router configuration
const routes = [
  { path: "/", name: "Dashboard", component: Dashboard },
  { path: "/printers", name: "Printers", component: Printers },
  { path: "/jobs", name: "Jobs", component: Jobs },
  { path: "/tokens", name: "Tokens", component: Tokens },
  { path: "/cors", name: "Cors", component: Cors },
  { path: "/docs", name: "Docs", component: Docs },
  { path: "/settings", name: "Settings", component: Settings },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

// Pinia store configuration
const pinia = createPinia();

// Create and mount app
const app = createApp(App);
app.use(router);
app.use(pinia);
app.mount("#app");
