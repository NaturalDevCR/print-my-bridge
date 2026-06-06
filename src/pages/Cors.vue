<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  GlobeAltIcon,
  PlusIcon,
  TrashIcon,
  CheckCircleIcon,
  XCircleIcon,
  ExclamationTriangleIcon,
  DocumentArrowUpIcon,
  DocumentArrowDownIcon,
} from "@heroicons/vue/24/outline";
import { useCorsStore } from "../stores/cors";
import { useDialog } from "../components/ui/dialog/useDialog";
import { useToast } from "../components/ui/toast/useToast";
import type { CorsDomain } from "../types";

const corsStore = useCorsStore();
const toast = useToast();
const { confirm: confirmDialog, prompt: promptDialog } = useDialog();

const newDomain = ref('');
const bulkDomains = ref('');
const showBulkModal = ref(false);
const showImportModal = ref(false);
const importData = ref('');
const loading = ref(false);

/**
 * Add a new domain
 */
async function addDomain(): Promise<void> {
  if (!newDomain.value.trim()) {
    toast.warning('Please enter a domain');
    return;
  }
  
  try {
    await corsStore.addDomain(newDomain.value.trim());
    newDomain.value = '';
  } catch (error) {
    console.error('Failed to add domain:', error);
    toast.error('Failed to add domain. Please check the format and try again.');
  }
}

/**
 * Remove a domain
 */
async function removeDomain(domain: CorsDomain): Promise<void> {
  const confirmed = await confirmDialog({
    title: 'Remove domain',
    message: `Remove "${domain.domain}" from the CORS allowlist?`,
    confirmLabel: 'Remove',
    danger: true,
  });

  if (!confirmed) {
    return;
  }
  
  try {
    await corsStore.removeDomain(domain.id);
  } catch (error) {
    console.error('Failed to remove domain:', error);
    toast.error('Failed to remove domain. Please try again.');
  }
}

/**
 * Toggle domain status
 */
async function toggleDomain(domain: CorsDomain): Promise<void> {
  try {
    await corsStore.toggleDomain(domain.id);
  } catch (error) {
    console.error('Failed to toggle domain:', error);
    toast.error('Failed to update domain status. Please try again.');
  }
}

/**
 * Add multiple domains
 */
async function addBulkDomains(): Promise<void> {
  if (!bulkDomains.value.trim()) {
    toast.warning('Please enter domains');
    return;
  }
  
  const domains = bulkDomains.value
    .split('\n')
    .map(d => d.trim())
    .filter(d => d.length > 0);
  
  if (domains.length === 0) {
    toast.warning('No valid domains found');
    return;
  }
  
  loading.value = true;
  
  try {
    await corsStore.addMultipleDomains(domains);
    bulkDomains.value = '';
    showBulkModal.value = false;
    toast.success(`Successfully added ${domains.length} domains`);
  } catch (error) {
    console.error('Failed to add bulk domains:', error);
    toast.error('Some domains failed to add. Please check the format and try again.');
  } finally {
    loading.value = false;
  }
}

/**
 * Export configuration
 */
