<template>
  <div class="p-6">
    <!-- Header -->
    <div class="mb-6 flex items-start justify-between gap-4">
      <div>
        <h1 class="text-2xl font-bold text-gray-900 mb-2">Print Jobs</h1>
        <p class="text-gray-600">Manage and monitor your print jobs</p>
      </div>
      <button
        @click="openCreateModal"
        class="px-4 py-2 bg-green-600 text-white rounded-md hover:bg-green-700 disabled:opacity-50 disabled:cursor-not-allowed"
        :disabled="printerStore.onlinePrinters.length === 0"
      >
        New Print Job
      </button>
    </div>

    <!-- Stats Cards -->
    <div class="grid grid-cols-1 md:grid-cols-4 gap-4 mb-6">
      <div class="bg-white rounded-lg shadow p-4">
        <div class="flex items-center">
          <div class="p-2 bg-blue-100 rounded-lg">
            <svg class="w-6 h-6 text-blue-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
            </svg>
          </div>
          <div class="ml-4">
            <p class="text-sm font-medium text-gray-600">Total Jobs</p>
            <p class="text-2xl font-bold text-gray-900">{{ jobStats.total }}</p>
          </div>
        </div>
      </div>

      <div class="bg-white rounded-lg shadow p-4">
        <div class="flex items-center">
          <div class="p-2 bg-yellow-100 rounded-lg">
            <svg class="w-6 h-6 text-yellow-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
          </div>
          <div class="ml-4">
            <p class="text-sm font-medium text-gray-600">Active Jobs</p>
            <p class="text-2xl font-bold text-gray-900">{{ jobStats.active }}</p>
          </div>
        </div>
      </div>

      <div class="bg-white rounded-lg shadow p-4">
        <div class="flex items-center">
          <div class="p-2 bg-green-100 rounded-lg">
            <svg class="w-6 h-6 text-green-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" />
            </svg>
          </div>
          <div class="ml-4">
            <p class="text-sm font-medium text-gray-600">Completed</p>
            <p class="text-2xl font-bold text-gray-900">{{ jobStats.completed }}</p>
          </div>
        </div>
      </div>

      <div class="bg-white rounded-lg shadow p-4">
        <div class="flex items-center">
          <div class="p-2 bg-red-100 rounded-lg">
            <svg class="w-6 h-6 text-red-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
            </svg>
          </div>
          <div class="ml-4">
            <p class="text-sm font-medium text-gray-600">Failed</p>
            <p class="text-2xl font-bold text-gray-900">{{ jobStats.failed }}</p>
          </div>
        </div>
      </div>
    </div>

    <!-- Jobs Table -->
    <div class="bg-white rounded-lg shadow">
      <div class="px-6 py-4 border-b border-gray-200">
        <div class="flex items-center justify-between">
          <h2 class="text-lg font-medium text-gray-900">Recent Jobs</h2>
          <div class="flex space-x-2">
            <button
              @click="refreshJobs"
              :disabled="loading"
              class="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed"
            >
              <svg v-if="loading" class="animate-spin -ml-1 mr-2 h-4 w-4 text-white inline" fill="none" viewBox="0 0 24 24">
                <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
                <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
              </svg>
              {{ loading ? 'Refreshing...' : 'Refresh' }}
            </button>
          </div>
        </div>
      </div>

      <div class="overflow-x-auto">
        <table class="min-w-full divide-y divide-gray-200">
          <thead class="bg-gray-50">
            <tr>
              <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">Job ID</th>
              <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">Document</th>
              <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">Printer</th>
              <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">Status</th>
              <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">Progress</th>
              <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">Created</th>
              <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">Actions</th>
            </tr>
          </thead>
          <tbody class="bg-white divide-y divide-gray-200">
            <tr v-for="job in recentJobs" :key="job.id" class="hover:bg-gray-50">
              <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">
                {{ job.id.substring(0, 8) }}...
              </td>
              <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-900">
                <div class="flex items-center">
                  <div class="flex-shrink-0 h-8 w-8">
                    <div class="h-8 w-8 rounded-full bg-gray-200 flex items-center justify-center">
                      <svg class="w-4 h-4 text-gray-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
                      </svg>
                    </div>
                  </div>
                  <div class="ml-4">
                    <div class="text-sm font-medium text-gray-900">{{ job.documentType.toUpperCase() }}</div>
                    <div class="text-sm text-gray-500">{{ job.options?.copies || 1 }} {{ job.options?.copies === 1 ? 'copy' : 'copies' }}</div>
                  </div>
                </div>
              </td>
              <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-900">
                {{ getPrinterName(job.printerId) }}
              </td>
              <td class="px-6 py-4 whitespace-nowrap">
                <span :class="getStatusBadgeClass(job.status)" class="inline-flex px-2 py-1 text-xs font-semibold rounded-full">
                  {{ job.status }}
                </span>
              </td>
              <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-900">
                <div class="flex items-center">
                  <div class="w-16 bg-gray-200 rounded-full h-2 mr-2">
                    <div 
                      class="h-2 rounded-full transition-all duration-300"
                      :class="getProgressBarClass(job.status)"
                      :style="{ width: job.progress + '%' }"
                    ></div>
                  </div>
                  <span class="text-xs text-gray-500">{{ job.progress }}%</span>
                </div>
              </td>
              <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                {{ formatDate(job.createdAt) }}
              </td>
              <td class="px-6 py-4 whitespace-nowrap text-sm font-medium">
                <div class="flex space-x-2">
                  <button
                    v-if="job.status === 'failed'"
                    @click="retryJob(job.id)"
                    class="text-blue-600 hover:text-blue-900"
                  >
                    Retry
                  </button>
                  <button
                    v-if="job.status === 'pending' || job.status === 'queued' || job.status === 'printing'"
                    @click="cancelJob(job.id)"
                    class="text-red-600 hover:text-red-900"
                  >
                    Cancel
                  </button>
                  <button
                    v-if="job.status === 'completed' || job.status === 'failed' || job.status === 'cancelled'"
                    @click="deleteJob(job.id)"
                    class="text-red-600 hover:text-red-900"
                  >
                    Delete
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <!-- Empty State -->
      <div v-if="recentJobs.length === 0" class="text-center py-12">
        <svg class="mx-auto h-12 w-12 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
        </svg>
        <h3 class="mt-2 text-sm font-medium text-gray-900">No print jobs</h3>
        <p class="mt-1 text-sm text-gray-500">Get started by creating your first print job.</p>
        <button
          @click="openCreateModal"
          :disabled="printerStore.onlinePrinters.length === 0"
          class="mt-4 px-4 py-2 bg-green-600 text-white rounded-md hover:bg-green-700 disabled:opacity-50 disabled:cursor-not-allowed"
        >
          New Print Job
        </button>
      </div>
    </div>

    <!-- Create Job Modal -->
    <div v-if="showCreateModal" class="fixed inset-0 z-50 flex items-center justify-center bg-gray-900/50 p-4">
      <div class="w-full max-w-lg rounded-lg bg-white shadow-xl">
        <form @submit.prevent="createJob">
          <div class="border-b border-gray-200 px-6 py-4">
            <h2 class="text-lg font-medium text-gray-900">New Print Job</h2>
          </div>

          <div class="space-y-4 px-6 py-5">
            <div>
              <label class="block text-sm font-medium text-gray-700" for="printer">Printer</label>
              <select id="printer" v-model="createForm.printerId" class="mt-1 block w-full rounded-md border border-gray-300 px-3 py-2 text-sm">
                <option v-for="printer in printerStore.onlinePrinters" :key="printer.id" :value="printer.id">
                  {{ printer.name }}
                </option>
              </select>
            </div>

            <div>
              <label class="block text-sm font-medium text-gray-700" for="documentType">Document Type</label>
              <select id="documentType" v-model="createForm.documentType" class="mt-1 block w-full rounded-md border border-gray-300 px-3 py-2 text-sm">
                <option value="pdf">PDF</option>
                <option value="image">Image</option>
                <option value="text">Text</option>
                <option value="raw">Raw / ZPL / ESC-POS</option>
                <option value="html">HTML</option>
              </select>
            </div>

            <div>
              <label class="block text-sm font-medium text-gray-700" for="document">Document</label>
              <input id="document" type="file" class="mt-1 block w-full text-sm text-gray-700" @change="handleFileChange" />
              <p v-if="selectedFileName" class="mt-1 text-xs text-gray-500">{{ selectedFileName }}</p>
            </div>

            <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <div>
                <label class="block text-sm font-medium text-gray-700" for="copies">Copies</label>
                <input id="copies" v-model.number="createForm.copies" min="1" max="99" type="number" class="mt-1 block w-full rounded-md border border-gray-300 px-3 py-2 text-sm" />
              </div>
              <div>
                <label class="block text-sm font-medium text-gray-700" for="paperSize">Paper Size</label>
                <select id="paperSize" v-model="createForm.paperSize" class="mt-1 block w-full rounded-md border border-gray-300 px-3 py-2 text-sm">
                  <option value="Letter">Letter</option>
                  <option value="A4">A4</option>
                  <option value="Legal">Legal</option>
                </select>
              </div>
            </div>

            <label class="flex items-center gap-2 text-sm text-gray-700">
              <input v-model="createForm.duplex" type="checkbox" class="rounded border-gray-300 text-blue-600" />
              Duplex
            </label>
          </div>

          <div class="flex justify-end gap-3 border-t border-gray-200 px-6 py-4">
            <button type="button" class="rounded-md border border-gray-300 px-4 py-2 text-sm text-gray-700 hover:bg-gray-50" @click="closeCreateModal">
              Cancel
            </button>
            <button type="submit" :disabled="creatingJob || !createForm.printerId || !createForm.document" class="rounded-md bg-blue-600 px-4 py-2 text-sm text-white hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed">
              {{ creatingJob ? 'Submitting...' : 'Submit Job' }}
            </button>
          </div>
        </form>
      </div>
    </div>

    <!-- Error Message -->
    <div v-if="error" class="mt-4 bg-red-50 border border-red-200 rounded-md p-4">
      <div class="flex">
        <div class="flex-shrink-0">
          <svg class="h-5 w-5 text-red-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
        </div>
        <div class="ml-3">
          <h3 class="text-sm font-medium text-red-800">Error</h3>
          <div class="mt-2 text-sm text-red-700">
            <p>{{ error }}</p>
          </div>
          <div class="mt-4">
            <button
              @click="clearError"
              class="bg-red-100 px-2 py-1 text-sm text-red-800 rounded hover:bg-red-200"
            >
              Dismiss
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useJobStore } from '../stores/jobs';
import { usePrinterStore } from '../stores/printers';
import type { DocumentType } from '../types';

