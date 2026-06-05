<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  PrinterIcon,
  KeyIcon,
  CircleStackIcon,
  ClockIcon,
  CheckCircleIcon,
  XCircleIcon,
  ExclamationTriangleIcon,
  PlayIcon,
  ArrowPathIcon,
  XMarkIcon,
} from "@heroicons/vue/24/outline";
import { useSystemStore } from "../stores/system";
import { usePrinterStore } from "../stores/printers";
import { useTokenStore } from "../stores/tokens";
import { useJobStore } from "../stores/jobs";

const systemStore = useSystemStore();
const printerStore = usePrinterStore();
const tokenStore = useTokenStore();
const jobStore = useJobStore();

const refreshing = ref(false);

/**
 * Dashboard statistics computed properties
 */
const stats = computed(() => ({
  server: {
    status: systemStore.isServerRunning ? 'online' : 'offline',
    port: systemStore.status.serverPort,
    connections: systemStore.status.activeConnections,
    uptime: systemStore.status.uptime,
  },
  printers: {
    total: printerStore.printerCount,
    online: printerStore.onlinePrinterCount,
    default: printerStore.defaultPrinter?.name || 'None',
  },
  tokens: {
    total: tokenStore.tokenCount,
    active: tokenStore.activeTokenCount,
    expired: tokenStore.expiredTokens.length,
  },
  jobs: {
    total: jobStore.jobStats.total,
    active: jobStore.jobStats.active,
    completed: jobStore.jobStats.completed,
    failed: jobStore.jobStats.failed,
  },
}));

/**
 * Format uptime in human readable format
 */
function formatUptime(seconds: number): string {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = seconds % 60;
  
  if (hours > 0) {
    return `${hours}h ${minutes}m`;
  } else if (minutes > 0) {
    return `${minutes}m ${secs}s`;
  } else {
    return `${secs}s`;
  }
}

/**
 * Refresh all dashboard data
 */
async function refreshDashboard(): Promise<void> {
  refreshing.value = true;
  
  try {
    await Promise.all([
      systemStore.updateStatus(),
      printerStore.refreshPrinters(),
      tokenStore.loadTokens(),
      jobStore.loadJobs(),
    ]);
  } catch (error) {
    console.error('Failed to refresh dashboard:', error);
  } finally {
    refreshing.value = false;
  }
}

/**
 * Start the HTTP server
 */
async function startServer(): Promise<void> {
  try {
    await systemStore.startServer();
    await refreshDashboard();
  } catch (error) {
    console.error('Failed to start server:', error);
    // Error is already set in the store, no need for alert
  }
}

/**
 * Stop the HTTP server
 */
async function stopServer(): Promise<void> {
  try {
    await systemStore.stopServer();
    await refreshDashboard();
  } catch (error) {
    console.error('Failed to stop server:', error);
    // Error is already set in the store, no need for alert
  }
}

/**
 * Restart the HTTP server
 */
async function restartServer(): Promise<void> {
  try {
    await systemStore.restartServer();
    await refreshDashboard();
  } catch (error) {
    console.error('Failed to restart server:', error);
    // Error is already set in the store, no need for alert
  }
}



/**
 * Initialize dashboard on mount
 */
onMounted(async () => {
  await refreshDashboard();
});
</script>

