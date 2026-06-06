<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  ArrowPathIcon,
  CheckCircleIcon,
  ClockIcon,
  DocumentTextIcon,
  ExclamationTriangleIcon,
  PlusIcon,
  XCircleIcon,
} from "@heroicons/vue/24/outline";
import Badge from "../components/ui/Badge.vue";
import Button from "../components/ui/Button.vue";
import Card from "../components/ui/Card.vue";
import Checkbox from "../components/ui/Checkbox.vue";
import EmptyState from "../components/ui/EmptyState.vue";
import Input from "../components/ui/Input.vue";
import Modal from "../components/ui/Modal.vue";
import Select from "../components/ui/Select.vue";
import Spinner from "../components/ui/Spinner.vue";
import Table from "../components/ui/Table.vue";
import { useDialog } from "../components/ui/dialog/useDialog";
import { useToast } from "../components/ui/toast/useToast";
import { useJobStore } from "../stores/jobs";
import { usePrinterStore } from "../stores/printers";
import type { DocumentType } from "../types";

const jobStore = useJobStore();
const printerStore = usePrinterStore();
const toast = useToast();
const { confirm: confirmDialog } = useDialog();

const recentJobs = computed(() => jobStore.recentJobs);
const jobStats = computed(() => jobStore.jobStats);
const loading = computed(() => jobStore.loading);
const error = computed(() => jobStore.error);
const showCreateModal = ref(false);
const creatingJob = ref(false);
const selectedFileName = ref("");
const createForm = ref({
  printerId: "",
  documentType: "pdf" as DocumentType,
  document: "",
  copies: 1,
  paperSize: "Letter",
  duplex: false,
});

const statCards = computed(() => [
  { label: "Total Jobs", value: jobStats.value.total, icon: DocumentTextIcon, tone: "brand" },
  { label: "Active Jobs", value: jobStats.value.active, icon: ClockIcon, tone: "warning" },
  { label: "Completed", value: jobStats.value.completed, icon: CheckCircleIcon, tone: "success" },
  { label: "Failed", value: jobStats.value.failed, icon: XCircleIcon, tone: "danger" },
]);

function resetCreateForm(): void {
  createForm.value = {
    printerId: printerStore.defaultPrinter?.id || printerStore.onlinePrinters[0]?.id || "",
    documentType: "pdf",
    document: "",
    copies: 1,
    paperSize: "Letter",
    duplex: false,
  };
  selectedFileName.value = "";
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
    createForm.value.document = "";
    selectedFileName.value = "";
    return;
  }

  selectedFileName.value = file.name;
  const reader = new FileReader();
  reader.onload = () => {
    createForm.value.document = String(reader.result || "");
  };
  reader.readAsDataURL(file);
}

async function createJob(): Promise<void> {
  if (!createForm.value.printerId || !createForm.value.document) return;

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
    toast.success("Print job submitted");
    closeCreateModal();
    await refreshJobs();
  } catch (err) {
    console.error("Failed to create job:", err);
    toast.error("Failed to submit print job");
  } finally {
    creatingJob.value = false;
  }
}

function getPrinterName(printerId: string): string {
  const printer = printerStore.getPrinterById(printerId);
  return printer ? printer.name : "Unknown Printer";
}

function getStatusTone(status: string): "neutral" | "success" | "warning" | "danger" | "info" | "brand" {
  const tones = {
    pending: "warning",
    queued: "warning",
    printing: "brand",
    completed: "success",
    failed: "danger",
    cancelled: "neutral",
  } as const;
  return tones[status as keyof typeof tones] || "neutral";
}

function getProgressClass(status: string): string {
  const classes = {
    pending: "bg-amber-500",
    queued: "bg-amber-500",
    printing: "bg-brand-500",
    completed: "bg-emerald-500",
    failed: "bg-red-500",
    cancelled: "bg-[var(--muted)]",
  };
  return classes[status as keyof typeof classes] || "bg-[var(--muted)]";
}

function formatDate(dateString: string): string {
  return new Date(dateString).toLocaleString();
}

async function refreshJobs(): Promise<void> {
  try {
    await jobStore.loadJobs();
  } catch (err) {
    console.error("Failed to refresh jobs:", err);
    toast.error("Failed to refresh jobs");
  }
}

async function retryJob(jobId: string): Promise<void> {
  try {
    await jobStore.retryJob(jobId);
    toast.success("Job queued for retry");
  } catch (err) {
    console.error("Failed to retry job:", err);
    toast.error("Failed to retry job");
  }
}