/**
 * Jobs page component for managing and monitoring print jobs
 */
const jobStore = useJobStore();
const printerStore = usePrinterStore();

// Computed properties
const jobs = computed(() => jobStore.jobs);
const recentJobs = computed(() => jobStore.recentJobs);
const jobStats = computed(() => jobStore.jobStats);
const loading = computed(() => jobStore.loading);
const error = computed(() => jobStore.error);
const showCreateModal = ref(false);
const creatingJob = ref(false);
const selectedFileName = ref('');
const createForm = ref({
  printerId: '',
  documentType: 'pdf' as DocumentType,
  document: '',
  copies: 1,
  paperSize: 'Letter',
  duplex: false,
});

function resetCreateForm(): void {
  createForm.value = {
    printerId: printerStore.defaultPrinter?.id || printerStore.onlinePrinters[0]?.id || '',
    documentType: 'pdf',
    document: '',
    copies: 1,
    paperSize: 'Letter',
    duplex: false,
  };
  selectedFileName.value = '';
}

function openCreateModal(): void {
  resetCreateForm();
  showCreateModal.value = true;
}

function closeCreateModal(): void {
  showCreateModal.value = false;
  resetCreateForm();
}

function handleFileChange(event: Event): void {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) {
    createForm.value.document = '';
    selectedFileName.value = '';
    return;
  }

  selectedFileName.value = file.name;
  const reader = new FileReader();
  reader.onload = () => {
    createForm.value.document = String(reader.result || '');
  };
  reader.readAsDataURL(file);
}

