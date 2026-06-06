<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  CogIcon,
  DocumentArrowDownIcon,
  DocumentArrowUpIcon,
  ExclamationTriangleIcon,
  CheckCircleIcon,
  ArrowPathIcon,
} from "@heroicons/vue/24/outline";
import Button from "../components/ui/Button.vue";
import Card from "../components/ui/Card.vue";
import Checkbox from "../components/ui/Checkbox.vue";
import Modal from "../components/ui/Modal.vue";
import Select from "../components/ui/Select.vue";
import { useSystemStore } from "../stores/system";
import { useToast } from "../components/ui/toast/useToast";
import type { AppSettings } from "../types";

const systemStore = useSystemStore();
const toast = useToast();
const version = __APP_VERSION__;

const loading = ref(false);
const saving = ref(false);
const showResetModal = ref(false);
const showImportModal = ref(false);
const importData = ref('');
const lastSaved = ref<string | null>(null);

// Form data - copy of settings for editing
const form = ref<AppSettings>({
  serverPort: 8080,
  enableLogging: true,
  logLevel: 'info',
  autoStartServer: true,
  minimizeToTray: true,
  checkForUpdates: true,
  maxJobHistory: 100,
  tokenExpirationDays: 365,
});

/**
 * Available log levels
 */
const logLevels = [
  { value: 'debug', label: 'Debug', description: 'Detailed debugging information' },
  { value: 'info', label: 'Info', description: 'General information messages' },
  { value: 'warn', label: 'Warning', description: 'Warning messages only' },
  { value: 'error', label: 'Error', description: 'Error messages only' },
];

/**
 * Check if settings have been modified
 */
const hasChanges = computed(() => {
  return JSON.stringify(form.value) !== JSON.stringify(systemStore.settings);
});

/**
 * Load settings into form
 */
function loadSettings(): void {
  form.value = { ...systemStore.settings };
}

/**
 * Save settings
 */
async function saveSettings(): Promise<void> {
  saving.value = true;
  
  try {
    await systemStore.saveSettings(form.value);
    lastSaved.value = new Date().toISOString();
    
    // If server port changed, restart server
    if (form.value.serverPort !== systemStore.settings.serverPort) {
      if (systemStore.isServerRunning) {
        await systemStore.restartServer();
      }
    }
  } catch (error) {
    console.error('Failed to save settings:', error);
    toast.error('Failed to save settings. Please try again.');
  } finally {
    saving.value = false;
  }
}

/**
 * Reset settings to defaults
 */
async function resetToDefaults(): Promise<void> {
  loading.value = true;
  
  try {
    await systemStore.resetToDefaults();
    loadSettings();
    showResetModal.value = false;
    toast.success('Settings reset to defaults successfully');
  } catch (error) {
    console.error('Failed to reset settings:', error);
    toast.error('Failed to reset settings. Please try again.');
  } finally {
    loading.value = false;
  }
}

/**
 * Export configuration
 */
