<script setup lang="ts">
import { computed } from "vue";
import { useRoute } from "vue-router";
import {
  Bars3Icon,
  BellIcon,
  CircleStackIcon,
  ComputerDesktopIcon,
  MoonIcon,
  SunIcon,
} from "@heroicons/vue/24/outline";
import { useTheme, type ThemePreference } from "../composables/useTheme";
import { useSystemStore } from "../stores/system";
import { useJobStore } from "../stores/jobs";
import Badge from "./ui/Badge.vue";
import IconButton from "./ui/IconButton.vue";
import StatusDot from "./ui/StatusDot.vue";

defineEmits<{
  toggleSidebar: [];
}>();

const route = useRoute();
const systemStore = useSystemStore();
const jobStore = useJobStore();
const { themePreference, resolvedTheme, setThemePreference } = useTheme();

/**
 * Get the current page title based on the route
 */
const pageTitle = computed(() => {
  const titles: Record<string, string> = {
    "/": "Dashboard",
    "/printers": "Printer Management",
    "/jobs": "Print Jobs",
    "/tokens": "API Tokens",
    "/cors": "CORS Configuration",
    "/audit": "Audit Log",
    "/docs": "API Documentation",
    "/settings": "Settings",
  };
  return titles[route.path] || "Print My Bridge";
});

/**
 * Get server status indicator
 */
const serverStatus = computed(() => {
  return systemStore.status.serverRunning ? "online" : "offline";
});

/**
 * Get active print jobs count
 */
const activePrintJobs = computed(() => {
  return jobStore.jobs.filter(job => 
    job.status === 'pending' || job.status === 'printing'
  ).length;
});

const themeOrder: ThemePreference[] = ["system", "light", "dark"];
const themeLabel = computed(() => {
  if (themePreference.value === "system") return `System theme (${resolvedTheme.value})`;
  return `${themePreference.value} theme`;
});
const ThemeIcon = computed(() => {
  if (themePreference.value === "system") return ComputerDesktopIcon;
  return resolvedTheme.value === "dark" ? MoonIcon : SunIcon;
});

function cycleTheme(): void {
  const currentIndex = themeOrder.indexOf(themePreference.value);
  setThemePreference(themeOrder[(currentIndex + 1) % themeOrder.length]);
}
</script>

<template>
  <header class="border-b border-[var(--border)] bg-[var(--surface)]">
    <div class="flex h-16 items-center justify-between gap-4 px-4 sm:px-6">
      <!-- Left side -->
      <div class="flex min-w-0 items-center gap-3">
        <!-- Mobile menu button -->
        <IconButton class="lg:hidden" label="Open navigation" variant="ghost" @click="$emit('toggleSidebar')">
          <Bars3Icon class="h-5 w-5" aria-hidden="true" />
        </IconButton>
        
        <!-- Page title -->
        <h1 class="truncate text-lg font-semibold text-[var(--text-strong)] sm:text-xl">
          {{ pageTitle }}
        </h1>
      </div>

      <!-- Right side -->
      <div class="flex items-center gap-3">
        <!-- Server status -->
        <StatusDot
          :tone="serverStatus === 'online' ? 'success' : 'danger'"
          class="hidden text-sm text-[var(--muted)] sm:inline-flex"
        >
          <span class="capitalize">
            Server {{ serverStatus }}
          </span>
        </StatusDot>

        <!-- Active jobs indicator -->
        <Badge v-if="activePrintJobs > 0" tone="brand" class="hidden gap-1.5 sm:inline-flex">
          <CircleStackIcon class="h-4 w-4" aria-hidden="true" />
          <span>
            {{ activePrintJobs }} active job{{ activePrintJobs !== 1 ? 's' : '' }}
          </span>
        </Badge>

        <IconButton :label="`Switch theme. Current: ${themeLabel}`" variant="ghost" @click="cycleTheme">
          <component :is="ThemeIcon" class="h-5 w-5" aria-hidden="true" />
        </IconButton>

        <!-- Notifications -->
        <IconButton label="Notifications" variant="ghost" class="relative">
          <BellIcon class="h-5 w-5" aria-hidden="true" />
          <!-- Notification badge -->
          <span
            v-if="activePrintJobs > 0"
            class="absolute -right-1 -top-1 flex h-4 w-4 items-center justify-center rounded-full bg-red-500 text-[10px] font-bold text-white"
          >
            {{ activePrintJobs > 9 ? '9+' : activePrintJobs }}
          </span>
        </IconButton>

        <!-- System info -->
        <div class="hidden items-center gap-4 text-sm text-[var(--muted)] xl:flex">
          <div class="flex items-center gap-1">
            <span>Port:</span>
            <span class="font-medium text-[var(--text)]">{{ systemStore.settings.serverPort }}</span>
          </div>
          <div class="flex items-center gap-1">
            <span>Connections:</span>
            <span class="font-medium text-[var(--text)]">{{ systemStore.status.activeConnections }}</span>
          </div>
        </div>
      </div>
    </div>
  </header>
</template>
