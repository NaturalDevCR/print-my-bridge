<script setup lang="ts">
import { RouterView } from "vue-router";
import { computed, ref, onMounted, onUnmounted } from "vue";
import { useRoute } from "vue-router";
import { useSystemStore } from "./stores/system";
import { useJobStore } from "./stores/jobs";
import { usePrinterStore } from "./stores/printers";
import { ExclamationTriangleIcon, XMarkIcon } from "@heroicons/vue/24/outline";
import Sidebar from "./components/Sidebar.vue";
import Header from "./components/Header.vue";
import IconButton from "./components/ui/IconButton.vue";
import Spinner from "./components/ui/Spinner.vue";
import DialogHost from "./components/ui/dialog/DialogHost.vue";
import ToastHost from "./components/ui/toast/ToastHost.vue";
import { useToast } from "./components/ui/toast/useToast";
const systemStore = useSystemStore();
const jobStore = useJobStore();
const printerStore = usePrinterStore();
const route = useRoute();
const toast = useToast();

const sidebarOpen = ref(false);
const isSetupRoute = computed(() => route.path === "/setup");

/**
 * Initialize the application on mount
 */
onMounted(async () => {
  try {
    await systemStore.initializeSystem();
    await Promise.all([
      jobStore.startJobMonitoring(),
      printerStore.startPrinterMonitoring(),
    ]);

    if (systemStore.settings.checkForUpdates) {
      systemStore
        .checkForAppUpdates()
        .then((updateResult) => {
          if (updateResult.available) {
            toast.info(
              `Version ${updateResult.version} is available.`,
              "Update available",
            );
          } else if (!updateResult.configured) {
            console.info("Updater is not configured:", updateResult.message);
          }
        })
        .catch((updateError) => {
          console.warn("Update check failed:", updateError);
        });
    }
  } catch (error) {
    console.error('System initialization failed; UI will still render:', error);
  }
});

onUnmounted(() => {
  systemStore.stopStatusMonitoring();
  jobStore.stopJobMonitoring();
  printerStore.stopPrinterMonitoring();
});

/**
 * Toggle sidebar visibility
 */
function toggleSidebar() {
  sidebarOpen.value = !sidebarOpen.value;
}
</script>

<template>
  <div class="flex h-screen bg-[var(--bg)] text-[var(--text)]">
    <!-- Loading State -->
    <div
      v-if="systemStore.loading && !systemStore.initialized"
      class="fixed inset-0 z-50 flex items-center justify-center bg-[var(--bg)]"
    >
      <div class="grid place-items-center gap-4 text-center">
        <Spinner class="h-12 w-12" label="Initializing Print My Bridge" />
        <p class="text-sm font-medium text-[var(--muted)]">Initializing Print My Bridge...</p>
      </div>
    </div>
    
    <!-- Main App UI -->
    <main v-else-if="isSetupRoute" class="min-h-screen w-full overflow-y-auto bg-[var(--bg)]">
      <router-view />
    </main>

    <div v-else class="flex h-screen w-full bg-[var(--bg)]">
      <!-- Sidebar -->
      <Sidebar :open="sidebarOpen" @toggle="toggleSidebar" />
      
      <!-- Main Content -->
      <div class="flex-1 flex flex-col overflow-hidden">
        <!-- Header -->
        <Header @toggle-sidebar="toggleSidebar" />
        
        <!-- Page Content -->
        <main class="flex-1 overflow-x-hidden overflow-y-auto bg-[var(--bg)] px-4 py-5 sm:px-6">
          <div class="mx-auto w-full max-w-[1500px]">
            <!-- Initialization Error Alert -->
            <div
              v-if="systemStore.error"
              class="mb-5 rounded-[var(--radius-card)] border border-amber-500/25 bg-amber-500/10 p-4 text-amber-900 dark:text-amber-200"
            >
              <div class="flex items-start gap-3">
                <ExclamationTriangleIcon class="mt-0.5 h-5 w-5 flex-none" aria-hidden="true" />
                <div class="min-w-0 flex-1">
                  <p class="text-sm font-semibold">
                    System initialization warning
                  </p>
                  <p class="mt-1 text-sm">
                    {{ systemStore.error }}
                  </p>
                </div>
                <IconButton label="Dismiss initialization warning" variant="ghost" size="sm" @click="systemStore.error = null">
                  <XMarkIcon class="h-4 w-4" aria-hidden="true" />
                </IconButton>
              </div>
            </div>
            
            <router-view />
          </div>
        </main>
      </div>
    </div>

    <ToastHost />
    <DialogHost />
  </div>
</template>

<style scoped>
/* Component-specific styles only - global styles handled by Tailwind CSS */
</style>