async function exportConfiguration(): Promise<void> {
  try {
    const config = await systemStore.exportConfig();
    const blob = new Blob([config], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    
    const a = document.createElement('a');
    a.href = url;
    a.download = `print-bridge-config-${new Date().toISOString().split('T')[0]}.json`;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    
    URL.revokeObjectURL(url);
  } catch (error) {
    console.error('Failed to export configuration:', error);
    toast.error('Failed to export configuration. Please try again.');
  }
}

/**
 * Import configuration
 */
async function importConfiguration(): Promise<void> {
  if (!importData.value.trim()) {
    toast.warning('Please paste configuration data');
    return;
  }
  
  loading.value = true;
  
  try {
    await systemStore.importConfig(importData.value);
    loadSettings();
    importData.value = '';
    showImportModal.value = false;
    toast.success('Configuration imported successfully');
  } catch (error) {
    console.error('Failed to import configuration:', error);
    toast.error('Failed to import configuration. Please check the format and try again.');
  } finally {
    loading.value = false;
  }
}

/**
 * Restart server
 */
async function restartServer(): Promise<void> {
  try {
    await systemStore.restartServer();
    toast.success('Server restarted successfully');
  } catch (error) {
    console.error('Failed to restart server:', error);
    toast.error('Failed to restart server. Please try again.');
  }
}

async function updateLaunchAtLogin(enabled: boolean): Promise<void> {
  try {
    await systemStore.setAutostartEnabled(enabled);
    toast.success(enabled ? 'Launch at login enabled' : 'Launch at login disabled');
  } catch (error) {
    console.error('Failed to update launch at login:', error);
    toast.error('Failed to update launch at login. Please try again.');
  }
}

async function checkForUpdatesNow(): Promise<void> {
  try {
    const result = await systemStore.checkForAppUpdates();

    if (!result.configured) {
      toast.warning(result.message ?? 'Updater is not configured yet.');
      return;
    }

    if (result.available) {
      toast.info(`Version ${result.version} is available.`, 'Update available');
      return;
    }

    toast.success('Print My Bridge is up to date.');
  } catch (error) {
    console.error('Failed to check for updates:', error);
    toast.error('Failed to check for updates. Please try again.');
  }
}

/**
 * Format date for display
 */
function formatDate(dateString: string): string {
  return new Date(dateString).toLocaleString();
}

/**
 * Initialize page
 */
onMounted(() => {
  loadSettings();
  systemStore.loadAutostartEnabled().catch((error) => {
    console.warn('Failed to load launch at login state:', error);
  });
});
</script>

<template>
  <div class="space-y-6">
    <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
      <div>
        <h1 class="text-2xl font-semibold text-[var(--text-strong)]">Settings</h1>
        <p class="mt-1 text-sm text-[var(--muted)]">Configure the local bridge runtime.</p>
      </div>
      <div class="flex flex-wrap gap-2">
        <Button variant="secondary" @click="showImportModal = true">
          <DocumentArrowUpIcon class="h-4 w-4" aria-hidden="true" />
          Import
        </Button>
        <Button variant="secondary" @click="exportConfiguration">
          <DocumentArrowDownIcon class="h-4 w-4" aria-hidden="true" />
          Export
        </Button>
      </div>
    </div>

    <div
      v-if="lastSaved"
      class="rounded-[var(--radius-card)] border border-emerald-500/25 bg-emerald-500/10 p-4 text-emerald-900 dark:text-emerald-200"
    >
      <div class="flex items-start gap-3">
        <CheckCircleIcon class="mt-0.5 h-5 w-5" aria-hidden="true" />
        <div>
          <p class="text-sm font-semibold">Settings saved successfully</p>
          <p class="mt-1 text-sm">Last saved: {{ formatDate(lastSaved) }}</p>
        </div>
      </div>
    </div>

    <form class="space-y-6" @submit.prevent="saveSettings">
      <Card>
        <div class="border-b border-[var(--border)] px-5 py-4">
          <h2 class="text-base font-semibold text-[var(--text-strong)]">Server Settings</h2>
        </div>
        <div class="space-y-4 p-5">
          <label class="grid gap-1.5 text-sm font-medium text-[var(--text)]" for="serverPort">
            Server Port
            <input
              id="serverPort"
              v-model.number="form.serverPort"
              type="number"
              min="1024"
              max="65535"
              class="h-10 rounded-[var(--radius-control)] border border-[var(--border)] bg-[var(--surface)] px-3 text-sm text-[var(--text)] outline-none transition focus:border-brand-500 focus:ring-2 focus:ring-[var(--ring)]"
            />
            <span class="text-xs font-normal text-[var(--muted)]">Port number for the HTTP API server.</span>
          </label>
          <Checkbox id="autoStartServer" v-model="form.autoStartServer" label="Auto-start server on application launch" />
        </div>
      </Card>

      <Card>
        <div class="border-b border-[var(--border)] px-5 py-4">
          <h2 class="text-base font-semibold text-[var(--text-strong)]">Logging Settings</h2>
        </div>
        <div class="space-y-4 p-5">
          <Checkbox id="enableLogging" v-model="form.enableLogging" label="Enable application logging" />
          <Select v-if="form.enableLogging" id="logLevel" v-model="form.logLevel" label="Log Level">
            <option v-for="level in logLevels" :key="level.value" :value="level.value">
              {{ level.label }} - {{ level.description }}
            </option>
          </Select>
        </div>
      </Card>

      <Card>
        <div class="border-b border-[var(--border)] px-5 py-4">
          <h2 class="text-base font-semibold text-[var(--text-strong)]">Application Settings</h2>
        </div>
        <div class="space-y-4 p-5">
          <Checkbox id="minimizeToTray" v-model="form.minimizeToTray" label="Minimize to system tray instead of closing" />
          <Checkbox
            id="launchAtLogin"
            :model-value="systemStore.autostartEnabled"
            :disabled="systemStore.autostartLoading"
            label="Launch Print My Bridge at system login"
            @update:model-value="updateLaunchAtLogin"
          />
          <Checkbox id="checkForUpdates" v-model="form.checkForUpdates" label="Automatically check for application updates" />
          <div class="flex flex-col gap-2 rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3 sm:flex-row sm:items-center sm:justify-between">
            <p class="text-sm text-[var(--muted)]">
              {{ systemStore.lastUpdateCheck?.message ?? 'No update check has run in this session.' }}
            </p>
            <Button
              type="button"
              variant="secondary"
              :loading="systemStore.updateCheckLoading"
              :disabled="systemStore.updateCheckLoading"
              @click="checkForUpdatesNow"
            >
              <ArrowPathIcon class="h-4 w-4" aria-hidden="true" />
              Check Now
            </Button>
          </div>
        </div>
      </Card>

      <Card>
        <div class="border-b border-[var(--border)] px-5 py-4">
          <h2 class="text-base font-semibold text-[var(--text-strong)]">Data Management</h2>
        </div>
        <div class="grid grid-cols-1 gap-4 p-5 md:grid-cols-2">
          <label class="grid gap-1.5 text-sm font-medium text-[var(--text)]" for="maxJobHistory">
            Maximum Job History
            <input
              id="maxJobHistory"
              v-model.number="form.maxJobHistory"
              type="number"
              min="10"
              max="10000"
              class="h-10 rounded-[var(--radius-control)] border border-[var(--border)] bg-[var(--surface)] px-3 text-sm text-[var(--text)] outline-none transition focus:border-brand-500 focus:ring-2 focus:ring-[var(--ring)]"
            />
            <span class="text-xs font-normal text-[var(--muted)]">Maximum number of jobs to keep in history.</span>
          </label>

          <label class="grid gap-1.5 text-sm font-medium text-[var(--text)]" for="tokenExpirationDays">
            Default Token Expiration (Days)
            <input
              id="tokenExpirationDays"
              v-model.number="form.tokenExpirationDays"
              type="number"
              min="1"
              max="3650"
              class="h-10 rounded-[var(--radius-control)] border border-[var(--border)] bg-[var(--surface)] px-3 text-sm text-[var(--text)] outline-none transition focus:border-brand-500 focus:ring-2 focus:ring-[var(--ring)]"
            />
            <span class="text-xs font-normal text-[var(--muted)]">Default expiration period for new API tokens.</span>
          </label>
        </div>
      </Card>

      <div class="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
        <div class="flex flex-wrap gap-2">
          <Button type="submit" :loading="saving" :disabled="saving || !hasChanges">
            {{ hasChanges ? 'Save Changes' : 'No Changes' }}
          </Button>
          <Button v-if="hasChanges" type="button" variant="secondary" @click="loadSettings">
            Reset Form
          </Button>
        </div>

        <div class="flex flex-wrap gap-2">
          <Button v-if="systemStore.isServerRunning" type="button" variant="secondary" @click="restartServer">
            <ArrowPathIcon class="h-4 w-4" aria-hidden="true" />
            Restart Server
          </Button>
          <Button type="button" variant="danger" @click="showResetModal = true">
            Reset to Defaults
          </Button>
        </div>
      </div>
    </form>

    <Card>
      <div class="border-b border-[var(--border)] px-5 py-4">
        <h2 class="text-base font-semibold text-[var(--text-strong)]">System Information</h2>
      </div>
      <div class="p-5">
        <dl class="grid grid-cols-1 gap-3 text-sm md:grid-cols-2">
          <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
            <dt class="font-medium text-[var(--text-strong)]">Application Version</dt>
            <dd class="mt-1 text-[var(--muted)]">{{ version }}</dd>
          </div>
          <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
            <dt class="font-medium text-[var(--text-strong)]">Server Status</dt>
            <dd class="mt-1 text-[var(--muted)]">{{ systemStore.isServerRunning ? 'Running' : 'Stopped' }}</dd>
          </div>
          <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
            <dt class="font-medium text-[var(--text-strong)]">Server Port</dt>
            <dd class="mt-1 text-[var(--muted)]">{{ systemStore.status.serverPort }}</dd>
          </div>
          <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
            <dt class="font-medium text-[var(--text-strong)]">Active Connections</dt>
            <dd class="mt-1 text-[var(--muted)]">{{ systemStore.status.activeConnections }}</dd>
          </div>
          <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
            <dt class="font-medium text-[var(--text-strong)]">Total Print Jobs</dt>
            <dd class="mt-1 text-[var(--muted)]">{{ systemStore.status.totalPrintJobs }}</dd>
          </div>
          <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
            <dt class="font-medium text-[var(--text-strong)]">Uptime</dt>
            <dd class="mt-1 text-[var(--muted)]">{{ Math.floor(systemStore.status.uptime / 60) }} minutes</dd>
          </div>
        </dl>
      </div>
    </Card>

    <Modal :open="showResetModal" title="Reset to Defaults" size="sm" @close="showResetModal = false">
      <div class="flex gap-3 rounded-[var(--radius-card)] border border-red-500/25 bg-red-500/10 p-4 text-red-900 dark:text-red-200">
        <ExclamationTriangleIcon class="mt-0.5 h-5 w-5 flex-none" aria-hidden="true" />
        <p class="text-sm">
          Reset all settings to their default values? This action cannot be undone.
        </p>
      </div>
      <template #footer>
        <div class="flex justify-end gap-2">
          <Button variant="secondary" @click="showResetModal = false">Cancel</Button>
          <Button variant="danger" :loading="loading" :disabled="loading" @click="resetToDefaults">
            Reset
          </Button>
        </div>
      </template>
    </Modal>

    <Modal :open="showImportModal" title="Import Configuration" size="lg" @close="showImportModal = false">
      <form class="space-y-4" @submit.prevent="importConfiguration">
        <label class="grid gap-2 text-sm font-medium text-[var(--text)]" for="importData">
          Configuration Data (JSON)
          <textarea
            id="importData"
            v-model="importData"
            rows="10"
            class="rounded-[var(--radius-control)] border border-[var(--border)] bg-[var(--surface)] px-3 py-2 font-mono text-sm text-[var(--text)] outline-none transition placeholder:text-[var(--muted)] focus:border-brand-500 focus:ring-2 focus:ring-[var(--ring)]"
            placeholder="Paste exported configuration JSON here..."
          />
          <span class="text-xs text-[var(--muted)]">Paste JSON exported from another Print My Bridge instance.</span>
        </label>
      </form>
      <template #footer>
        <div class="flex justify-end gap-2">
          <Button variant="secondary" @click="showImportModal = false">Cancel</Button>
          <Button :loading="loading" :disabled="loading" @click="importConfiguration">
            Import Configuration
          </Button>
        </div>
      </template>
    </Modal>
  </div>
</template>
