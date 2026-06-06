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
import Badge from "../components/ui/Badge.vue";
import Button from "../components/ui/Button.vue";
import Card from "../components/ui/Card.vue";
import EmptyState from "../components/ui/EmptyState.vue";
import StatusDot from "../components/ui/StatusDot.vue";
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

function getJobTone(status: string): "neutral" | "success" | "warning" | "danger" | "info" | "brand" {
  const tones = {
    completed: "success",
    failed: "danger",
    printing: "brand",
    cancelled: "neutral",
    pending: "warning",
    queued: "warning",
  } as const;
  return tones[status as keyof typeof tones] || "neutral";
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
    <div class="flex flex-col gap-4 xl:flex-row xl:items-start xl:justify-between">
      <div>
        <h1 class="text-2xl font-semibold text-[var(--text-strong)]">Dashboard</h1>
        <p class="mt-1 text-sm text-[var(--muted)]">System overview and status monitoring.</p>
      </div>

      <div class="flex flex-col gap-3 sm:flex-row sm:items-center">
        <Card class="px-4 py-3">
          <div class="flex flex-wrap items-center gap-3">
            <StatusDot :tone="stats.server.status === 'online' ? 'success' : 'danger'" class="text-sm font-medium">
              Server {{ stats.server.status === 'online' ? 'Online' : 'Offline' }}
            </StatusDot>
            <div class="h-5 w-px bg-[var(--border)]" />
            <Button
              v-if="!systemStore.isServerRunning"
              size="sm"
              :loading="systemStore.loading"
              @click="startServer"
            >
              <PlayIcon class="h-4 w-4" aria-hidden="true" />
              Start
            </Button>
            <template v-else>
              <Button size="sm" variant="secondary" :loading="systemStore.loading" @click="restartServer">
                <ArrowPathIcon class="h-4 w-4" aria-hidden="true" />
                Restart
              </Button>
              <Button size="sm" variant="danger" :loading="systemStore.loading" @click="stopServer">
                <XMarkIcon class="h-4 w-4" aria-hidden="true" />
                Stop
              </Button>
            </template>
          </div>
        </Card>

        <Button :loading="refreshing" @click="refreshDashboard">
          <ArrowPathIcon class="h-4 w-4" aria-hidden="true" />
          Refresh
        </Button>
      </div>
    </div>

    <div
      v-if="systemStore.error"
      class="rounded-[var(--radius-card)] border border-red-500/25 bg-red-500/10 p-4 text-red-900 dark:text-red-200"
    >
      <div class="flex items-start gap-3">
        <ExclamationTriangleIcon class="mt-0.5 h-5 w-5" aria-hidden="true" />
        <p class="min-w-0 flex-1 text-sm">{{ systemStore.error }}</p>
        <Button size="sm" variant="ghost" @click="systemStore.clearError()">Dismiss</Button>
      </div>
    </div>

    <div class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-4">
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <div class="grid h-10 w-10 place-items-center rounded-[var(--radius-control)] bg-[var(--surface-muted)]">
            <CircleStackIcon class="h-5 w-5 text-[var(--muted-strong)]" aria-hidden="true" />
          </div>
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Server Status</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">
              {{ stats.server.status === 'online' ? 'Online' : 'Offline' }}
            </p>
            <p class="text-xs text-[var(--muted)]">Port {{ stats.server.port }} / {{ stats.server.connections }} connections</p>
          </div>
        </div>
      </Card>

      <Card class="p-4">
        <div class="flex items-center gap-3">
          <div class="grid h-10 w-10 place-items-center rounded-[var(--radius-control)] bg-[var(--surface-muted)]">
            <PrinterIcon class="h-5 w-5 text-[var(--muted-strong)]" aria-hidden="true" />
          </div>
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Printers</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ stats.printers.online }}/{{ stats.printers.total }}</p>
            <p class="text-xs text-[var(--muted)]">{{ stats.printers.online }} online</p>
          </div>
        </div>
      </Card>

      <Card class="p-4">
        <div class="flex items-center gap-3">
          <div class="grid h-10 w-10 place-items-center rounded-[var(--radius-control)] bg-[var(--surface-muted)]">
            <KeyIcon class="h-5 w-5 text-[var(--muted-strong)]" aria-hidden="true" />
          </div>
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">API Tokens</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ stats.tokens.active }}</p>
            <p class="text-xs text-[var(--muted)]">{{ stats.tokens.expired }} expired</p>
          </div>
        </div>
      </Card>

      <Card class="p-4">
        <div class="flex items-center gap-3">
          <div class="grid h-10 w-10 place-items-center rounded-[var(--radius-control)] bg-[var(--surface-muted)]">
            <ClockIcon class="h-5 w-5 text-[var(--muted-strong)]" aria-hidden="true" />
          </div>
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Active Jobs</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ stats.jobs.active }}</p>
            <p class="text-xs text-[var(--muted)]">{{ stats.jobs.total }} total jobs</p>
          </div>
        </div>
      </Card>
    </div>

    <div class="grid grid-cols-1 gap-6 xl:grid-cols-2">
      <Card class="p-5">
        <div class="mb-4 flex items-center justify-between gap-3">
          <h2 class="text-base font-semibold text-[var(--text-strong)]">Recent Print Jobs</h2>
          <router-link class="text-sm font-medium text-brand-700 hover:text-brand-800 dark:text-brand-300" to="/jobs">
            View all
          </router-link>
        </div>

        <EmptyState
          v-if="jobStore.recentJobs.length === 0"
          title="No print jobs yet"
          description="Submitted jobs will appear here as the bridge processes them."
        >
          <template #icon>
            <CircleStackIcon class="h-6 w-6" aria-hidden="true" />
          </template>
        </EmptyState>

        <div v-else class="space-y-3">
          <div
            v-for="job in jobStore.recentJobs.slice(0, 5)"
            :key="job.id"
            class="flex items-center justify-between gap-3 rounded-[var(--radius-control)] border border-[var(--border)] bg-[var(--surface-elevated)] px-3 py-3"
          >
            <div class="flex min-w-0 items-center gap-3">
              <StatusDot :tone="getJobTone(job.status)" />
              <div class="min-w-0">
                <p class="truncate text-sm font-medium text-[var(--text-strong)]">
                  {{ job.documentType.toUpperCase() }} Document
                </p>
                <p class="text-xs text-[var(--muted)]">
                  {{ new Date(job.createdAt).toLocaleString() }}
                </p>
              </div>
            </div>
            <Badge :tone="getJobTone(job.status)">{{ job.status }}</Badge>
          </div>
        </div>
      </Card>

      <Card class="p-5">
        <h2 class="mb-4 text-base font-semibold text-[var(--text-strong)]">System Information</h2>

        <div class="space-y-4">
          <div class="flex items-center justify-between gap-4">
            <div class="flex items-center gap-2 text-sm text-[var(--muted)]">
              <ClockIcon class="h-5 w-5" aria-hidden="true" />
              <span>Uptime</span>
            </div>
            <span class="text-sm font-medium text-[var(--text-strong)]">{{ formatUptime(stats.server.uptime) }}</span>
          </div>

          <div class="flex items-center justify-between gap-4">
            <div class="flex items-center gap-2 text-sm text-[var(--muted)]">
              <PrinterIcon class="h-5 w-5" aria-hidden="true" />
              <span>Default Printer</span>
            </div>
            <span class="truncate text-sm font-medium text-[var(--text-strong)]">{{ stats.printers.default }}</span>
          </div>

          <div class="border-t border-[var(--border)] pt-4">
            <h3 class="mb-3 text-sm font-semibold text-[var(--text-strong)]">Job Statistics</h3>
            <div class="grid grid-cols-3 gap-3">
              <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3 text-center">
                <CheckCircleIcon class="mx-auto mb-1 h-5 w-5 text-emerald-500" aria-hidden="true" />
                <p class="text-lg font-semibold text-[var(--text-strong)]">{{ stats.jobs.completed }}</p>
                <p class="text-xs text-[var(--muted)]">Completed</p>
              </div>
              <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3 text-center">
                <ClockIcon class="mx-auto mb-1 h-5 w-5 text-amber-500" aria-hidden="true" />
                <p class="text-lg font-semibold text-[var(--text-strong)]">{{ stats.jobs.active }}</p>
                <p class="text-xs text-[var(--muted)]">Active</p>
              </div>
              <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3 text-center">
                <XCircleIcon class="mx-auto mb-1 h-5 w-5 text-red-500" aria-hidden="true" />
                <p class="text-lg font-semibold text-[var(--text-strong)]">{{ stats.jobs.failed }}</p>
                <p class="text-xs text-[var(--muted)]">Failed</p>
              </div>
            </div>
          </div>
        </div>
      </Card>
    </div>

    <div v-if="stats.tokens.expired > 0 || stats.printers.online === 0" class="space-y-3">
      <div
        v-if="stats.tokens.expired > 0"
        class="rounded-[var(--radius-card)] border border-amber-500/25 bg-amber-500/10 p-4 text-amber-900 dark:text-amber-200"
      >
        <div class="flex items-center gap-3">
          <ExclamationTriangleIcon class="h-5 w-5" aria-hidden="true" />
          <div class="min-w-0 flex-1">
            <p class="text-sm font-semibold">{{ stats.tokens.expired }} API token{{ stats.tokens.expired !== 1 ? 's' : '' }} expired</p>
            <p class="text-sm">Consider removing or regenerating expired tokens.</p>
          </div>
          <router-link class="text-sm font-semibold hover:underline" to="/tokens">Manage tokens</router-link>
        </div>
      </div>

      <div
        v-if="stats.printers.online === 0"
        class="rounded-[var(--radius-card)] border border-red-500/25 bg-red-500/10 p-4 text-red-900 dark:text-red-200"
      >
        <div class="flex items-center gap-3">
          <XCircleIcon class="h-5 w-5" aria-hidden="true" />
          <div class="min-w-0 flex-1">
            <p class="text-sm font-semibold">No printers are currently online</p>
            <p class="text-sm">Check printer connections and refresh the printer list.</p>
          </div>
          <router-link class="text-sm font-semibold hover:underline" to="/printers">Manage printers</router-link>
        </div>
      </div>
    </div>
  </div>
</template>
