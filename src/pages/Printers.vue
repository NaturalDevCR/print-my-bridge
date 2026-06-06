<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  PrinterIcon,
  ArrowPathIcon,
  CheckCircleIcon,
  XCircleIcon,
  ExclamationTriangleIcon,
  StarIcon,
  PlayIcon,
} from "@heroicons/vue/24/outline";
import { StarIcon as StarSolidIcon } from "@heroicons/vue/24/solid";
import { usePrinterStore } from "../stores/printers";
import { useToast } from "../components/ui/toast/useToast";
import type { Printer } from "../types";

const printerStore = usePrinterStore();
const toast = useToast();

const loading = ref(false);
const testingPrinter = ref<string | null>(null);
const selectedPrinter = ref<Printer | null>(null);
const showDetails = ref(false);

/**
 * Printer status icon mapping
 */
const statusIcons = {
  online: CheckCircleIcon,
  offline: XCircleIcon,
  busy: ExclamationTriangleIcon,
  error: XCircleIcon,
};

/**
 * Printer status colors
 */
const statusColors = {
  online: 'text-green-500',
  offline: 'text-gray-400',
  busy: 'text-yellow-500',
  error: 'text-red-500',
};

/**
 * Refresh printer list
 */
async function refreshPrinters(): Promise<void> {
  loading.value = true;
  try {
    await printerStore.refreshPrinters();
  } catch (error) {
    console.error('Failed to refresh printers:', error);
  } finally {
    loading.value = false;
  }
}

/**
 * Set default printer
 */
async function setDefaultPrinter(printer: Printer): Promise<void> {
  try {
    await printerStore.setDefaultPrinter(printer.id);
  } catch (error) {
    console.error('Failed to set default printer:', error);
  }
}

/**
 * Test printer functionality
 */
async function testPrinter(printer: Printer): Promise<void> {
  testingPrinter.value = printer.id;
  try {
    const success = await printerStore.testPrint(printer.id);
    if (success) {
      toast.success('Test print successful');
    } else {
      toast.error('Test print failed. Please check printer status.');
    }
  } catch (error) {
    console.error('Test print failed:', error);
    toast.error('Test print failed. Please check printer connection.');
  } finally {
    testingPrinter.value = null;
  }
}

/**
 * Show printer details
 */
function showPrinterDetails(printer: Printer): void {
  selectedPrinter.value = printer;
  showDetails.value = true;
}

/**
 * Close printer details modal
 */
function closeDetails(): void {
  showDetails.value = false;
  selectedPrinter.value = null;
}

/**
 * Get printer status badge classes
 */
function getStatusBadgeClass(status: Printer['status']): string {
  const classes = {
    online: 'bg-green-100 text-green-800',
    offline: 'bg-gray-100 text-gray-800',
    busy: 'bg-yellow-100 text-yellow-800',
    error: 'bg-red-100 text-red-800',
  };
  return classes[status] || 'bg-gray-100 text-gray-800';
}

/**
 * Initialize page
 */
onMounted(async () => {
  if (printerStore.printers.length === 0) {
    await refreshPrinters();
  }
});
</script>

