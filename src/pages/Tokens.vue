<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  KeyIcon,
  PlusIcon,
  TrashIcon,
  ArrowPathIcon,
  EyeIcon,
  EyeSlashIcon,
  ClipboardIcon,
  ExclamationTriangleIcon,
} from "@heroicons/vue/24/outline";
import { useTokenStore } from "../stores/tokens";
import { useDialog } from "../components/ui/dialog/useDialog";
import { useToast } from "../components/ui/toast/useToast";
import type { Token } from "../types";

const tokenStore = useTokenStore();
const toast = useToast();
const { confirm: confirmDialog } = useDialog();

const showCreateModal = ref(false);
const showTokenModal = ref(false);
const newlyCreatedToken = ref<Token | null>(null);
const loading = ref(false);

// Form data
const form = ref({
  name: '',
  permissions: [] as string[],
  expiresAt: '',
  neverExpires: false,
});

// Available permissions
const availablePermissions = [
  { id: 'print', name: 'Print Documents', description: 'Allow printing documents' },
  { id: 'query', name: 'Query Printers', description: 'Allow querying printer status and capabilities' },
  { id: 'admin', name: 'Admin Access', description: 'Full administrative access (use with caution)' },
];

/**
 * Reset form data
 */
function resetForm(): void {
  form.value = {
    name: '',
    permissions: [],
    expiresAt: '',
    neverExpires: false,
  };
}

/**
 * Open create token modal
 */
function openCreateModal(): void {
  resetForm();
  showCreateModal.value = true;
}

/**
 * Close create token modal
 */
function closeCreateModal(): void {
  showCreateModal.value = false;
  resetForm();
}

/**
 * Create new token
 */
async function createToken(): Promise<void> {
  if (!form.value.name.trim()) {
    toast.warning('Please enter a token name');
    return;
  }
  
  if (form.value.permissions.length === 0) {
    toast.warning('Please select at least one permission');
    return;
  }
  
  loading.value = true;
  
  try {
    // Convert expiresAt datetime to days from now
    let expiresInDays: number | undefined = undefined;
    if (!form.value.neverExpires && form.value.expiresAt) {
      const expirationDate = new Date(form.value.expiresAt);
      const now = new Date();
      const diffTime = expirationDate.getTime() - now.getTime();
      const diffDays = Math.ceil(diffTime / (1000 * 60 * 60 * 24));
      expiresInDays = Math.max(1, diffDays); // Ensure at least 1 day
    }
    
    const token = await tokenStore.createToken(
      form.value.name,
      form.value.permissions,
      expiresInDays
    );
    
    newlyCreatedToken.value = token;
    showCreateModal.value = false;
    showTokenModal.value = true;
    resetForm();
  } catch (error) {
    console.error('Failed to create token:', error);
    toast.error('Failed to create token. Please try again.');
  } finally {
    loading.value = false;
  }
}

/**
 * Delete token
 */
async function deleteToken(token: Token): Promise<void> {
  const confirmed = await confirmDialog({
    title: 'Delete token',
    message: `Delete the token "${token.name}"? This action cannot be undone.`,
    confirmLabel: 'Delete',
    danger: true,
  });

  if (!confirmed) {
    return;
  }
  
  try {
    await tokenStore.deleteToken(token.id);
    const stillExists = tokenStore.getTokenById(token.id);
    if (stillExists) {
      const idx = tokenStore.tokens.findIndex(t => t.id === token.id);
      if (idx !== -1) {
        tokenStore.tokens.splice(idx, 1);
      }
    }
  } catch (error) {
    console.error('Failed to delete token:', error);
    toast.error('Failed to delete token. Please try again.');
  }
}

/**
 * Regenerate token
 */
async function regenerateToken(token: Token): Promise<void> {
  const confirmed = await confirmDialog({
    title: 'Regenerate token',
    message: `Regenerate the token "${token.name}"? The old token will become invalid.`,
    confirmLabel: 'Regenerate',
  });

  if (!confirmed) {
    return;
  }
  
  try {
    const newToken = await tokenStore.regenerateToken(token.id);
    newlyCreatedToken.value = newToken;
    showTokenModal.value = true;
  } catch (error) {
    console.error('Failed to regenerate token:', error);
    toast.error('Failed to regenerate token. Please try again.');
  }
}

