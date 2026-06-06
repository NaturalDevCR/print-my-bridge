<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { ArrowPathIcon } from "@heroicons/vue/24/outline";
import Badge from "../components/ui/Badge.vue";
import Button from "../components/ui/Button.vue";
import Input from "../components/ui/Input.vue";
import Select from "../components/ui/Select.vue";
import Table from "../components/ui/Table.vue";
import { useToast } from "../components/ui/toast/useToast";
import type { AuditEntry } from "../types";

type BadgeTone = "neutral" | "success" | "warning" | "danger" | "info" | "brand";

const toast = useToast();
const entries = ref<AuditEntry[]>([]);
const loading = ref(false);
const query = ref("");
const limit = ref("100");

const filteredEntries = computed(() => {
  const term = query.value.trim().toLowerCase();
  if (!term) return entries.value;

  return entries.value.filter((entry) => {
    return [entry.actor, entry.action, entry.detail ?? "", entry.ts]
      .join(" ")
      .toLowerCase()
      .includes(term);
  });
});

async function loadAuditLog(): Promise<void> {
  loading.value = true;

  try {
    entries.value = await invoke<AuditEntry[]>("get_audit_log", {
      limit: Number(limit.value),
    });
  } catch (error) {
    console.error("Failed to load audit log:", error);
    toast.error("Failed to load audit log. Please try again.");
  } finally {
    loading.value = false;
  }
}

function formatDate(value: string): string {
  return new Date(value).toLocaleString();
}

function actionTone(action: string): BadgeTone {
  if (action.startsWith("token.")) return "warning";
  if (action.startsWith("cors.")) return "brand";
  if (action.startsWith("print_job.")) return "success";
  if (action.startsWith("config.")) return "danger";
  if (action.startsWith("settings.")) return "info";
  return "neutral";
}

watch(limit, () => {
  loadAuditLog();
});

onMounted(loadAuditLog);
</script>

<template>
  <div class="space-y-6">
    <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
      <div>
        <h1 class="text-2xl font-semibold text-[var(--text-strong)]">Audit Log</h1>
        <p class="mt-1 text-sm text-[var(--muted)]">Review local security and configuration events.</p>
      </div>
      <Button variant="secondary" :loading="loading" :disabled="loading" @click="loadAuditLog">
        <ArrowPathIcon class="h-4 w-4" aria-hidden="true" />
        Refresh
      </Button>
    </div>

    <div class="grid grid-cols-1 gap-4 md:grid-cols-[1fr_180px]">
      <Input
        id="auditSearch"
        v-model="query"
        label="Filter"
        placeholder="Search actor, action, detail, or timestamp"
      />
      <Select id="auditLimit" v-model="limit" label="Rows">
        <option value="50">50 rows</option>
        <option value="100">100 rows</option>
        <option value="250">250 rows</option>
        <option value="500">500 rows</option>
      </Select>
    </div>

    <Table caption="Audit log entries">
      <template #header>
        <div class="flex flex-col gap-1 sm:flex-row sm:items-center sm:justify-between">
          <h2 class="text-base font-semibold text-[var(--text-strong)]">Recent Events</h2>
          <p class="text-sm text-[var(--muted)]">{{ filteredEntries.length }} shown of {{ entries.length }}</p>
        </div>
      </template>

      <thead class="bg-[var(--surface-muted)]">
        <tr>
          <th class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Timestamp</th>
          <th class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Actor</th>
          <th class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Action</th>
          <th class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-[var(--muted)]">Detail</th>
        </tr>
      </thead>
      <tbody class="divide-y divide-[var(--border)]">
        <tr v-if="loading">
          <td colspan="4" class="px-5 py-8 text-center text-sm text-[var(--muted)]">Loading audit log...</td>
        </tr>
        <tr v-else-if="filteredEntries.length === 0">
          <td colspan="4" class="px-5 py-8 text-center text-sm text-[var(--muted)]">No audit events found.</td>
        </tr>
        <template v-else>
          <tr v-for="entry in filteredEntries" :key="entry.id" class="hover:bg-[var(--surface-muted)]">
            <td class="whitespace-nowrap px-5 py-4 text-sm text-[var(--text)]">{{ formatDate(entry.ts) }}</td>
            <td class="px-5 py-4 text-sm font-medium text-[var(--text-strong)]">{{ entry.actor }}</td>
            <td class="px-5 py-4">
              <Badge :tone="actionTone(entry.action)">{{ entry.action }}</Badge>
            </td>
            <td class="max-w-xl px-5 py-4 text-sm text-[var(--muted)]">
              <span class="break-words">{{ entry.detail || "No detail" }}</span>
            </td>
          </tr>
        </template>
      </tbody>
    </Table>
  </div>
</template>
