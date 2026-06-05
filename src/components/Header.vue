<script setup lang="ts">
import { computed } from "vue";
import { useRoute } from "vue-router";
import {
  Bars3Icon,
  BellIcon,
  CircleStackIcon,
} from "@heroicons/vue/24/outline";
import { useSystemStore } from "../stores/system";
import { useJobStore } from "../stores/jobs";

defineEmits<{
  toggleSidebar: [];
}>();

const route = useRoute();
const systemStore = useSystemStore();
const jobStore = useJobStore();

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
</script>

<template>
  <header class="bg-white shadow-sm border-b border-gray-200">
    <div class="flex items-center justify-between h-16 px-6">
      <!-- Left side -->
      <div class="flex items-center">
        <!-- Mobile menu button -->
        <button
          class="lg:hidden p-2 rounded-md text-gray-400 hover:text-gray-500 hover:bg-gray-100"
          @click="$emit('toggleSidebar')"
        >
          <Bars3Icon class="h-6 w-6" />
        </button>
        
        <!-- Page title -->
        <h1 class="ml-4 lg:ml-0 text-2xl font-semibold text-gray-900">
          {{ pageTitle }}
        </h1>
      </div>

      <!-- Right side -->
      <div class="flex items-center space-x-4">
        <!-- Server status -->
        <div class="flex items-center space-x-2">
          <div
            :class="[
              'h-2 w-2 rounded-full',
              serverStatus === 'online' ? 'bg-green-400' : 'bg-red-400',
            ]"
          ></div>
          <span class="text-sm text-gray-600">
            Server {{ serverStatus }}
          </span>
        </div>

        <!-- Active jobs indicator -->
        <div
          v-if="activePrintJobs > 0"
          class="flex items-center space-x-2 px-3 py-1 bg-blue-50 rounded-full"
        >
          <CircleStackIcon class="h-4 w-4 text-blue-600" />
          <span class="text-sm font-medium text-blue-600">
            {{ activePrintJobs }} active job{{ activePrintJobs !== 1 ? 's' : '' }}
          </span>
        </div>

        <!-- Notifications -->
        <button class="p-2 rounded-md text-gray-400 hover:text-gray-500 hover:bg-gray-100 relative">
          <BellIcon class="h-6 w-6" />
          <!-- Notification badge -->
          <span
            v-if="activePrintJobs > 0"
            class="absolute -top-1 -right-1 h-4 w-4 bg-red-500 text-white text-xs rounded-full flex items-center justify-center"
          >
            {{ activePrintJobs > 9 ? '9+' : activePrintJobs }}
          </span>
        </button>

        <!-- System info -->
        <div class="hidden md:flex items-center space-x-4 text-sm text-gray-600">
          <div class="flex items-center space-x-1">
            <span>Port:</span>
            <span class="font-medium">{{ systemStore.settings.serverPort }}</span>
          </div>
          <div class="flex items-center space-x-1">
            <span>Connections:</span>
            <span class="font-medium">{{ systemStore.status.activeConnections }}</span>
          </div>
        </div>
      </div>
    </div>
  </header>
</template>