/**
 * Toggle token status
 */
async function toggleTokenStatus(token: Token): Promise<void> {
  try {
    await tokenStore.toggleTokenStatus(token.id);
  } catch (error) {
    console.error('Failed to toggle token status:', error);
    toast.error('Failed to update token status. Please try again.');
  }
}

/**
 * Copy token to clipboard
 */
async function copyToClipboard(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    toast.success('Token copied to clipboard');
  } catch (error) {
    console.error('Failed to copy to clipboard:', error);
    toast.error('Failed to copy token. Please copy it manually.');
  }
}

/**
 * Get token status badge class
 */
function getTokenStatusClass(token: Token): string {
  if (!token.isActive) {
    return 'bg-gray-100 text-gray-800';
  }
  
  const expiration = tokenStore.getTokenExpirationInfo(token);
  if (expiration.isExpired) {
    return 'bg-red-100 text-red-800';
  }
  
  if (expiration.daysUntilExpiration && expiration.daysUntilExpiration <= 7) {
    return 'bg-yellow-100 text-yellow-800';
  }
  
  return 'bg-green-100 text-green-800';
}

/**
 * Get token status text
 */
function getTokenStatusText(token: Token): string {
  if (!token.isActive) {
    return 'Inactive';
  }
  
  const expiration = tokenStore.getTokenExpirationInfo(token);
  if (expiration.isExpired) {
    return 'Expired';
  }
  
  if (expiration.daysUntilExpiration) {
    if (expiration.daysUntilExpiration <= 1) {
      return 'Expires today';
    } else if (expiration.daysUntilExpiration <= 7) {
      return `Expires in ${expiration.daysUntilExpiration} days`;
    }
  }
  
  return 'Active';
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
  if (tokenStore.tokens.length === 0) {
    await tokenStore.loadTokens();
  }
});
</script>