async function createJob(): Promise<void> {
  if (!createForm.value.printerId || !createForm.value.document) {
    return;
  }

  creatingJob.value = true;
  try {
    await jobStore.createJob({
      printerId: createForm.value.printerId,
      document: createForm.value.document,
      documentType: createForm.value.documentType,
      options: {
        copies: createForm.value.copies,
        paperSize: createForm.value.paperSize,
        duplex: createForm.value.duplex,
      },
    });
    closeCreateModal();
    await refreshJobs();
  } catch (err) {
    console.error('Failed to create job:', err);
  } finally {
    creatingJob.value = false;
  }
}

/**
 * Get printer name by ID
 */
function getPrinterName(printerId: string): string {
  const printer = printerStore.getPrinterById(printerId);
  return printer ? printer.name : 'Unknown Printer';
}

/**
 * Get status badge CSS classes
 */
function getStatusBadgeClass(status: string): string {
  const classes = {
    pending: 'bg-yellow-100 text-yellow-800',
    queued: 'bg-yellow-100 text-yellow-800',
    printing: 'bg-blue-100 text-blue-800',
    completed: 'bg-green-100 text-green-800',
    failed: 'bg-red-100 text-red-800',
    cancelled: 'bg-gray-100 text-gray-800'
  };
  return classes[status as keyof typeof classes] || 'bg-gray-100 text-gray-800';
}

