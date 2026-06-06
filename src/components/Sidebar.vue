<script setup lang="ts">
import { useRoute, useRouter } from "vue-router";
import {
  HomeIcon,
  PrinterIcon,
  QueueListIcon,
  KeyIcon,
  GlobeAltIcon,
  DocumentTextIcon,
  CogIcon,
  XMarkIcon,
} from "@heroicons/vue/24/outline";
import logoUrl from "../assets/logo.svg";
import type { NavigationItem } from "../types";

interface Props {
  open: boolean;
}

defineProps<Props>();
defineEmits<{
  toggle: [];
}>();

const route = useRoute();
const router = useRouter();
const version = __APP_VERSION__;

/**
 * Navigation items configuration
 */
const navigationItems: NavigationItem[] = [
  { name: "Dashboard", path: "/", icon: "HomeIcon" },
  { name: "Printers", path: "/printers", icon: "PrinterIcon" },
  { name: "Jobs", path: "/jobs", icon: "QueueListIcon" },
  { name: "Tokens", path: "/tokens", icon: "KeyIcon" },
  { name: "CORS", path: "/cors", icon: "GlobeAltIcon" },
  { name: "API Docs", path: "/docs", icon: "DocumentTextIcon" },
  { name: "Settings", path: "/settings", icon: "CogIcon" },
];

/**
 * Get the appropriate icon component for each navigation item
 */
function getIconComponent(iconName: string) {
  const icons = {
    HomeIcon,
    PrinterIcon,
    QueueListIcon,
    KeyIcon,
    GlobeAltIcon,
    DocumentTextIcon,
    CogIcon,
  };
  return icons[iconName as keyof typeof icons];
}

/**
 * Check if the current route is active
 */
function isActiveRoute(path: string): boolean {
  return route.path === path;
}

/**
 * Navigate to a specific route
 */
function navigateTo(path: string) {
  router.push(path);
}
</script>

<template>
  <!-- Mobile sidebar overlay -->
  <div
    v-if="open"
    class="fixed inset-0 z-40 lg:hidden"
    @click="$emit('toggle')"
  >
    <div class="fixed inset-0 bg-gray-600/75"></div>
  </div>

  <!-- Sidebar -->
  <div
    :class="[
      'fixed inset-y-0 left-0 z-50 w-64 bg-white shadow-lg transform transition-transform duration-300 ease-in-out lg:translate-x-0 lg:static lg:inset-0',
      open ? 'translate-x-0' : '-translate-x-full',
    ]"
  >
    <!-- Sidebar header -->
    <div class="flex items-center justify-between h-16 px-6 border-b border-gray-200">
      <div class="flex items-center">
        <img :src="logoUrl" alt="" class="h-8 w-8" />
        <span class="ml-2 text-xl font-semibold text-gray-900">
          Print My Bridge
        </span>
      </div>
      <button
        class="lg:hidden p-1 rounded-md text-gray-400 hover:text-gray-500 hover:bg-gray-100"
        @click="$emit('toggle')"
      >
        <XMarkIcon class="h-6 w-6" />
      </button>
    </div>

    <!-- Navigation -->
    <nav class="mt-6 px-3">
      <div class="space-y-1">
        <button
          v-for="item in navigationItems"
          :key="item.name"
          :class="[
            'group flex items-center w-full px-3 py-2 text-sm font-medium rounded-lg transition-colors duration-200',
            isActiveRoute(item.path)
              ? 'bg-blue-50 text-blue-700 border-r-2 border-blue-600'
              : 'text-gray-700 hover:bg-gray-50 hover:text-gray-900',
          ]"
          @click="navigateTo(item.path)"
        >
          <component
            :is="getIconComponent(item.icon)"
            :class="[
              'mr-3 h-5 w-5 flex-shrink-0',
              isActiveRoute(item.path)
                ? 'text-blue-600'
                : 'text-gray-400 group-hover:text-gray-500',
            ]"
          />
          {{ item.name }}
          <span
            v-if="item.badge"
            class="ml-auto inline-block py-0.5 px-2 text-xs font-medium rounded-full bg-blue-100 text-blue-800"
          >
            {{ item.badge }}
          </span>
        </button>
      </div>
    </nav>

    <!-- Footer -->
    <div class="absolute bottom-0 left-0 right-0 p-4 border-t border-gray-200">
      <div class="text-xs text-gray-500 text-center">
        <p>Print My Bridge v{{ version }}</p>
        <p class="mt-1">Cross-platform printing solution</p>
      </div>
    </div>
  </div>
</template>
