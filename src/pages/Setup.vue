<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { invoke } from "@tauri-apps/api/core";
import {
  ClipboardIcon,
  GlobeAltIcon,
  KeyIcon,
  PrinterIcon,
  ShieldCheckIcon,
} from "@heroicons/vue/24/outline";
import Badge from "../components/ui/Badge.vue";
import Button from "../components/ui/Button.vue";
import Card from "../components/ui/Card.vue";
import Input from "../components/ui/Input.vue";
import Select from "../components/ui/Select.vue";
import { useToast } from "../components/ui/toast/useToast";
import { useCorsStore } from "../stores/cors";
import { usePrinterStore } from "../stores/printers";
import type { Token } from "../types";

const router = useRouter();
const toast = useToast();
const corsStore = useCorsStore();
const printerStore = usePrinterStore();

const loading = ref(true);
const completing = ref(false);
const testingPrinter = ref(false);
const addingOrigin = ref(false);
const firstRun = ref(false);
const adminToken = ref("");
const origin = ref("");
const selectedPrinterId = ref("");

const onlinePrinters = computed(() => printerStore.onlinePrinters);

async function checkFirstRun(): Promise<void> {
  try {
    firstRun.value = await invoke<boolean>("get_first_run_status");
  } catch (error) {
    console.warn("First-run status unavailable outside Tauri:", error);
    firstRun.value = false;
  }
}

async function generateAdminToken(): Promise<void> {
  completing.value = true;
  try {
    const token = await invoke<Token>("complete_first_run");
    adminToken.value = token.token ?? "";
    firstRun.value = false;
    toast.success("Admin token generated");
  } catch (error) {
    console.error("Failed to complete setup:", error);
    toast.error("Failed to generate admin token");
  } finally {
    completing.value = false;
  }
}

async function copyAdminToken(): Promise<void> {
  if (!adminToken.value) return;
  try {
    await navigator.clipboard.writeText(adminToken.value);
    toast.success("Admin token copied");
  } catch (error) {
    console.error("Failed to copy admin token:", error);
    toast.error("Failed to copy admin token");
  }
}

async function addOrigin(): Promise<void> {
  if (!origin.value.trim()) {
    toast.warning("Enter an origin first");
    return;
  }

  addingOrigin.value = true;
  try {
    await corsStore.addDomain(origin.value.trim(), "First-run origin");
    toast.success("Origin added");
    origin.value = "";
  } catch (error) {
    console.error("Failed to add origin:", error);
    toast.error("Failed to add origin");
  } finally {
    addingOrigin.value = false;
  }
}

async function refreshPrinters(): Promise<void> {
  try {
    await printerStore.refreshPrinters();
    selectedPrinterId.value = printerStore.defaultPrinter?.id || onlinePrinters.value[0]?.id || "";
  } catch (error) {
    console.error("Failed to refresh printers:", error);
  }
}

async function testPrinter(): Promise<void> {
  if (!selectedPrinterId.value) return;

  testingPrinter.value = true;
  try {
    const ok = await printerStore.testPrint(selectedPrinterId.value);
    toast.push({
      type: ok ? "success" : "warning",
      message: ok ? "Test print sent" : "Test print failed",
    });
  } catch (error) {
    console.error("Test print failed:", error);
    toast.error("Test print failed");
  } finally {
    testingPrinter.value = false;
  }
}

function continueToApp(): void {
  void router.replace("/");
}

onMounted(async () => {
  loading.value = true;
  await Promise.all([checkFirstRun(), refreshPrinters(), corsStore.loadDomains().catch(() => undefined)]);
  loading.value = false;
});
</script>

