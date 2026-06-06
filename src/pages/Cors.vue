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
import Badge from "../components/ui/Badge.vue";
import Button from "../components/ui/Button.vue";
import Card from "../components/ui/Card.vue";
import EmptyState from "../components/ui/EmptyState.vue";
import IconButton from "../components/ui/IconButton.vue";
import Input from "../components/ui/Input.vue";
import Modal from "../components/ui/Modal.vue";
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

function getDomainStatusTone(domain: CorsDomain): "neutral" | "success" {
  return domain.isActive ? "success" : "neutral";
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
    <div class="flex flex-col gap-4 lg:flex-row lg:items-start lg:justify-between">
      <div>
        <h1 class="text-2xl font-semibold text-[var(--text-strong)]">CORS Configuration</h1>
        <p class="mt-1 text-sm text-[var(--muted)]">Manage cross-origin access to the local API.</p>
      </div>
      <div class="flex flex-wrap gap-2">
        <Button variant="secondary" @click="testOrigin">
          <CheckCircleIcon class="h-4 w-4" aria-hidden="true" />
          Test Origin
        </Button>
        <Button variant="secondary" @click="showBulkModal = true">
          <PlusIcon class="h-4 w-4" aria-hidden="true" />
          Bulk Add
        </Button>
      </div>
    </div>

    <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <GlobeAltIcon class="h-8 w-8 text-[var(--muted-strong)]" aria-hidden="true" />
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Total Domains</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ corsStore.domainCount }}</p>
          </div>
        </div>
      </Card>
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <CheckCircleIcon class="h-8 w-8 text-emerald-500" aria-hidden="true" />
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Active Domains</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ corsStore.activeDomainCount }}</p>
          </div>
        </div>
      </Card>
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <XCircleIcon class="h-8 w-8 text-[var(--muted-strong)]" aria-hidden="true" />
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Inactive Domains</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ corsStore.inactiveDomains.length }}</p>
          </div>
        </div>
      </Card>
    </div>

    <Card>
      <div class="border-b border-[var(--border)] px-5 py-4">
        <h2 class="text-base font-semibold text-[var(--text-strong)]">Add New Domain</h2>
      </div>
      <form class="flex flex-col gap-4 p-5 lg:flex-row lg:items-end" @submit.prevent="addDomain">
        <Input
          id="newDomain"
          v-model="newDomain"
          class="flex-1"
          label="Domain or Origin"
          placeholder="example.com, *.example.com, https://app.example.com"
          hint="Supports wildcards and specific origins."
        />
        <Button type="submit">Add Domain</Button>
      </form>
    </Card>

    <Card>
      <div class="flex flex-col gap-3 border-b border-[var(--border)] px-5 py-4 lg:flex-row lg:items-center lg:justify-between">
        <h2 class="text-base font-semibold text-[var(--text-strong)]">Configured Domains</h2>
        <div class="flex flex-wrap gap-2">
          <Button size="sm" variant="secondary" @click="showImportModal = true">
            <DocumentArrowUpIcon class="h-4 w-4" aria-hidden="true" />
            Import
          </Button>
          <Button size="sm" variant="secondary" @click="exportConfiguration">
            <DocumentArrowDownIcon class="h-4 w-4" aria-hidden="true" />
            Export
          </Button>
          <Button size="sm" variant="danger" @click="resetToDefaults">Reset</Button>
        </div>
      </div>

      <div v-if="corsStore.domains.length === 0" class="p-5">
        <EmptyState title="No domains configured" description="Add domains to control CORS access.">
          <template #icon>
            <GlobeAltIcon class="h-6 w-6" aria-hidden="true" />
          </template>
        </EmptyState>
      </div>

      <div v-else class="divide-y divide-[var(--border)]">
        <div
          v-for="domain in corsStore.domains"
          :key="domain.id"
          class="p-5 transition-colors hover:bg-[var(--surface-muted)]"
        >
          <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
            <div class="min-w-0 flex-1">
              <div class="flex flex-wrap items-center gap-2">
                <h3 class="truncate font-mono text-base font-semibold text-[var(--text-strong)]">{{ domain.domain }}</h3>
                <Badge :tone="getDomainStatusTone(domain)">
                  <component :is="domain.isActive ? CheckCircleIcon : XCircleIcon" class="mr-1 h-3 w-3" aria-hidden="true" />
                  {{ domain.isActive ? 'Active' : 'Inactive' }}
                </Badge>
              </div>
              <p class="mt-1 text-sm text-[var(--muted)]">Added: {{ formatDate(domain.createdAt) }}</p>
            </div>

            <div class="flex flex-wrap gap-2">
              <Button size="sm" variant="secondary" @click="toggleDomain(domain)">
                {{ domain.isActive ? 'Deactivate' : 'Activate' }}
              </Button>
              <IconButton label="Remove domain" variant="ghost" size="sm" @click="removeDomain(domain)">
                <TrashIcon class="h-4 w-4 text-red-500" aria-hidden="true" />
              </IconButton>
            </div>
          </div>
        </div>
      </div>
    </Card>

    <Card>
      <div class="border-b border-[var(--border)] px-5 py-4">
        <h2 class="text-base font-semibold text-[var(--text-strong)]">CORS Information</h2>
      </div>

      <div class="space-y-5 p-5">
        <div class="rounded-[var(--radius-card)] border border-brand-500/20 bg-brand-500/10 p-4">
          <div class="flex items-start gap-3">
            <GlobeAltIcon class="mt-0.5 h-5 w-5 text-brand-600 dark:text-brand-300" aria-hidden="true" />
            <div>
              <p class="text-sm font-semibold text-[var(--text-strong)]">About CORS Configuration</p>
              <p class="mt-1 text-sm leading-6 text-[var(--muted)]">
                CORS controls which web origins can access the Print My Bridge API.
              </p>
            </div>
          </div>
        </div>

        <div class="grid grid-cols-1 gap-5 text-sm md:grid-cols-2">
          <div>
            <h3 class="mb-2 font-semibold text-[var(--text-strong)]">Supported Formats</h3>
            <ul class="space-y-2 text-[var(--muted)]">
              <li><code class="rounded bg-[var(--surface-muted)] px-1 font-mono">example.com</code> exact domain match</li>
              <li><code class="rounded bg-[var(--surface-muted)] px-1 font-mono">*.example.com</code> wildcard subdomain match</li>
              <li><code class="rounded bg-[var(--surface-muted)] px-1 font-mono">https://app.example.com</code> full origin match</li>
              <li><code class="rounded bg-[var(--surface-muted)] px-1 font-mono">localhost</code> local development</li>
              <li><code class="rounded bg-[var(--surface-muted)] px-1 font-mono">*</code> allow all origins</li>
            </ul>
          </div>

          <div>
            <h3 class="mb-2 font-semibold text-[var(--text-strong)]">Security Notes</h3>
            <ul class="space-y-2 text-[var(--muted)]">
              <li>Only add trusted domains.</li>
              <li>Use wildcards carefully in production.</li>
              <li>Localhost and 127.0.0.1 remain available for development.</li>
              <li>Inactive domains are ignored by policy checks.</li>
            </ul>
          </div>
        </div>
      </div>
    </Card>

    <Modal :open="showBulkModal" title="Add Multiple Domains" size="lg" @close="showBulkModal = false">
      <form class="space-y-4" @submit.prevent="addBulkDomains">
        <label class="grid gap-2 text-sm font-medium text-[var(--text)]" for="bulkDomains">
          Domains (one per line)
          <textarea
            id="bulkDomains"
            v-model="bulkDomains"
            rows="8"
            class="rounded-[var(--radius-control)] border border-[var(--border)] bg-[var(--surface)] px-3 py-2 text-sm text-[var(--text)] outline-none transition placeholder:text-[var(--muted)] focus:border-brand-500 focus:ring-2 focus:ring-[var(--ring)]"
            placeholder="example.com&#10;*.example.com&#10;https://app.example.com&#10;localhost:3000"
          />
          <span class="text-xs text-[var(--muted)]">Enter one domain per line.</span>
        </label>
      </form>
      <template #footer>
        <div class="flex justify-end gap-2">
          <Button variant="secondary" @click="showBulkModal = false">Cancel</Button>
          <Button :loading="loading" :disabled="loading" @click="addBulkDomains">Add Domains</Button>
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
          <Button :loading="loading" :disabled="loading" @click="importConfiguration">Import Configuration</Button>
        </div>
      </template>
    </Modal>
  </div>
</template>