<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold text-gray-900">Printer Management</h1>
        <p class="text-gray-600">Manage and configure your printers</p>
      </div>
      <button
        :disabled="loading"
        class="btn-primary flex items-center space-x-2"
        @click="refreshPrinters"
      >
        <ArrowPathIcon :class="['h-4 w-4', loading ? 'animate-spin' : '']" />
        <span>{{ loading ? 'Refreshing...' : 'Refresh Printers' }}</span>
      </button>
    </div>

    <!-- Statistics -->
    <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
      <div class="card">
        <div class="flex items-center">
          <PrinterIcon class="h-8 w-8 text-blue-600" />
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-600">Total Printers</p>
            <p class="text-2xl font-bold text-gray-900">{{ printerStore.printerCount }}</p>
          </div>
        </div>
      </div>
      
      <div class="card">
        <div class="flex items-center">
          <CheckCircleIcon class="h-8 w-8 text-green-600" />
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-600">Online</p>
            <p class="text-2xl font-bold text-gray-900">{{ printerStore.onlinePrinterCount }}</p>
          </div>
        </div>
      </div>
      
      <div class="card">
        <div class="flex items-center">
          <StarIcon class="h-8 w-8 text-yellow-600" />
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-600">Default</p>
            <p class="text-sm font-bold text-gray-900">
              {{ printerStore.defaultPrinter?.name || 'None set' }}
            </p>
          </div>
        </div>
      </div>
      
      <div class="card">
        <div class="flex items-center">
          <ExclamationTriangleIcon class="h-8 w-8 text-red-600" />
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-600">Issues</p>
            <p class="text-2xl font-bold text-gray-900">
              {{ printerStore.getPrintersByStatus('error').length }}
            </p>
          </div>
        </div>
      </div>
    </div>

    <!-- Printer List -->
    <div class="card">
      <div class="px-6 py-4 border-b border-gray-200">
        <h3 class="text-lg font-medium text-gray-900">Available Printers</h3>
      </div>
      
      <div v-if="loading" class="p-6 text-center">
        <ArrowPathIcon class="mx-auto h-8 w-8 text-gray-400 animate-spin" />
        <p class="mt-2 text-sm text-gray-500">Loading printers...</p>
      </div>
      
      <div v-else-if="printerStore.printers.length === 0" class="p-6 text-center">
        <PrinterIcon class="mx-auto h-12 w-12 text-gray-400" />
        <p class="mt-2 text-sm text-gray-500">No printers found</p>
        <p class="text-xs text-gray-400">Make sure your printers are connected and try refreshing</p>
      </div>
      
      <div v-else class="divide-y divide-gray-200">
        <div
          v-for="printer in printerStore.printers"
          :key="printer.id"
          class="p-6 hover:bg-gray-50 transition-colors duration-200"
        >
          <div class="flex items-center justify-between">
            <div class="flex items-center space-x-4">
              <!-- Printer Icon -->
              <div class="flex-shrink-0">
                <div class="h-12 w-12 bg-gray-100 rounded-lg flex items-center justify-center">
                  <PrinterIcon class="h-6 w-6 text-gray-600" />
                </div>
              </div>
              
              <!-- Printer Info -->
              <div class="flex-1">
                <div class="flex items-center space-x-2">
                  <h4 class="text-lg font-medium text-gray-900">{{ printer.name }}</h4>
                  <StarSolidIcon
                    v-if="printer.isDefault"
                    class="h-5 w-5 text-yellow-400"
                    title="Default Printer"
                  />
                </div>
                <p class="text-sm text-gray-600">{{ printer.systemName }}</p>
                <div class="flex items-center space-x-4 mt-2">
                  <span
                    :class="[
                      'inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium',
                      getStatusBadgeClass(printer.status),
                    ]"
                  >
                    <component
                      :is="statusIcons[printer.status]"
                      class="mr-1.5 h-3 w-3"
                    />
                    {{ printer.status }}
                  </span>
                  
                  <!-- Capabilities -->
                  <div class="flex items-center space-x-2 text-xs text-gray-500">
                    <span v-if="printer.capabilities.color" class="bg-blue-100 text-blue-800 px-2 py-1 rounded">
                      Color
                    </span>
                    <span v-if="printer.capabilities.duplex" class="bg-green-100 text-green-800 px-2 py-1 rounded">
                      Duplex
                    </span>
                  </div>
                </div>
              </div>
            </div>
            
            <!-- Actions -->
            <div class="flex items-center space-x-2">
              <button
                class="btn-secondary text-sm"
                @click="showPrinterDetails(printer)"
              >
                Details
              </button>
              
              <button
                v-if="!printer.isDefault"
                class="btn-secondary text-sm"
                @click="setDefaultPrinter(printer)"
              >
                Set Default
              </button>
              
              <button
                :disabled="testingPrinter === printer.id || printer.status === 'error'"
                class="btn-primary text-sm flex items-center space-x-1"
                @click="testPrinter(printer)"
              >
                <PlayIcon class="h-4 w-4" />
                <span>
                  {{ testingPrinter === printer.id ? 'Testing...' : 'Test Print' }}
                </span>
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Printer Details Modal -->
    <div
      v-if="showDetails && selectedPrinter"
      class="fixed inset-0 z-50 overflow-y-auto"
      @click="closeDetails"
    >
      <div class="flex items-center justify-center min-h-screen pt-4 px-4 pb-20 text-center sm:block sm:p-0">
        <div class="fixed inset-0 bg-gray-500/75 transition-opacity"></div>
        
        <div
          class="inline-block align-bottom bg-white rounded-lg text-left overflow-hidden shadow-xl transform transition-all sm:my-8 sm:align-middle sm:max-w-lg sm:w-full"
          @click.stop
        >
          <div class="bg-white px-4 pt-5 pb-4 sm:p-6 sm:pb-4">
            <div class="flex items-center mb-4">
              <PrinterIcon class="h-8 w-8 text-gray-600" />
              <h3 class="ml-3 text-lg font-medium text-gray-900">
                {{ selectedPrinter.name }}
              </h3>
            </div>
            
            <div class="space-y-4">
              <!-- Basic Info -->
              <div>
                <h4 class="text-sm font-medium text-gray-900 mb-2">Basic Information</h4>
                <dl class="grid grid-cols-1 gap-2 text-sm">
                  <div class="flex justify-between">
                    <dt class="text-gray-600">System Name:</dt>
                    <dd class="text-gray-900">{{ selectedPrinter.systemName }}</dd>
                  </div>
                  <div class="flex justify-between">
                    <dt class="text-gray-600">Status:</dt>
                    <dd>
                      <span
                        :class="[
                          'inline-flex items-center px-2 py-1 rounded-full text-xs font-medium',
                          getStatusBadgeClass(selectedPrinter.status),
                        ]"
                      >
                        {{ selectedPrinter.status }}
                      </span>
                    </dd>
                  </div>
                  <div class="flex justify-between">
                    <dt class="text-gray-600">Default:</dt>
                    <dd class="text-gray-900">{{ selectedPrinter.isDefault ? 'Yes' : 'No' }}</dd>
                  </div>
                  <div class="flex justify-between">
                    <dt class="text-gray-600">Last Seen:</dt>
                    <dd class="text-gray-900">
                      {{ new Date(selectedPrinter.lastSeen).toLocaleString() }}
                    </dd>
                  </div>
                </dl>
              </div>
              
              <!-- Capabilities -->
              <div>
                <h4 class="text-sm font-medium text-gray-900 mb-2">Capabilities</h4>
                <dl class="grid grid-cols-1 gap-2 text-sm">
                  <div class="flex justify-between">
                    <dt class="text-gray-600">Color Printing:</dt>
                    <dd class="text-gray-900">{{ selectedPrinter.capabilities.color ? 'Yes' : 'No' }}</dd>
                  </div>
                  <div class="flex justify-between">
                    <dt class="text-gray-600">Duplex Printing:</dt>
                    <dd class="text-gray-900">{{ selectedPrinter.capabilities.duplex ? 'Yes' : 'No' }}</dd>
                  </div>
                  <div class="flex justify-between">
                    <dt class="text-gray-600">Max Resolution:</dt>
                    <dd class="text-gray-900">{{ selectedPrinter.capabilities.maxResolution }}</dd>
                  </div>
                </dl>
              </div>
              
              <!-- Paper Sizes -->
              <div>
                <h4 class="text-sm font-medium text-gray-900 mb-2">Supported Paper Sizes</h4>
                <div class="flex flex-wrap gap-1">
                  <span
                    v-for="size in selectedPrinter.capabilities.paperSizes"
                    :key="size"
                    class="inline-block bg-gray-100 text-gray-800 text-xs px-2 py-1 rounded"
                  >
                    {{ size }}
                  </span>
                </div>
              </div>
            </div>
          </div>
          
          <div class="bg-gray-50 px-4 py-3 sm:px-6 sm:flex sm:flex-row-reverse">
            <button
              class="btn-secondary w-full sm:w-auto sm:ml-3"
              @click="closeDetails"
            >
              Close
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