function exportConfiguration(): void {
  try {
    const config = corsStore.exportConfiguration();
    const blob = new Blob([config], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    
    const a = document.createElement('a');
    a.href = url;
    a.download = `cors-config-${new Date().toISOString().split('T')[0]}.json`;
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
    await corsStore.importConfiguration(importData.value);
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
 * Reset to defaults
 */
async function resetToDefaults(): Promise<void> {
  const confirmed = await confirmDialog({
    title: 'Reset CORS configuration',
    message: 'Reset to the default CORS configuration? This will remove all current domains.',
    confirmLabel: 'Reset',
    danger: true,
  });

  if (!confirmed) {
    return;
  }
  
  try {
    await corsStore.resetToDefaults();
    toast.success('Configuration reset to defaults');
  } catch (error) {
    console.error('Failed to reset configuration:', error);
    toast.error('Failed to reset configuration. Please try again.');
  }
}

/**
 * Test origin against CORS policy
 */
async function testOrigin(): Promise<void> {
  const origin = await promptDialog({
    title: 'Test origin',
    label: 'Origin',
    placeholder: 'https://example.com',
    required: true,
    confirmLabel: 'Test',
  });

  if (!origin) return;
  
  const allowed = corsStore.isOriginAllowed(origin);
  toast.push({
    type: allowed ? 'success' : 'warning',
    message: `Origin "${origin}" is ${allowed ? 'allowed' : 'blocked'} by current CORS policy.`,
  });
}

/**
 * Get domain status badge class
 */
function getDomainStatusClass(domain: CorsDomain): string {
  return domain.isActive
    ? 'bg-green-100 text-green-800'
    : 'bg-gray-100 text-gray-800';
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
onMounted(async () => {
  if (corsStore.domains.length === 0) {
    await corsStore.loadDomains();
  }
});
</script>

<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold text-gray-900">CORS Configuration</h1>
        <p class="text-gray-600">Manage Cross-Origin Resource Sharing (CORS) policies</p>
      </div>
      <div class="flex items-center space-x-2">
        <button
          class="btn-secondary flex items-center space-x-2"
          @click="testOrigin"
        >
          <CheckCircleIcon class="h-4 w-4" />
          <span>Test Origin</span>
        </button>
        <button
          class="btn-secondary flex items-center space-x-2"
          @click="showBulkModal = true"
        >
          <PlusIcon class="h-4 w-4" />
          <span>Bulk Add</span>
        </button>
      </div>
    </div>

    <!-- Statistics -->
    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
      <div class="card">
        <div class="flex items-center">
          <GlobeAltIcon class="h-8 w-8 text-blue-600" />
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-600">Total Domains</p>
            <p class="text-2xl font-bold text-gray-900">{{ corsStore.domainCount }}</p>
          </div>
        </div>
      </div>
      
      <div class="card">
        <div class="flex items-center">
          <CheckCircleIcon class="h-8 w-8 text-green-600" />
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-600">Active Domains</p>
            <p class="text-2xl font-bold text-gray-900">{{ corsStore.activeDomainCount }}</p>
          </div>
        </div>
      </div>
      
      <div class="card">
        <div class="flex items-center">
          <XCircleIcon class="h-8 w-8 text-gray-600" />
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-600">Inactive Domains</p>
            <p class="text-2xl font-bold text-gray-900">{{ corsStore.inactiveDomains.length }}</p>
          </div>
        </div>
      </div>
    </div>

    <!-- Add Domain Form -->
    <div class="card">
      <div class="px-6 py-4 border-b border-gray-200">
        <h3 class="text-lg font-medium text-gray-900">Add New Domain</h3>
      </div>
      
      <div class="p-6">
        <form @submit.prevent="addDomain" class="flex items-end space-x-4">
          <div class="flex-1">
            <label for="newDomain" class="block text-sm font-medium text-gray-700 mb-1">
              Domain or Origin
            </label>
            <input
              id="newDomain"
              v-model="newDomain"
              type="text"
              class="input-field"
              placeholder="e.g., example.com, *.example.com, https://app.example.com"
            />
            <p class="mt-1 text-xs text-gray-500">
              Supports wildcards (*.example.com) and specific origins (https://app.example.com)
            </p>
          </div>
          <button type="submit" class="btn-primary">
            Add Domain
          </button>
        </form>
      </div>
    </div>

    <!-- Domain List -->
    <div class="card">
      <div class="px-6 py-4 border-b border-gray-200 flex items-center justify-between">
        <h3 class="text-lg font-medium text-gray-900">Configured Domains</h3>
        <div class="flex items-center space-x-2">
          <button
            class="btn-secondary text-sm flex items-center space-x-1"
            @click="showImportModal = true"
          >
            <DocumentArrowUpIcon class="h-4 w-4" />
            <span>Import</span>
          </button>
          <button
            class="btn-secondary text-sm flex items-center space-x-1"
            @click="exportConfiguration"
          >
            <DocumentArrowDownIcon class="h-4 w-4" />
            <span>Export</span>
          </button>
          <button
            class="text-red-600 hover:text-red-700 text-sm font-medium"
            @click="resetToDefaults"
          >
            Reset to Defaults
          </button>
        </div>
      </div>
      
      <div v-if="corsStore.domains.length === 0" class="p-6 text-center">
        <GlobeAltIcon class="mx-auto h-12 w-12 text-gray-400" />
        <p class="mt-2 text-sm text-gray-500">No domains configured</p>
        <p class="text-xs text-gray-400">Add domains to control CORS access</p>
      </div>
      
      <div v-else class="divide-y divide-gray-200">
        <div
          v-for="domain in corsStore.domains"
          :key="domain.id"
          class="p-6 hover:bg-gray-50 transition-colors duration-200"
        >
          <div class="flex items-center justify-between">
            <div class="flex-1">
              <div class="flex items-center space-x-3">
                <h4 class="text-lg font-medium text-gray-900 font-mono">{{ domain.domain }}</h4>
                <span
                  :class="[
                    'inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium',
                    getDomainStatusClass(domain),
                  ]"
                >
                  <component
                    :is="domain.isActive ? CheckCircleIcon : XCircleIcon"
                    class="mr-1.5 h-3 w-3"
                  />
                  {{ domain.isActive ? 'Active' : 'Inactive' }}
                </span>
              </div>
              
              <p class="mt-1 text-sm text-gray-600">
                Added: {{ formatDate(domain.createdAt) }}
              </p>
            </div>
            
            <!-- Actions -->
            <div class="flex items-center space-x-2">
              <button
                :class="[
                  'text-sm font-medium px-3 py-1 rounded-md transition-colors duration-200',
                  domain.isActive
                    ? 'text-red-600 hover:text-red-700 hover:bg-red-50'
                    : 'text-green-600 hover:text-green-700 hover:bg-green-50',
                ]"
                @click="toggleDomain(domain)"
              >
                {{ domain.isActive ? 'Deactivate' : 'Activate' }}
              </button>
              
              <button
                class="text-red-600 hover:text-red-700 p-2 rounded-md hover:bg-red-50"
                @click="removeDomain(domain)"
              >
                <TrashIcon class="h-4 w-4" />
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- CORS Information -->
    <div class="card">
      <div class="px-6 py-4 border-b border-gray-200">
        <h3 class="text-lg font-medium text-gray-900">CORS Information</h3>
      </div>
      
      <div class="p-6 space-y-4">
        <div class="bg-blue-50 border border-blue-200 rounded-lg p-4">
          <div class="flex items-start">
            <GlobeAltIcon class="h-5 w-5 text-blue-400 mt-0.5" />
            <div class="ml-3">
              <p class="text-sm font-medium text-blue-800">
                About CORS Configuration
              </p>
              <p class="text-sm text-blue-700 mt-1">
                CORS (Cross-Origin Resource Sharing) controls which web origins can access your Print My Bridge API. 
                Only domains listed here will be able to make requests to your local printing service.
              </p>
            </div>
          </div>
        </div>
        
        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-sm">
          <div>
            <h4 class="font-medium text-gray-900 mb-2">Supported Formats:</h4>
            <ul class="space-y-1 text-gray-600">
              <li><code class="bg-gray-100 px-1 rounded">example.com</code> - Exact domain match</li>
              <li><code class="bg-gray-100 px-1 rounded">*.example.com</code> - Wildcard subdomain match</li>
              <li><code class="bg-gray-100 px-1 rounded">https://app.example.com</code> - Full origin match</li>
              <li><code class="bg-gray-100 px-1 rounded">localhost</code> - Local development</li>
              <li><code class="bg-gray-100 px-1 rounded">*</code> - Allow all origins (not recommended)</li>
            </ul>
          </div>
          
          <div>
            <h4 class="font-medium text-gray-900 mb-2">Security Notes:</h4>
            <ul class="space-y-1 text-gray-600">
              <li>• Only add trusted domains to prevent unauthorized access</li>
              <li>• Wildcards should be used carefully in production</li>
              <li>• localhost and 127.0.0.1 are automatically allowed for development</li>
              <li>• Inactive domains are ignored by the CORS policy</li>
            </ul>
          </div>
        </div>
      </div>
    </div>

    <!-- Bulk Add Modal -->
    <div
      v-if="showBulkModal"
      class="fixed inset-0 z-50 overflow-y-auto"
      @click="showBulkModal = false"
    >
      <div class="flex items-center justify-center min-h-screen pt-4 px-4 pb-20 text-center sm:block sm:p-0">
        <div class="fixed inset-0 bg-gray-500/75 transition-opacity"></div>
        
        <div
          class="inline-block align-bottom bg-white rounded-lg text-left overflow-hidden shadow-xl transform transition-all sm:my-8 sm:align-middle sm:max-w-lg sm:w-full"
          @click.stop
        >
          <form @submit.prevent="addBulkDomains">
            <div class="bg-white px-4 pt-5 pb-4 sm:p-6 sm:pb-4">
              <div class="flex items-center mb-4">
                <PlusIcon class="h-8 w-8 text-blue-600" />
                <h3 class="ml-3 text-lg font-medium text-gray-900">
                  Add Multiple Domains
                </h3>
              </div>
              
              <div>
                <label for="bulkDomains" class="block text-sm font-medium text-gray-700 mb-2">
                  Domains (one per line)
                </label>
                <textarea
                  id="bulkDomains"
                  v-model="bulkDomains"
                  rows="8"
                  class="input-field"
                  placeholder="example.com&#10;*.example.com&#10;https://app.example.com&#10;localhost:3000"
                ></textarea>
                <p class="mt-1 text-xs text-gray-500">
                  Enter one domain per line. Supports all formats mentioned above.
                </p>
              </div>
            </div>
            
            <div class="bg-gray-50 px-4 py-3 sm:px-6 sm:flex sm:flex-row-reverse">
              <button
                type="submit"
                :disabled="loading"
                class="btn-primary w-full sm:w-auto sm:ml-3"
              >
                {{ loading ? 'Adding...' : 'Add Domains' }}
              </button>
              <button
                type="button"
                class="btn-secondary w-full sm:w-auto mt-3 sm:mt-0"
                @click="showBulkModal = false"
              >
                Cancel
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>

    <!-- Import Modal -->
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
