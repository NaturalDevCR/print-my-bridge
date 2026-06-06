<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import {
  KeyIcon,
  PlusIcon,
  TrashIcon,
  ArrowPathIcon,
  ClipboardIcon,
  ExclamationTriangleIcon,
} from "@heroicons/vue/24/outline";
import Badge from "../components/ui/Badge.vue";
import Button from "../components/ui/Button.vue";
import Card from "../components/ui/Card.vue";
import EmptyState from "../components/ui/EmptyState.vue";
import IconButton from "../components/ui/IconButton.vue";
import Input from "../components/ui/Input.vue";
import Modal from "../components/ui/Modal.vue";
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

function getTokenStatusTone(token: Token): "neutral" | "success" | "warning" | "danger" | "info" | "brand" {
  if (!token.isActive) {
    return "neutral";
  }
  
  const expiration = tokenStore.getTokenExpirationInfo(token);
  if (expiration.isExpired) {
    return "danger";
  }
  
  if (expiration.daysUntilExpiration && expiration.daysUntilExpiration <= 7) {
    return "warning";
  }
  
  return "success";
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
    <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
      <div>
        <h1 class="text-2xl font-semibold text-[var(--text-strong)]">API Tokens</h1>
        <p class="mt-1 text-sm text-[var(--muted)]">Manage API access for external applications.</p>
      </div>
      <Button @click="openCreateModal">
        <PlusIcon class="h-4 w-4" aria-hidden="true" />
        Create Token
      </Button>
    </div>

    <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <KeyIcon class="h-8 w-8 text-[var(--muted-strong)]" aria-hidden="true" />
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Total Tokens</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ tokenStore.tokenCount }}</p>
          </div>
        </div>
      </Card>
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <div class="grid h-8 w-8 place-items-center rounded-full bg-emerald-500/12">
            <span class="h-3 w-3 rounded-full bg-emerald-500" />
          </div>
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Active Tokens</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ tokenStore.activeTokenCount }}</p>
          </div>
        </div>
      </Card>
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <ExclamationTriangleIcon class="h-8 w-8 text-red-500" aria-hidden="true" />
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Expired Tokens</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ tokenStore.expiredTokens.length }}</p>
          </div>
        </div>
      </Card>
    </div>

    <Card>
      <div class="border-b border-[var(--border)] px-5 py-4">
        <h2 class="text-base font-semibold text-[var(--text-strong)]">API Tokens</h2>
      </div>

      <div v-if="tokenStore.tokens.length === 0" class="p-5">
        <EmptyState title="No API tokens created" description="Create a token before connecting external clients.">
          <template #icon>
            <KeyIcon class="h-6 w-6" aria-hidden="true" />
          </template>
          <Button @click="openCreateModal">Create Token</Button>
        </EmptyState>
      </div>

      <div v-else class="divide-y divide-[var(--border)]">
        <div
          v-for="token in tokenStore.tokens"
          :key="token.id"
          class="p-5 transition-colors hover:bg-[var(--surface-muted)]"
        >
          <div class="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
            <div class="min-w-0 flex-1">
              <div class="flex flex-wrap items-center gap-2">
                <h3 class="truncate text-base font-semibold text-[var(--text-strong)]">{{ token.name }}</h3>
                <Badge :tone="getTokenStatusTone(token)">{{ getTokenStatusText(token) }}</Badge>
              </div>

              <div class="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-sm text-[var(--muted)]">
                <span>Created: {{ formatDate(token.createdAt) }}</span>
                <span v-if="token.expiresAt">Expires: {{ formatDate(token.expiresAt) }}</span>
                <span v-else>Never expires</span>
              </div>

              <div class="mt-3 flex flex-wrap items-center gap-2">
                <span class="text-sm text-[var(--muted)]">Permissions:</span>
                <Badge v-for="permission in token.permissions" :key="permission" tone="brand">
                  {{ permission }}
                </Badge>
              </div>
            </div>

            <div class="flex flex-wrap gap-2">
              <Button size="sm" variant="secondary" @click="toggleTokenStatus(token)">
                {{ token.isActive ? 'Deactivate' : 'Activate' }}
              </Button>
              <Button size="sm" variant="secondary" @click="regenerateToken(token)">
                <ArrowPathIcon class="h-4 w-4" aria-hidden="true" />
                Regenerate
              </Button>
              <IconButton label="Delete token" variant="ghost" size="sm" @click="deleteToken(token)">
                <TrashIcon class="h-4 w-4 text-red-500" aria-hidden="true" />
              </IconButton>
            </div>
          </div>
        </div>
      </div>
    </Card>

    <Modal :open="showCreateModal" title="Create API Token" size="lg" @close="closeCreateModal">
      <form class="space-y-5" @submit.prevent="createToken">
        <Input
          id="tokenName"
          v-model="form.name"
          label="Token Name"
          placeholder="My Web App Token"
          required
        />

        <fieldset class="space-y-3">
          <legend class="text-sm font-semibold text-[var(--text-strong)]">Permissions</legend>
          <label
            v-for="permission in availablePermissions"
            :key="permission.id"
            class="flex cursor-pointer items-start gap-3 rounded-[var(--radius-control)] border border-[var(--border)] p-3 transition hover:bg-[var(--surface-muted)]"
          >
            <input
              v-model="form.permissions"
              type="checkbox"
              :value="permission.id"
              class="mt-1 h-4 w-4 rounded border-[var(--border-strong)] text-brand-600 focus:ring-[var(--ring)]"
            />
            <span class="min-w-0">
              <span class="block text-sm font-medium text-[var(--text-strong)]">{{ permission.name }}</span>
              <span class="block text-xs text-[var(--muted)]">{{ permission.description }}</span>
            </span>
          </label>
        </fieldset>

        <div class="space-y-3">
          <label class="inline-flex cursor-pointer items-center gap-2 text-sm font-medium text-[var(--text)]">
            <input
              v-model="form.neverExpires"
              type="checkbox"
              class="h-4 w-4 rounded border-[var(--border-strong)] text-brand-600 focus:ring-[var(--ring)]"
            />
            Never expires
          </label>

          <Input
            v-if="!form.neverExpires"
            id="expiresAt"
            v-model="form.expiresAt"
            type="datetime-local"
            label="Expiration Date"
          />
        </div>
      </form>

      <template #footer>
        <div class="flex justify-end gap-2">
          <Button variant="secondary" @click="closeCreateModal">Cancel</Button>
          <Button :loading="loading" :disabled="loading" @click="createToken">Create Token</Button>
        </div>
      </template>
    </Modal>

    <Modal
      :open="showTokenModal && Boolean(newlyCreatedToken)"
      title="Token Created Successfully"
      size="lg"
      @close="showTokenModal = false; newlyCreatedToken = null"
    >
      <div v-if="newlyCreatedToken" class="space-y-5">
        <div class="rounded-[var(--radius-card)] border border-amber-500/25 bg-amber-500/10 p-4 text-amber-900 dark:text-amber-200">
          <div class="flex items-start gap-3">
            <ExclamationTriangleIcon class="mt-0.5 h-5 w-5" aria-hidden="true" />
            <div>
              <p class="text-sm font-semibold">Save this token now.</p>
              <p class="mt-1 text-sm">This is the only time the full token will be shown.</p>
            </div>
          </div>
        </div>

        <label class="grid gap-2 text-sm font-medium text-[var(--text)]">
          Your API Token
          <div class="flex gap-2">
            <input
              :value="newlyCreatedToken.token"
              type="text"
              readonly
              class="min-w-0 flex-1 rounded-[var(--radius-control)] border border-[var(--border)] bg-[var(--surface)] px-3 py-2 font-mono text-sm text-[var(--text)]"
            />
            <Button variant="secondary" @click="copyToClipboard(newlyCreatedToken.token!)">
              <ClipboardIcon class="h-4 w-4" aria-hidden="true" />
              Copy
            </Button>
          </div>
        </label>

        <dl class="grid grid-cols-1 gap-3 text-sm sm:grid-cols-2">
          <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
            <dt class="text-[var(--muted)]">Token Name</dt>
            <dd class="mt-1 font-medium text-[var(--text-strong)]">{{ newlyCreatedToken.name }}</dd>
          </div>
          <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
            <dt class="text-[var(--muted)]">Expiration</dt>
            <dd class="mt-1 font-medium text-[var(--text-strong)]">
              {{ newlyCreatedToken.expiresAt ? formatDate(newlyCreatedToken.expiresAt) : 'Never' }}
            </dd>
          </div>
          <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3 sm:col-span-2">
            <dt class="text-[var(--muted)]">Permissions</dt>
            <dd class="mt-2 flex flex-wrap gap-2">
              <Badge v-for="permission in newlyCreatedToken.permissions" :key="permission" tone="brand">
                {{ permission }}
              </Badge>
            </dd>
          </div>
        </dl>
      </div>

      <template #footer>
        <div class="flex justify-end">
          <Button @click="showTokenModal = false; newlyCreatedToken = null">
            I've Saved the Token
          </Button>
        </div>
      </template>
    </Modal>
  </div>
</template>