<template>
  <div class="mx-auto grid min-h-screen w-full max-w-5xl place-items-center px-4 py-8">
    <div class="w-full space-y-6">
      <div class="text-center">
        <img src="../assets/logo.svg" alt="" class="mx-auto h-16 w-16" />
        <h1 class="mt-4 text-2xl font-semibold text-[var(--text-strong)]">Print My Bridge Setup</h1>
        <p class="mt-2 text-sm text-[var(--muted)]">Create the first admin token and verify the local bridge.</p>
      </div>

      <div class="grid grid-cols-1 gap-5 lg:grid-cols-3">
        <Card class="p-5 lg:col-span-3">
          <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
            <div class="flex items-start gap-3">
              <ShieldCheckIcon class="mt-1 h-6 w-6 text-brand-600 dark:text-brand-300" aria-hidden="true" />
              <div>
                <h2 class="text-base font-semibold text-[var(--text-strong)]">First-run status</h2>
                <p class="mt-1 text-sm text-[var(--muted)]">
                  {{ firstRun ? "No admin token exists yet." : "Initial setup is complete." }}
                </p>
              </div>
            </div>
            <Badge :tone="firstRun ? 'warning' : 'success'">
              {{ firstRun ? "Action required" : "Ready" }}
            </Badge>
          </div>
        </Card>

        <Card class="p-5">
          <div class="space-y-4">
            <div class="flex items-center gap-3">
              <KeyIcon class="h-6 w-6 text-[var(--muted-strong)]" aria-hidden="true" />
              <h2 class="text-base font-semibold text-[var(--text-strong)]">Admin Token</h2>
            </div>

            <Button v-if="!adminToken" :loading="completing" :disabled="!firstRun || loading" @click="generateAdminToken">
              Generate Token
            </Button>

            <div v-if="adminToken" class="space-y-3">
              <label class="grid gap-2 text-sm font-medium text-[var(--text)]">
                Token
                <div class="flex gap-2">
                  <input
                    :value="adminToken"
                    readonly
                    class="min-w-0 flex-1 rounded-[var(--radius-control)] border border-[var(--border)] bg-[var(--surface)] px-3 py-2 font-mono text-sm text-[var(--text)]"
                  />
                  <Button variant="secondary" @click="copyAdminToken">
                    <ClipboardIcon class="h-4 w-4" aria-hidden="true" />
                    Copy
                  </Button>
                </div>
              </label>
              <p class="text-xs text-[var(--muted)]">This value is shown once.</p>
            </div>
          </div>
        </Card>

        <Card class="p-5">
          <div class="space-y-4">
            <div class="flex items-center gap-3">
              <GlobeAltIcon class="h-6 w-6 text-[var(--muted-strong)]" aria-hidden="true" />
              <h2 class="text-base font-semibold text-[var(--text-strong)]">First Origin</h2>
            </div>
            <Input v-model="origin" label="Origin" placeholder="https://app.example.com" />
            <Button variant="secondary" :loading="addingOrigin" @click="addOrigin">Add Origin</Button>
          </div>
        </Card>

        <Card class="p-5">
          <div class="space-y-4">
            <div class="flex items-center gap-3">
              <PrinterIcon class="h-6 w-6 text-[var(--muted-strong)]" aria-hidden="true" />
              <h2 class="text-base font-semibold text-[var(--text-strong)]">Printer Check</h2>
            </div>
            <Select v-if="onlinePrinters.length > 0" v-model="selectedPrinterId" label="Printer">
              <option v-for="printer in onlinePrinters" :key="printer.id" :value="printer.id">
                {{ printer.name }}
              </option>
            </Select>
            <p v-else class="text-sm text-[var(--muted)]">No online printers detected.</p>
            <div class="flex flex-wrap gap-2">
              <Button variant="secondary" @click="refreshPrinters">Refresh</Button>
              <Button :loading="testingPrinter" :disabled="!selectedPrinterId" @click="testPrinter">Test Print</Button>
            </div>
          </div>
        </Card>
      </div>

      <div class="flex justify-end">
        <Button :disabled="firstRun && !adminToken" @click="continueToApp">
          Continue
        </Button>
      </div>
    </div>
  </div>
</template>