/**
 * Get progress bar CSS classes
 */
function getProgressBarClass(status: string): string {
  const classes = {
    pending: 'bg-yellow-400',
    queued: 'bg-yellow-400',
    printing: 'bg-blue-400',
    completed: 'bg-green-400',
    failed: 'bg-red-400',
    cancelled: 'bg-gray-400'
  };
  return classes[status as keyof typeof classes] || 'bg-gray-400';
}

/**
 * Format date for display
 */
function formatDate(dateString: string): string {
  const date = new Date(dateString);
  return date.toLocaleString();
}

/**
 * Refresh jobs list
 */
async function refreshJobs(): Promise<void> {
  try {
    await jobStore.loadJobs();
  } catch (err) {
    console.error('Failed to refresh jobs:', err);
  }
}

/**
 * Retry a failed job
 */
async function retryJob(jobId: string): Promise<void> {
  try {
    await jobStore.retryJob(jobId);
  } catch (err) {
    console.error('Failed to retry job:', err);
  }
}

/**
 * Cancel an active job
 */
async function cancelJob(jobId: string): Promise<void> {
  try {
    await jobStore.cancelJob(jobId);
  } catch (err) {
    console.error('Failed to cancel job:', err);
  }
}

/**
 * Delete a job
 */
async function deleteJob(jobId: string): Promise<void> {
  try {
    await jobStore.deleteJob(jobId);
  } catch (err) {
    console.error('Failed to delete job:', err);
  }
}

/**
 * Clear error message
 */
function clearError(): void {
  jobStore.clearError();
}

// Load data on component mount
onMounted(async () => {
  await Promise.all([
    jobStore.loadJobs(),
    printerStore.refreshPrinters()
  ]);
});
</script>