<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold text-gray-900">API Tokens</h1>
        <p class="text-gray-600">Manage API access tokens for external applications</p>
      </div>
      <button
        class="btn-primary flex items-center space-x-2"
        @click="openCreateModal"
      >
        <PlusIcon class="h-4 w-4" />
        <span>Create Token</span>
      </button>
    </div>

    <!-- Statistics -->
    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
      <div class="card">
        <div class="flex items-center">
          <KeyIcon class="h-8 w-8 text-blue-600" />
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-600">Total Tokens</p>
            <p class="text-2xl font-bold text-gray-900">{{ tokenStore.tokenCount }}</p>
          </div>
        </div>
      </div>
      
      <div class="card">
        <div class="flex items-center">
          <div class="h-8 w-8 bg-green-100 rounded-full flex items-center justify-center">
            <div class="h-3 w-3 bg-green-500 rounded-full"></div>
          </div>
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-600">Active Tokens</p>
            <p class="text-2xl font-bold text-gray-900">{{ tokenStore.activeTokenCount }}</p>
          </div>
        </div>
      </div>
      
      <div class="card">
        <div class="flex items-center">
          <ExclamationTriangleIcon class="h-8 w-8 text-red-600" />
          <div class="ml-3">
            <p class="text-sm font-medium text-gray-600">Expired Tokens</p>
            <p class="text-2xl font-bold text-gray-900">{{ tokenStore.expiredTokens.length }}</p>
          </div>
        </div>
      </div>
    </div>

    <!-- Token List -->
    <div class="card">
      <div class="px-6 py-4 border-b border-gray-200">
        <h3 class="text-lg font-medium text-gray-900">API Tokens</h3>
      </div>
      
      <div v-if="tokenStore.tokens.length === 0" class="p-6 text-center">
        <KeyIcon class="mx-auto h-12 w-12 text-gray-400" />
        <p class="mt-2 text-sm text-gray-500">No API tokens created yet</p>
        <p class="text-xs text-gray-400">Create your first token to start using the API</p>
      </div>
      
      <div v-else class="divide-y divide-gray-200">
        <div
          v-for="token in tokenStore.tokens"
          :key="token.id"
          class="p-6 hover:bg-gray-50 transition-colors duration-200"
        >
          <div class="flex items-center justify-between">
            <div class="flex-1">
              <div class="flex items-center space-x-3">
                <h4 class="text-lg font-medium text-gray-900">{{ token.name }}</h4>
                <span
                  :class="[
                    'inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium',
                    getTokenStatusClass(token),
                  ]"
                >
                  {{ getTokenStatusText(token) }}
                </span>
              </div>
              
              <div class="mt-2 space-y-1">
                <div class="flex items-center space-x-4 text-sm text-gray-600">
                  <span>Created: {{ formatDate(token.createdAt) }}</span>
                  <span v-if="token.expiresAt">
                    Expires: {{ formatDate(token.expiresAt) }}
                  </span>
                  <span v-else>Never expires</span>
                </div>
                
                <div class="flex items-center space-x-2">
                  <span class="text-sm text-gray-600">Permissions:</span>
                  <div class="flex space-x-1">
                    <span
                      v-for="permission in token.permissions"
                      :key="permission"
                      class="inline-block bg-blue-100 text-blue-800 text-xs px-2 py-1 rounded"
                    >
                      {{ permission }}
                    </span>
                  </div>
                </div>
              </div>
            </div>
            
            <!-- Actions -->
            <div class="flex items-center space-x-2">
              <button
                class="btn-secondary text-sm"
                @click="toggleTokenStatus(token)"
              >
                {{ token.isActive ? 'Deactivate' : 'Activate' }}
              </button>
              
              <button
                class="btn-secondary text-sm flex items-center space-x-1"
                @click="regenerateToken(token)"
              >
                <ArrowPathIcon class="h-4 w-4" />
                <span>Regenerate</span>
              </button>
              
              <button
                class="text-red-600 hover:text-red-700 p-2 rounded-md hover:bg-red-50"
                @click="deleteToken(token)"
              >
                <TrashIcon class="h-4 w-4" />
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Create Token Modal -->
    <div v-if="showCreateModal" class="fixed inset-0 z-50">
      <div class="absolute inset-0 bg-gray-500/75" @click="closeCreateModal"></div>
      <div class="relative z-50 flex items-center justify-center min-h-screen p-4">
        <div
          class="bg-white rounded-lg text-left overflow-hidden shadow-xl sm:max-w-lg w-full"
          @click.stop
        >
          <form @submit.prevent="createToken">
            <div class="bg-white px-4 pt-5 pb-4 sm:p-6 sm:pb-4">
              <div class="flex items-center mb-4">
                <KeyIcon class="h-8 w-8 text-blue-600" />
                <h3 class="ml-3 text-lg font-medium text-gray-900">
                  Create API Token
                </h3>
              </div>
              
              <div class="space-y-4">
                <!-- Token Name -->
                <div>
                  <label for="tokenName" class="block text-sm font-medium text-gray-700">
                    Token Name
                  </label>
                  <input
                    id="tokenName"
                    v-model="form.name"
                    type="text"
                    required
                    class="input-field mt-1"
                    placeholder="e.g., My Web App Token"
                  />
                </div>
                
                <!-- Permissions -->
                <div>
                  <label class="block text-sm font-medium text-gray-700 mb-2">
                    Permissions
                  </label>
                  <div class="space-y-2">
                    <label
                      v-for="permission in availablePermissions"
                      :key="permission.id"
                      class="flex items-start space-x-3 cursor-pointer"
                    >
                      <input
                        v-model="form.permissions"
                        type="checkbox"
                        :value="permission.id"
                        class="mt-1 h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                      />
                      <div class="flex-1">
                        <div class="text-sm font-medium text-gray-900">{{ permission.name }}</div>
                        <div class="text-xs text-gray-500">{{ permission.description }}</div>
                      </div>
                    </label>
                  </div>
                </div>
                
                <!-- Expiration -->
                <div>
                  <label class="flex items-center space-x-2 cursor-pointer">
                    <input
                      v-model="form.neverExpires"
                      type="checkbox"
                      class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                    />
                    <span class="text-sm font-medium text-gray-700">Never expires</span>
                  </label>
                  
                  <div v-if="!form.neverExpires" class="mt-2">
                    <label for="expiresAt" class="block text-sm font-medium text-gray-700">
                      Expiration Date
                    </label>
                    <input
                      id="expiresAt"
                      v-model="form.expiresAt"
                      type="datetime-local"
                      class="input-field mt-1"
                      :min="new Date().toISOString().slice(0, 16)"
                    />
                  </div>
                </div>
              </div>
            </div>
            
            <div class="bg-gray-50 px-4 py-3 sm:px-6 sm:flex sm:flex-row-reverse">
              <button
                type="submit"
                :disabled="loading"
                class="btn-primary w-full sm:w-auto sm:ml-3"
              >
                {{ loading ? 'Creating...' : 'Create Token' }}
              </button>
              <button
                type="button"
                class="btn-secondary w-full sm:w-auto mt-3 sm:mt-0"
                @click="closeCreateModal"
              >
                Cancel
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>

    <!-- Token Display Modal -->
    <div v-if="showTokenModal && newlyCreatedToken" class="fixed inset-0 z-50">
      <div class="absolute inset-0 bg-gray-500/75" @click="showTokenModal = false; newlyCreatedToken = null"></div>
      <div class="relative z-50 flex items-center justify-center min-h-screen p-4">
        <div
          class="bg-white rounded-lg text-left overflow-hidden shadow-xl sm:max-w-lg w-full"
        >
          <div class="bg-white px-4 pt-5 pb-4 sm:p-6 sm:pb-4">
            <div class="flex items-center mb-4">
              <div class="h-8 w-8 bg-green-100 rounded-full flex items-center justify-center">
                <KeyIcon class="h-5 w-5 text-green-600" />
              </div>
              <h3 class="ml-3 text-lg font-medium text-gray-900">
                Token Created Successfully
              </h3>
            </div>
            
            <div class="space-y-4">
              <div class="bg-yellow-50 border border-yellow-200 rounded-lg p-4">
                <div class="flex items-start">
                  <ExclamationTriangleIcon class="h-5 w-5 text-yellow-400 mt-0.5" />
                  <div class="ml-3">
                    <p class="text-sm font-medium text-yellow-800">
                      Important: Save this token now!
                    </p>
                    <p class="text-sm text-yellow-700">
                      This is the only time you'll be able to see the full token. Make sure to copy it to a secure location.
                    </p>
                  </div>
                </div>
              </div>
              
              <div>
                <label class="block text-sm font-medium text-gray-700 mb-2">
                  Your API Token
                </label>
                <div class="flex items-center space-x-2">
                  <input
                    :value="newlyCreatedToken.token"
                    type="text"
                    readonly
                    class="input-field flex-1 font-mono text-sm"
                  />
                  <button
                    class="btn-secondary flex items-center space-x-1"
                    @click="copyToClipboard(newlyCreatedToken.token!)"
                  >
                    <ClipboardIcon class="h-4 w-4" />
                    <span>Copy</span>
                  </button>
                </div>
              </div>
              
              <div class="text-sm text-gray-600">
                <p><strong>Token Name:</strong> {{ newlyCreatedToken.name }}</p>
                <p><strong>Permissions:</strong> {{ newlyCreatedToken.permissions.join(', ') }}</p>
                <p v-if="newlyCreatedToken.expiresAt">
                  <strong>Expires:</strong> {{ formatDate(newlyCreatedToken.expiresAt) }}
                </p>
                <p v-else><strong>Expiration:</strong> Never</p>
              </div>
            </div>
          </div>
          
          <div class="bg-gray-50 px-4 py-3 sm:px-6 sm:flex sm:flex-row-reverse">
            <button
              class="btn-primary w-full sm:w-auto"
              @click="showTokenModal = false; newlyCreatedToken = null"
            >
              I've Saved the Token
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