<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold text-gray-900">Dashboard</h1>
        <p class="text-gray-600">System overview and status monitoring</p>
      </div>
      <div class="flex items-center space-x-3">
        <!-- Server Controls -->
        <div class="flex items-center space-x-2 bg-white rounded-lg shadow px-4 py-2 border">
          <div class="flex items-center space-x-2">
            <div
              :class="[
                'h-2 w-2 rounded-full',
                stats.server.status === 'online' ? 'bg-green-400' : 'bg-red-400'
              ]"
            ></div>
            <span class="text-sm font-medium text-gray-700">
              Server {{ stats.server.status === 'online' ? 'Online' : 'Offline' }}
            </span>
          </div>
          
          <div class="h-4 w-px bg-gray-300"></div>
          
          <!-- Server Control Buttons -->
          <div class="flex items-center space-x-2">
            <!-- Start Server Button (when offline) -->
            <button
              v-if="!systemStore.isServerRunning"
              :disabled="systemStore.loading"
              @click="startServer"
              class="inline-flex items-center px-3 py-1.5 border border-transparent text-xs font-medium rounded-md text-white bg-green-600 hover:bg-green-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-green-500 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
            >
              <PlayIcon v-if="!systemStore.loading" class="h-3 w-3 mr-1" />
              <ArrowPathIcon v-else class="h-3 w-3 mr-1 animate-spin" />
              {{ systemStore.loading ? 'Starting...' : 'Start' }}
            </button>
            
            <!-- Stop and Restart Buttons (when online) -->
            <template v-else>
              <button
                :disabled="systemStore.loading"
                @click="restartServer"
                class="inline-flex items-center px-3 py-1.5 border border-transparent text-xs font-medium rounded-md text-white bg-blue-600 hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-blue-500 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              >
                <ArrowPathIcon :class="['h-3 w-3 mr-1', systemStore.loading ? 'animate-spin' : '']" />
                {{ systemStore.loading ? 'Restarting...' : 'Restart' }}
              </button>
              
              <button
                :disabled="systemStore.loading"
                @click="stopServer"
                class="inline-flex items-center px-3 py-1.5 border border-transparent text-xs font-medium rounded-md text-white bg-red-600 hover:bg-red-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-red-500 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              >
                <XMarkIcon v-if="!systemStore.loading" class="h-3 w-3 mr-1" />
                <ArrowPathIcon v-else class="h-3 w-3 mr-1 animate-spin" />
                {{ systemStore.loading ? 'Stopping...' : 'Stop' }}
              </button>
            </template>
          </div>
        </div>
        
        <!-- Error Display -->
        <div v-if="systemStore.error" class="bg-white rounded-lg shadow px-4 py-2 border border-red-200 bg-red-50">
          <div class="flex items-center">
            <ExclamationTriangleIcon class="h-4 w-4 text-red-400 mr-2" />
            <p class="text-sm text-red-800">{{ systemStore.error }}</p>
            <button 
              @click="systemStore.clearError()"
              class="ml-auto text-red-400 hover:text-red-600"
            >
              <XMarkIcon class="h-3 w-3" />
            </button>
          </div>
        </div>
        

        
        <button
          :disabled="refreshing"
          class="btn-primary flex items-center space-x-2"
          @click="refreshDashboard"
        >
          <svg
            :class="['h-4 w-4', refreshing ? 'animate-spin' : '']"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2"
              d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"
            />
          </svg>
          <span>{{ refreshing ? 'Refreshing...' : 'Refresh' }}</span>
        </button>
      </div>
    </div>

    <!-- Status Cards -->
    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
      <!-- Server Status -->
      <div class="card">
        <div class="flex items-center">
          <div class="flex-shrink-0">
            <div
              :class="[
                'h-8 w-8 rounded-full flex items-center justify-center',
                stats.server.status === 'online'
                  ? 'bg-green-100 text-green-600'
                  : 'bg-red-100 text-red-600',
              ]"
            >
              <CircleStackIcon class="h-5 w-5" />
            </div>
          </div>
          <div class="ml-4">
            <p class="text-sm font-medium text-gray-600">Server Status</p>
            <p class="text-2xl font-bold text-gray-900">
              {{ stats.server.status === 'online' ? 'Online' : 'Offline' }}
            </p>
            <p class="text-xs text-gray-500">
              Port {{ stats.server.port }} • {{ stats.server.connections }} connections
            </p>
          </div>
        </div>
      </div>

      <!-- Printers -->
      <div class="card">
        <div class="flex items-center">
          <div class="flex-shrink-0">
            <div class="h-8 w-8 bg-blue-100 rounded-full flex items-center justify-center">
              <PrinterIcon class="h-5 w-5 text-blue-600" />
            </div>
          </div>
          <div class="ml-4">
            <p class="text-sm font-medium text-gray-600">Printers</p>
            <p class="text-2xl font-bold text-gray-900">{{ stats.printers.online }}/{{ stats.printers.total }}</p>
            <p class="text-xs text-gray-500">{{ stats.printers.online }} online</p>
          </div>
        </div>
      </div>

      <!-- API Tokens -->
      <div class="card">
        <div class="flex items-center">
          <div class="flex-shrink-0">
            <div class="h-8 w-8 bg-purple-100 rounded-full flex items-center justify-center">
              <KeyIcon class="h-5 w-5 text-purple-600" />
            </div>
          </div>
          <div class="ml-4">
            <p class="text-sm font-medium text-gray-600">API Tokens</p>
            <p class="text-2xl font-bold text-gray-900">{{ stats.tokens.active }}</p>
            <p class="text-xs text-gray-500">
              {{ stats.tokens.expired }} expired
            </p>
          </div>
        </div>
      </div>

      <!-- Print Jobs -->
      <div class="card">
        <div class="flex items-center">
          <div class="flex-shrink-0">
            <div class="h-8 w-8 bg-yellow-100 rounded-full flex items-center justify-center">
              <ClockIcon class="h-5 w-5 text-yellow-600" />
            </div>
          </div>
          <div class="ml-4">
            <p class="text-sm font-medium text-gray-600">Print Jobs</p>
            <p class="text-2xl font-bold text-gray-900">{{ stats.jobs.active }}</p>
            <p class="text-xs text-gray-500">{{ stats.jobs.active }} active</p>
          </div>
        </div>
      </div>
    </div>

    <!-- Main Content Grid -->
    <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
      <!-- Recent Print Jobs -->
      <div class="card">
        <div class="flex items-center justify-between mb-4">
          <h3 class="text-lg font-medium text-gray-900">Recent Print Jobs</h3>
          <router-link
            to="/jobs"
            class="text-sm text-blue-600 hover:text-blue-700"
          >
            View all
          </router-link>
        </div>
        
        <div v-if="jobStore.recentJobs.length === 0" class="text-center py-8">
          <CircleStackIcon class="mx-auto h-12 w-12 text-gray-400" />
          <p class="mt-2 text-sm text-gray-500">No print jobs yet</p>
        </div>
        
        <div v-else class="space-y-3">
          <div
            v-for="job in jobStore.recentJobs.slice(0, 5)"
            :key="job.id"
            class="flex items-center justify-between p-3 bg-gray-50 rounded-lg"
          >
            <div class="flex items-center space-x-3">
              <div
                :class="[
                  'h-2 w-2 rounded-full',
                  job.status === 'completed'
                    ? 'bg-green-400'
                    : job.status === 'failed'
                    ? 'bg-red-400'
                    : job.status === 'printing'
                    ? 'bg-blue-400'
                    : 'bg-yellow-400',
                ]"
              ></div>
              <div>
                <p class="text-sm font-medium text-gray-900">
                  {{ job.documentType.toUpperCase() }} Document
                </p>
                <p class="text-xs text-gray-500">
                  {{ new Date(job.createdAt).toLocaleString() }}
                </p>
              </div>
            </div>
            <span
              :class="[
                'inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium',
                job.status === 'completed'
                  ? 'bg-green-100 text-green-800'
                  : job.status === 'failed'
                  ? 'bg-red-100 text-red-800'
                  : job.status === 'printing'
                  ? 'bg-blue-100 text-blue-800'
                  : job.status === 'cancelled'
                  ? 'bg-gray-100 text-gray-800'
                  : 'bg-yellow-100 text-yellow-800',
              ]"
            >
              {{ job.status }}
            </span>
          </div>
        </div>
      </div>

      <!-- System Information -->
      <div class="card">
        <h3 class="text-lg font-medium text-gray-900 mb-4">System Information</h3>
        
        <div class="space-y-4">
          <!-- Server Uptime -->
          <div class="flex items-center justify-between">
            <div class="flex items-center space-x-2">
              <ClockIcon class="h-5 w-5 text-gray-400" />
              <span class="text-sm text-gray-600">Uptime</span>
            </div>
            <span class="text-sm font-medium text-gray-900">
              {{ formatUptime(stats.server.uptime) }}
            </span>
          </div>

          <!-- Default Printer -->
          <div class="flex items-center justify-between">
            <div class="flex items-center space-x-2">
              <PrinterIcon class="h-5 w-5 text-gray-400" />
              <span class="text-sm text-gray-600">Default Printer</span>
            </div>
            <span class="text-sm font-medium text-gray-900">
              {{ stats.printers.default }}
            </span>
          </div>

          <!-- Job Statistics -->
          <div class="border-t pt-4">
            <h4 class="text-sm font-medium text-gray-900 mb-3">Job Statistics</h4>
            <div class="grid grid-cols-3 gap-4">
              <div class="text-center">
                <div class="flex items-center justify-center mb-1">
                  <CheckCircleIcon class="h-5 w-5 text-green-500" />
                </div>
                <p class="text-lg font-bold text-gray-900">{{ stats.jobs.completed }}</p>
                <p class="text-xs text-gray-500">Completed</p>
              </div>
              <div class="text-center">
                <div class="flex items-center justify-center mb-1">
                  <ClockIcon class="h-5 w-5 text-yellow-500" />
                </div>
                <p class="text-lg font-bold text-gray-900">{{ stats.jobs.active }}</p>
                <p class="text-xs text-gray-500">Active</p>
              </div>
              <div class="text-center">
                <div class="flex items-center justify-center mb-1">
                  <XCircleIcon class="h-5 w-5 text-red-500" />
                </div>
                <p class="text-lg font-bold text-gray-900">{{ stats.jobs.failed }}</p>
                <p class="text-xs text-gray-500">Failed</p>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Alerts and Notifications -->
    <div v-if="stats.tokens.expired > 0 || stats.printers.online === 0" class="space-y-3">
      <!-- Expired Tokens Alert -->
      <div
        v-if="stats.tokens.expired > 0"
        class="bg-yellow-50 border border-yellow-200 rounded-lg p-4"
      >
        <div class="flex items-center">
          <ExclamationTriangleIcon class="h-5 w-5 text-yellow-400" />
          <div class="ml-3">
            <p class="text-sm font-medium text-yellow-800">
              {{ stats.tokens.expired }} API token{{ stats.tokens.expired !== 1 ? 's' : '' }} expired
            </p>
            <p class="text-sm text-yellow-700">
              Consider removing or regenerating expired tokens.
            </p>
          </div>
          <div class="ml-auto">
            <router-link
              to="/tokens"
              class="text-sm font-medium text-yellow-800 hover:text-yellow-900"
            >
              Manage tokens →
            </router-link>
          </div>
        </div>
      </div>

      <!-- No Printers Alert -->
      <div
        v-if="stats.printers.online === 0"
        class="bg-red-50 border border-red-200 rounded-lg p-4"
      >
        <div class="flex items-center">
          <XCircleIcon class="h-5 w-5 text-red-400" />
          <div class="ml-3">
            <p class="text-sm font-medium text-red-800">
              No printers are currently online
            </p>
            <p class="text-sm text-red-700">
              Check printer connections and refresh the printer list.
            </p>
          </div>
          <div class="ml-auto">
            <router-link
              to="/printers"
              class="text-sm font-medium text-red-800 hover:text-red-900"
            >
              Manage printers →
            </router-link>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>