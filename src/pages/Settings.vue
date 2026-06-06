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
});
</script>

<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold text-gray-900">Settings</h1>
        <p class="text-gray-600">Configure Print My Bridge application settings</p>
      </div>
      <div class="flex items-center space-x-2">
        <button
          class="btn-secondary flex items-center space-x-2"
          @click="showImportModal = true"
        >
          <DocumentArrowUpIcon class="h-4 w-4" />
          <span>Import</span>
        </button>
        <button
          class="btn-secondary flex items-center space-x-2"
          @click="exportConfiguration"
        >
          <DocumentArrowDownIcon class="h-4 w-4" />
          <span>Export</span>
        </button>
      </div>
    </div>

    <!-- Save Status -->
    <div v-if="lastSaved" class="bg-green-50 border border-green-200 rounded-lg p-4">
      <div class="flex items-center">
        <CheckCircleIcon class="h-5 w-5 text-green-400" />
        <div class="ml-3">
          <p class="text-sm font-medium text-green-800">
            Settings saved successfully
          </p>
          <p class="text-sm text-green-700">
            Last saved: {{ formatDate(lastSaved) }}
          </p>
        </div>
      </div>
    </div>

    <!-- Settings Form -->
    <form @submit.prevent="saveSettings" class="space-y-6">
      <!-- Server Settings -->
      <div class="card">
        <div class="px-6 py-4 border-b border-gray-200">
          <h3 class="text-lg font-medium text-gray-900">Server Settings</h3>
        </div>
        
        <div class="p-6 space-y-4">
          <!-- Server Port -->
          <div>
            <label for="serverPort" class="block text-sm font-medium text-gray-700">
              Server Port
            </label>
            <input
              id="serverPort"
              v-model.number="form.serverPort"
              type="number"
              min="1024"
              max="65535"
              class="input-field mt-1"
            />
            <p class="mt-1 text-xs text-gray-500">
              Port number for the HTTP API server (1024-65535)
            </p>
          </div>
          
          <!-- Auto Start Server -->
          <div class="flex items-center">
            <input
              id="autoStartServer"
              v-model="form.autoStartServer"
              type="checkbox"
              class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
            />
            <label for="autoStartServer" class="ml-2 block text-sm text-gray-900">
              Auto-start server on application launch
            </label>
          </div>
        </div>
      </div>

      <!-- Logging Settings -->
      <div class="card">
        <div class="px-6 py-4 border-b border-gray-200">
          <h3 class="text-lg font-medium text-gray-900">Logging Settings</h3>
        </div>
        
        <div class="p-6 space-y-4">
          <!-- Enable Logging -->
          <div class="flex items-center">
            <input
                id="enableLogging"
                v-model="form.enableLogging"
                type="checkbox"
                class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
              />
            <label for="enableLogging" class="ml-2 block text-sm text-gray-900">
              Enable application logging
            </label>
          </div>
          
          <!-- Log Level -->
          <div v-if="form.enableLogging">
            <label for="logLevel" class="block text-sm font-medium text-gray-700">
              Log Level
            </label>
            <select
              id="logLevel"
              v-model="form.logLevel"
              class="input-field mt-1"
            >
              <option
                v-for="level in logLevels"
                :key="level.value"
                :value="level.value"
              >
                {{ level.label }} - {{ level.description }}
              </option>
            </select>
          </div>
        </div>
      </div>

      <!-- Application Settings -->
      <div class="card">
        <div class="px-6 py-4 border-b border-gray-200">
          <h3 class="text-lg font-medium text-gray-900">Application Settings</h3>
        </div>
        
        <div class="p-6 space-y-4">
          <!-- Minimize to Tray -->
          <div class="flex items-center">
            <input
                id="minimizeToTray"
                v-model="form.minimizeToTray"
                type="checkbox"
                class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
              />
            <label for="minimizeToTray" class="ml-2 block text-sm text-gray-900">
              Minimize to system tray instead of closing
            </label>
          </div>
          
          <!-- Check for Updates -->
          <div class="flex items-center">
            <input
                id="checkForUpdates"
                v-model="form.checkForUpdates"
                type="checkbox"
                class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
              />
            <label for="checkForUpdates" class="ml-2 block text-sm text-gray-900">
              Automatically check for application updates
            </label>
          </div>
        </div>
      </div>

      <!-- Data Management Settings -->
      <div class="card">
        <div class="px-6 py-4 border-b border-gray-200">
          <h3 class="text-lg font-medium text-gray-900">Data Management</h3>
        </div>
        
        <div class="p-6 space-y-4">
          <!-- Max Job History -->
          <div>
            <label for="maxJobHistory" class="block text-sm font-medium text-gray-700">
              Maximum Job History
            </label>
            <input
              id="maxJobHistory"
              v-model.number="form.maxJobHistory"
              type="number"
              min="10"
              max="10000"
              class="input-field mt-1"
            />
            <p class="mt-1 text-xs text-gray-500">
              Maximum number of print jobs to keep in history (10-10000)
            </p>
          </div>
          
          <!-- Token Expiration Days -->
          <div>
            <label for="tokenExpirationDays" class="block text-sm font-medium text-gray-700">
              Default Token Expiration (Days)
            </label>
            <input
              id="tokenExpirationDays"
              v-model.number="form.tokenExpirationDays"
              type="number"
              min="1"
              max="3650"
              class="input-field mt-1"
            />
            <p class="mt-1 text-xs text-gray-500">
              Default expiration period for new API tokens (1-3650 days)
            </p>
          </div>
        </div>
      </div>

      <!-- Actions -->
      <div class="flex items-center justify-between">
        <div class="flex items-center space-x-4">
          <button
            type="submit"
            :disabled="saving || !hasChanges"
            class="btn-primary flex items-center space-x-2"
          >
            <span v-if="saving">Saving...</span>
            <span v-else>{{ hasChanges ? 'Save Changes' : 'No Changes' }}</span>
          </button>
          
          <button
            v-if="hasChanges"
            type="button"
            class="btn-secondary"
            @click="loadSettings"
          >
            Reset Form
          </button>
        </div>
        
        <div class="flex items-center space-x-2">
          <button
            v-if="systemStore.isServerRunning"
            type="button"
            class="btn-secondary flex items-center space-x-2"
            @click="restartServer"
          >
            <ArrowPathIcon class="h-4 w-4" />
            <span>Restart Server</span>
          </button>
          
          <button
            type="button"
            class="text-red-600 hover:text-red-700 font-medium"
            @click="showResetModal = true"
          >
            Reset to Defaults
          </button>
        </div>
      </div>
    </form>

    <!-- System Information -->
    <div class="card">
      <div class="px-6 py-4 border-b border-gray-200">
        <h3 class="text-lg font-medium text-gray-900">System Information</h3>
      </div>
      
      <div class="p-6">
        <dl class="grid grid-cols-1 md:grid-cols-2 gap-4 text-sm">
          <div>
            <dt class="font-medium text-gray-900">Application Version:</dt>
            <dd class="text-gray-600">{{ version }}</dd>
          </div>
          <div>
            <dt class="font-medium text-gray-900">Server Status:</dt>
            <dd class="text-gray-600">
              {{ systemStore.isServerRunning ? 'Running' : 'Stopped' }}
            </dd>
          </div>
          <div>
            <dt class="font-medium text-gray-900">Server Port:</dt>
            <dd class="text-gray-600">{{ systemStore.status.serverPort }}</dd>
          </div>
          <div>
            <dt class="font-medium text-gray-900">Active Connections:</dt>
            <dd class="text-gray-600">{{ systemStore.status.activeConnections }}</dd>
          </div>
          <div>
            <dt class="font-medium text-gray-900">Total Print Jobs:</dt>
            <dd class="text-gray-600">{{ systemStore.status.totalPrintJobs }}</dd>
          </div>
          <div>
            <dt class="font-medium text-gray-900">Uptime:</dt>
            <dd class="text-gray-600">{{ Math.floor(systemStore.status.uptime / 60) }} minutes</dd>
          </div>
        </dl>
      </div>
    </div>

    <!-- Reset Confirmation Modal -->
    <div
      v-if="showResetModal"
      class="fixed inset-0 z-50 overflow-y-auto"
      @click="showResetModal = false"
    >
      <div class="flex items-center justify-center min-h-screen pt-4 px-4 pb-20 text-center sm:block sm:p-0">
        <div class="fixed inset-0 bg-gray-500/75 transition-opacity"></div>
        
        <div
          class="inline-block align-bottom bg-white rounded-lg text-left overflow-hidden shadow-xl transform transition-all sm:my-8 sm:align-middle sm:max-w-lg sm:w-full"
          @click.stop
        >
          <div class="bg-white px-4 pt-5 pb-4 sm:p-6 sm:pb-4">
            <div class="flex items-center mb-4">
              <ExclamationTriangleIcon class="h-8 w-8 text-red-600" />
              <h3 class="ml-3 text-lg font-medium text-gray-900">
                Reset to Defaults
              </h3>
            </div>
            
            <p class="text-sm text-gray-600">
              Are you sure you want to reset all settings to their default values? 
              This action cannot be undone and will restart the server if it's currently running.
            </p>
          </div>
          
          <div class="bg-gray-50 px-4 py-3 sm:px-6 sm:flex sm:flex-row-reverse">
            <button
              :disabled="loading"
              class="btn-primary bg-red-600 hover:bg-red-700 w-full sm:w-auto sm:ml-3"
              @click="resetToDefaults"
            >
              {{ loading ? 'Resetting...' : 'Reset to Defaults' }}
            </button>
            <button
              class="btn-secondary w-full sm:w-auto mt-3 sm:mt-0"
              @click="showResetModal = false"
            >
              Cancel
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- Import Configuration Modal -->
    <div
      v-if="showImportModal"
      class="fixed inset-0 z-50 overflow-y-auto"
      @click="showImportModal = false"
    >
      <div class="flex items-center justify-center min-h-screen pt-4 px-4 pb-20 text-center sm:block sm:p-0">
        <div class="fixed inset-0 bg-gray-500/75 transition-opacity"></div>
        
        <div
          class="inline-block align-bottom bg-white rounded-lg text-left overflow-hidden shadow-xl transform transition-all sm:my-8 sm:align-middle sm:max-w-lg sm:w-full"
          @click.stop
        >
          <form @submit.prevent="importConfiguration">
            <div class="bg-white px-4 pt-5 pb-4 sm:p-6 sm:pb-4">
              <div class="flex items-center mb-4">
                <DocumentArrowUpIcon class="h-8 w-8 text-blue-600" />
                <h3 class="ml-3 text-lg font-medium text-gray-900">
                  Import Configuration
                </h3>
              </div>
              
              <div>
                <label for="importData" class="block text-sm font-medium text-gray-700 mb-2">
                  Configuration Data (JSON)
                </label>
                <textarea
                  id="importData"
                  v-model="importData"
                  rows="10"
                  class="input-field font-mono text-sm"
                  placeholder="Paste exported configuration JSON here..."
                ></textarea>
                <p class="mt-1 text-xs text-gray-500">
                  Paste the JSON configuration exported from another Print My Bridge instance.
                </p>
              </div>
            </div>
            
            <div class="bg-gray-50 px-4 py-3 sm:px-6 sm:flex sm:flex-row-reverse">
              <button
                type="submit"
                :disabled="loading"
                class="btn-primary w-full sm:w-auto sm:ml-3"
              >
                {{ loading ? 'Importing...' : 'Import Configuration' }}
              </button>
              <button
                type="button"
                class="btn-secondary w-full sm:w-auto mt-3 sm:mt-0"
                @click="showImportModal = false"
              >
                Cancel
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>
  </div>
</template>