async function cancelJob(jobId: string): Promise<void> {
  const confirmed = await confirmDialog({
    title: "Cancel print job",
    message: `Cancel job ${jobId.substring(0, 8)}?`,
    confirmLabel: "Cancel job",
    danger: true,
  });
  if (!confirmed) return;

  try {
    await jobStore.cancelJob(jobId);
    toast.success("Job cancelled");
  } catch (err) {
    console.error("Failed to cancel job:", err);
    toast.error("Failed to cancel job");
  }
}

async function deleteJob(jobId: string): Promise<void> {
  const confirmed = await confirmDialog({
    title: "Delete print job",
    message: `Delete job ${jobId.substring(0, 8)} from history?`,
    confirmLabel: "Delete",
    danger: true,
  });
  if (!confirmed) return;

  try {
    await jobStore.deleteJob(jobId);
    toast.success("Job deleted");
  } catch (err) {
    console.error("Failed to delete job:", err);
    toast.error("Failed to delete job");
  }
}

function clearError(): void {
  jobStore.clearError();
}

onMounted(async () => {
  await Promise.all([jobStore.loadJobs(), printerStore.refreshPrinters()]);
});
</script>

<template>
  <div class="space-y-6">
    <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
      <div>
        <h1 class="text-2xl font-semibold text-[var(--text-strong)]">Print Jobs</h1>
        <p class="mt-1 text-sm text-[var(--muted)]">Manage and monitor print activity.</p>
      </div>
      <Button :disabled="printerStore.onlinePrinters.length === 0" @click="openCreateModal">
        <PlusIcon class="h-4 w-4" aria-hidden="true" />
        New Print Job
      </Button>
    </div>

    <div class="grid grid-cols-1 gap-4 md:grid-cols-4">
      <Card v-for="stat in statCards" :key="stat.label" class="p-4">
        <div class="flex items-center gap-3">
          <div class="grid h-10 w-10 place-items-center rounded-[var(--radius-control)] bg-[var(--surface-muted)]">
            <component :is="stat.icon" class="h-5 w-5 text-[var(--muted-strong)]" aria-hidden="true" />
          </div>
          <div>
            <p class="text-sm font-medium text-[var(--muted)]">{{ stat.label }}</p>
            <p class="text-2xl font-semibold text-[var(--text-strong)]">{{ stat.value }}</p>
          </div>
        </div>
      </Card>
    </div>

    <Table caption="Recent print jobs">
      <template #header>
        <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div>
            <h2 class="text-base font-semibold text-[var(--text-strong)]">Recent Jobs</h2>
            <p class="mt-1 text-sm text-[var(--muted)]">{{ recentJobs.length }} visible job{{ recentJobs.length === 1 ? "" : "s" }}</p>
          </div>
          <Button variant="secondary" :loading="loading" @click="refreshJobs">
            <ArrowPathIcon class="h-4 w-4" aria-hidden="true" />
            Refresh
          </Button>
        </div>
      </template>

      <thead class="bg-[var(--surface-muted)]">
        <tr>
          <th class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Job ID</th>
          <th class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Document</th>
          <th class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Printer</th>
          <th class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Status</th>
          <th class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Progress</th>
          <th class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Created</th>
          <th class="px-5 py-3 text-right text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Actions</th>
        </tr>
      </thead>
      <tbody class="divide-y divide-[var(--border)] bg-[var(--surface)]">
        <tr v-for="job in recentJobs" :key="job.id" class="hover:bg-[var(--surface-muted)]">
          <td class="whitespace-nowrap px-5 py-4 font-mono text-sm text-[var(--text-strong)]">
            {{ job.id.substring(0, 8) }}
          </td>
          <td class="whitespace-nowrap px-5 py-4">
            <div class="flex items-center gap-3">
              <div class="grid h-9 w-9 place-items-center rounded-[var(--radius-control)] bg-[var(--surface-muted)]">
                <DocumentTextIcon class="h-4 w-4 text-[var(--muted-strong)]" aria-hidden="true" />
              </div>
              <div>
                <div class="text-sm font-medium text-[var(--text-strong)]">{{ job.documentType.toUpperCase() }}</div>
                <div class="text-xs text-[var(--muted)]">{{ job.options?.copies || 1 }} {{ job.options?.copies === 1 ? "copy" : "copies" }}</div>
              </div>
            </div>
          </td>
          <td class="whitespace-nowrap px-5 py-4 text-sm text-[var(--text)]">
            {{ getPrinterName(job.printerId) }}
          </td>
          <td class="whitespace-nowrap px-5 py-4">
            <Badge :tone="getStatusTone(job.status)">{{ job.status }}</Badge>
          </td>
          <td class="whitespace-nowrap px-5 py-4">
            <div class="flex items-center gap-2">
              <div class="h-2 w-20 overflow-hidden rounded-full bg-[var(--surface-muted)]">
                <div
                  :class="['h-full rounded-full transition-all duration-300', getProgressClass(job.status)]"
                  :style="{ width: `${job.progress}%` }"
                />
              </div>
              <span class="text-xs text-[var(--muted)]">{{ job.progress }}%</span>
            </div>
          </td>
          <td class="whitespace-nowrap px-5 py-4 text-sm text-[var(--muted)]">
            {{ formatDate(job.createdAt) }}
          </td>
          <td class="whitespace-nowrap px-5 py-4">
            <div class="flex justify-end gap-2">
              <Button v-if="job.status === 'failed'" size="sm" variant="secondary" @click="retryJob(job.id)">
                Retry
              </Button>
              <Button
                v-if="job.status === 'pending' || job.status === 'queued' || job.status === 'printing'"
                size="sm"
                variant="secondary"
                @click="cancelJob(job.id)"
              >
                Cancel
              </Button>
              <Button
                v-if="job.status === 'completed' || job.status === 'failed' || job.status === 'cancelled'"
                size="sm"
                variant="ghost"
                @click="deleteJob(job.id)"
              >
                Delete
              </Button>
            </div>
          </td>
        </tr>
      </tbody>

      <template v-if="recentJobs.length === 0" #footer>
        <EmptyState title="No print jobs" description="Create a job when at least one printer is online.">
          <template #icon>
            <DocumentTextIcon class="h-6 w-6" aria-hidden="true" />
          </template>
          <Button :disabled="printerStore.onlinePrinters.length === 0" @click="openCreateModal">
            New Print Job
          </Button>
        </EmptyState>
      </template>
    </Table>

    <div
      v-if="error"
      class="rounded-[var(--radius-card)] border border-red-500/25 bg-red-500/10 p-4 text-red-900 dark:text-red-200"
    >
      <div class="flex items-start gap-3">
        <ExclamationTriangleIcon class="mt-0.5 h-5 w-5" aria-hidden="true" />
        <div class="min-w-0 flex-1">
          <h3 class="text-sm font-semibold">Error</h3>
          <p class="mt-1 text-sm">{{ error }}</p>
        </div>
        <Button variant="ghost" size="sm" @click="clearError">Dismiss</Button>
      </div>
    </div>

    <Modal :open="showCreateModal" title="New Print Job" size="lg" @close="closeCreateModal">
      <form class="space-y-5" @submit.prevent="createJob">
        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <Select id="printer" v-model="createForm.printerId" label="Printer">
            <option v-for="printer in printerStore.onlinePrinters" :key="printer.id" :value="printer.id">
              {{ printer.name }}
            </option>
          </Select>

          <Select id="documentType" v-model="createForm.documentType" label="Document Type">
            <option value="pdf">PDF</option>
            <option value="image">Image</option>
            <option value="text">Text</option>
            <option value="raw">Raw / ZPL / ESC-POS</option>
            <option value="html">HTML</option>
          </Select>
        </div>

        <label class="grid gap-1.5 text-sm font-medium text-[var(--text)]" for="document">
          Document
          <input
            id="document"
            type="file"
            class="rounded-[var(--radius-control)] border border-[var(--border)] bg-[var(--surface)] px-3 py-2 text-sm text-[var(--text)] file:mr-3 file:rounded-[var(--radius-control)] file:border-0 file:bg-[var(--surface-muted)] file:px-3 file:py-1.5 file:text-sm file:font-medium file:text-[var(--text)] focus:outline-none focus:ring-2 focus:ring-[var(--ring)]"
            @change="handleFileChange"
          />
          <span v-if="selectedFileName" class="text-xs text-[var(--muted)]">{{ selectedFileName }}</span>
        </label>

        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <Input
            id="copies"
            v-model.number="createForm.copies"
            label="Copies"
            type="number"
          />
          <Select id="paperSize" v-model="createForm.paperSize" label="Paper Size">
            <option value="Letter">Letter</option>
            <option value="A4">A4</option>
            <option value="Legal">Legal</option>
          </Select>
        </div>

        <Checkbox id="duplex" v-model="createForm.duplex" label="Duplex" />
      </form>

      <template #footer>
        <div class="flex justify-end gap-2">
          <Button variant="secondary" @click="closeCreateModal">Cancel</Button>
          <Button
            :loading="creatingJob"
            :disabled="creatingJob || !createForm.printerId || !createForm.document"
            @click="createJob"
          >
            <Spinner v-if="creatingJob" class="h-4 w-4" />
            Submit Job
          </Button>
        </div>
      </template>
    </Modal>
  </div>
</template>
