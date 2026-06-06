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
import Badge from "../components/ui/Badge.vue";
import Button from "../components/ui/Button.vue";
import Card from "../components/ui/Card.vue";
import EmptyState from "../components/ui/EmptyState.vue";
import Modal from "../components/ui/Modal.vue";
import Spinner from "../components/ui/Spinner.vue";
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

function getStatusTone(status: Printer['status']): "neutral" | "success" | "warning" | "danger" | "info" | "brand" {
  const tones = {
    online: "success",
    offline: "neutral",
    busy: "warning",
    error: "danger",
  } as const;
  return tones[status] || "neutral";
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
    <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
      <div>
        <h1 class="text-2xl font-semibold text-[var(--text-strong)]">Printer Management</h1>
        <p class="mt-1 text-sm text-[var(--muted)]">Manage and configure available printers.</p>
      </div>
      <Button :loading="loading" @click="refreshPrinters">
        <ArrowPathIcon class="h-4 w-4" aria-hidden="true" />
        Refresh Printers
      </Button>
    </div>

    <div class="grid grid-cols-1 gap-4 md:grid-cols-4">
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <PrinterIcon class="h-8 w-8 text-[var(--muted-strong)]" aria-hidden="true" />
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Total Printers</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ printerStore.printerCount }}</p>
          </div>
        </div>
      </Card>
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <CheckCircleIcon class="h-8 w-8 text-emerald-500" aria-hidden="true" />
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Online</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ printerStore.onlinePrinterCount }}</p>
          </div>
        </div>
      </Card>
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <StarIcon class="h-8 w-8 text-amber-500" aria-hidden="true" />
          <div class="min-w-0">
            <p class="text-sm font-medium text-[var(--muted)]">Default</p>
            <p class="truncate text-sm font-semibold text-[var(--text-strong)]">
              {{ printerStore.defaultPrinter?.name || 'None set' }}
            </p>
          </div>
        </div>
      </Card>
      <Card class="p-4">
        <div class="flex items-center gap-3">
          <ExclamationTriangleIcon class="h-8 w-8 text-red-500" aria-hidden="true" />
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">Issues</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">
              {{ printerStore.getPrintersByStatus('error').length }}
            </p>
          </div>
        </div>
      </Card>
    </div>

    <Card>
      <div class="border-b border-[var(--border)] px-5 py-4">
        <h2 class="text-base font-semibold text-[var(--text-strong)]">Available Printers</h2>
      </div>

      <div v-if="loading" class="grid place-items-center gap-3 p-8 text-center">
        <Spinner class="h-8 w-8" label="Loading printers" />
        <p class="text-sm text-[var(--muted)]">Loading printers...</p>
      </div>

      <div v-else-if="printerStore.printers.length === 0" class="p-5">
        <EmptyState title="No printers found" description="Make sure printers are connected and refresh the list.">
          <template #icon>
            <PrinterIcon class="h-6 w-6" aria-hidden="true" />
          </template>
          <Button variant="secondary" @click="refreshPrinters">Refresh</Button>
        </EmptyState>
      </div>

      <div v-else class="divide-y divide-[var(--border)]">
        <div
          v-for="printer in printerStore.printers"
          :key="printer.id"
          class="p-5 transition-colors hover:bg-[var(--surface-muted)]"
        >
          <div class="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
            <div class="flex min-w-0 items-start gap-4">
              <div class="grid h-12 w-12 flex-none place-items-center rounded-[var(--radius-control)] bg-[var(--surface-muted)]">
                <PrinterIcon class="h-6 w-6 text-[var(--muted-strong)]" aria-hidden="true" />
              </div>
              <div class="min-w-0 flex-1">
                <div class="flex flex-wrap items-center gap-2">
                  <h3 class="truncate text-base font-semibold text-[var(--text-strong)]">{{ printer.name }}</h3>
                  <StarSolidIcon v-if="printer.isDefault" class="h-5 w-5 text-amber-400" aria-label="Default printer" />
                  <Badge :tone="getStatusTone(printer.status)">
                    <component :is="statusIcons[printer.status]" class="mr-1 h-3 w-3" aria-hidden="true" />
                    {{ printer.status }}
                  </Badge>
                </div>
                <p class="mt-1 text-sm text-[var(--muted)]">{{ printer.systemName }}</p>
                <div class="mt-3 flex flex-wrap gap-2">
                  <Badge v-if="printer.capabilities.color" tone="info">Color</Badge>
                  <Badge v-if="printer.capabilities.duplex" tone="success">Duplex</Badge>
                  <Badge tone="neutral">{{ printer.capabilities.maxResolution }}</Badge>
                </div>
              </div>
            </div>

            <div class="flex flex-wrap gap-2">
              <Button size="sm" variant="secondary" @click="showPrinterDetails(printer)">Details</Button>
              <Button v-if="!printer.isDefault" size="sm" variant="secondary" @click="setDefaultPrinter(printer)">
                Set Default
              </Button>
              <Button
                size="sm"
                :loading="testingPrinter === printer.id"
                :disabled="testingPrinter === printer.id || printer.status === 'error'"
                @click="testPrinter(printer)"
              >
                <PlayIcon class="h-4 w-4" aria-hidden="true" />
                Test Print
              </Button>
            </div>
          </div>
        </div>
      </div>
    </Card>

    <Modal
      :open="showDetails && Boolean(selectedPrinter)"
      :title="selectedPrinter?.name || 'Printer details'"
      size="lg"
      @close="closeDetails"
    >
      <div v-if="selectedPrinter" class="space-y-5">
        <section>
          <h3 class="mb-3 text-sm font-semibold text-[var(--text-strong)]">Basic Information</h3>
          <dl class="grid grid-cols-1 gap-3 text-sm sm:grid-cols-2">
            <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
              <dt class="text-[var(--muted)]">System Name</dt>
              <dd class="mt-1 font-medium text-[var(--text-strong)]">{{ selectedPrinter.systemName }}</dd>
            </div>
            <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
              <dt class="text-[var(--muted)]">Status</dt>
              <dd class="mt-1"><Badge :tone="getStatusTone(selectedPrinter.status)">{{ selectedPrinter.status }}</Badge></dd>
            </div>
            <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
              <dt class="text-[var(--muted)]">Default</dt>
              <dd class="mt-1 font-medium text-[var(--text-strong)]">{{ selectedPrinter.isDefault ? 'Yes' : 'No' }}</dd>
            </div>
            <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
              <dt class="text-[var(--muted)]">Last Seen</dt>
              <dd class="mt-1 font-medium text-[var(--text-strong)]">{{ new Date(selectedPrinter.lastSeen).toLocaleString() }}</dd>
            </div>
          </dl>
        </section>

        <section>
          <h3 class="mb-3 text-sm font-semibold text-[var(--text-strong)]">Capabilities</h3>
          <dl class="grid grid-cols-1 gap-3 text-sm sm:grid-cols-3">
            <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
              <dt class="text-[var(--muted)]">Color Printing</dt>
              <dd class="mt-1 font-medium text-[var(--text-strong)]">{{ selectedPrinter.capabilities.color ? 'Yes' : 'No' }}</dd>
            </div>
            <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
              <dt class="text-[var(--muted)]">Duplex Printing</dt>
              <dd class="mt-1 font-medium text-[var(--text-strong)]">{{ selectedPrinter.capabilities.duplex ? 'Yes' : 'No' }}</dd>
            </div>
            <div class="rounded-[var(--radius-control)] bg-[var(--surface-muted)] p-3">
              <dt class="text-[var(--muted)]">Max Resolution</dt>
              <dd class="mt-1 font-medium text-[var(--text-strong)]">{{ selectedPrinter.capabilities.maxResolution }}</dd>
            </div>
          </dl>
        </section>

        <section>
          <h3 class="mb-3 text-sm font-semibold text-[var(--text-strong)]">Supported Paper Sizes</h3>
          <div class="flex flex-wrap gap-2">
            <Badge v-for="size in selectedPrinter.capabilities.paperSizes" :key="size" tone="neutral">{{ size }}</Badge>
          </div>
        </section>
      </div>

      <template #footer>
        <div class="flex justify-end">
          <Button variant="secondary" @click="closeDetails">Close</Button>
        </div>
      </template>
    </Modal>
  </div>
</template>
