<script setup lang="ts">
import { useRoute, useRouter } from "vue-router";
import {
  HomeIcon,
  PrinterIcon,
  QueueListIcon,
  KeyIcon,
  GlobeAltIcon,
  ShieldCheckIcon,
  DocumentTextIcon,
  CogIcon,
  XMarkIcon,
} from "@heroicons/vue/24/outline";
import logoUrl from "../assets/logo.svg";
import Badge from "./ui/Badge.vue";
import IconButton from "./ui/IconButton.vue";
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
  { name: "Audit", path: "/audit", icon: "ShieldCheckIcon" },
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
    ShieldCheckIcon,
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
    <div class="fixed inset-0 bg-black/60"></div>
  </div>

  <!-- Sidebar -->
  <div
    :class="[
      'fixed inset-y-0 left-0 z-50 flex w-64 transform flex-col border-r border-[var(--border)] bg-[var(--sidebar)] text-[var(--sidebar-text)] shadow-[var(--shadow-panel)] transition-transform duration-300 ease-in-out lg:static lg:inset-0 lg:translate-x-0',
      open ? 'translate-x-0' : '-translate-x-full',
    ]"
  >
    <!-- Sidebar header -->
    <div class="flex h-16 items-center justify-between border-b border-white/10 px-5">
      <div class="flex min-w-0 items-center">
        <img :src="logoUrl" alt="" class="h-8 w-8" />
        <span class="ml-2 truncate text-base font-semibold tracking-tight">
          Print My Bridge
        </span>
      </div>
      <IconButton class="lg:hidden" label="Close navigation" variant="ghost" size="sm" @click="$emit('toggle')">
        <XMarkIcon class="h-5 w-5" aria-hidden="true" />
      </IconButton>
    </div>

    <!-- Navigation -->
    <nav class="mt-5 flex-1 px-3" aria-label="Primary navigation">
      <div class="space-y-1">
        <button
          v-for="item in navigationItems"
          :key="item.name"
          :aria-current="isActiveRoute(item.path) ? 'page' : undefined"
          :class="[
            'group flex w-full items-center rounded-[var(--radius-control)] px-3 py-2.5 text-sm font-medium transition-colors duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-brand-300',
            isActiveRoute(item.path)
              ? 'bg-brand-400/15 text-white'
              : 'text-white/70 hover:bg-[rgb(255_255_255_/_0.1)] hover:text-white',
          ]"
          @click="navigateTo(item.path)"
        >
          <component
            :is="getIconComponent(item.icon)"
            :class="[
              'mr-3 h-5 w-5 flex-shrink-0',
              isActiveRoute(item.path)
                ? 'text-brand-300'
                : 'text-white/45 group-hover:text-white/75',
            ]"
            aria-hidden="true"
          />
          {{ item.name }}
          <Badge v-if="item.badge" tone="brand" class="ml-auto">
            {{ item.badge }}
          </Badge>
        </button>
      </div>
    </nav>

    <!-- Footer -->
    <div class="border-t border-white/10 p-4">
      <div class="text-center text-xs text-white/55">
        <p>Print My Bridge v{{ version }}</p>
        <p class="mt-1">Local print bridge</p>
      </div>
    </div>
  </div>
</template>
