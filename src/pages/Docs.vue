<script setup lang="ts">
import { computed, ref } from "vue";
import {
  ChevronDownIcon,
  ChevronRightIcon,
  DocumentTextIcon,
  PlayIcon,
} from "@heroicons/vue/24/outline";
import Badge from "../components/ui/Badge.vue";
import Button from "../components/ui/Button.vue";
import Card from "../components/ui/Card.vue";
import CodeBlock from "../components/ui/CodeBlock.vue";
import Input from "../components/ui/Input.vue";
import { useToast } from "../components/ui/toast/useToast";
import { useSystemStore } from "../stores/system";

const systemStore = useSystemStore();
const toast = useToast();

const selectedEndpoint = ref<string | null>(null);
const testToken = ref("");
const testResults = ref<Record<string, any>>({});
const testing = ref<Record<string, boolean>>({});

const javascriptExample = `const response = await fetch('http://localhost:8080/api/v1/print', {
  method: 'POST',
  headers: {
    'Authorization': 'Bearer YOUR_TOKEN',
    'Content-Type': 'application/json'
  },
  body: JSON.stringify({
    document: 'base64-encoded-document',
    documentType: 'pdf'
  })
});`;

const curlExample = `curl -X POST http://localhost:8080/api/v1/print \\
  -H "Authorization: Bearer YOUR_TOKEN" \\
  -H "Content-Type: application/json" \\
  -d '{"document":"base64-encoded-document","documentType":"pdf"}'`;

const apiEndpoints = [
  {
    id: "auth-validate",
    method: "POST",
    path: "/api/v1/auth/validate",
    title: "Validate Token",
    description: "Validate an API token and get permissions",
    requestBody: {
      token: "string (required) - API access token",
    },
    response: {
      valid: "boolean - Token validation status",
      permissions: "string[] - Array of granted permissions",
      expiresAt: "string - Token expiration timestamp (optional)",
    },
    example: {
      request: {
        token: "pk_live_abc123def456",
      },
      response: {
        valid: true,
        permissions: ["print", "query"],
        expiresAt: "2024-12-31T23:59:59Z",
      },
    },
  },
  {
    id: "printers-list",
    method: "GET",
    path: "/api/v1/printers",
    title: "List Printers",
    description: "Get all available printers",
    headers: {
      Authorization: "Bearer {token}",
    },
    response: {
      printers: "Printer[] - Array of available printers",
    },
    example: {
      response: {
        printers: [
          {
            id: "printer-1",
            name: "HP LaserJet Pro",
            status: "online",
            isDefault: true,
            capabilities: {
              color: false,
              duplex: true,
              paperSizes: ["A4", "Letter"],
              maxResolution: "1200x1200",
            },
          },
        ],
      },
    },
  },
  {
    id: "print-document",
    method: "POST",
    path: "/api/v1/print",
    title: "Print Document",
    description: "Submit a document for printing",
    headers: {
      Authorization: "Bearer {token}",
      "Content-Type": "application/json",
    },
    requestBody: {
      printerId: "string (optional) - Target printer ID, uses default if not specified",
      document: "string (required) - Base64 encoded document or URL",
      documentType: "string (required) - pdf, image, text, raw, or html (renderer required)",
      options: "object (optional) - Print options",
    },
    response: {
      jobId: "string - Unique print job identifier",
      status: "string - Initial job status",
      createdAt: "string - Job creation timestamp",
    },
    example: {
      request: {
        document: "data:application/pdf;base64,JVBERi0xLjQK...",
        documentType: "pdf",
        options: {
          copies: 1,
          orientation: "portrait",
          color: false,
        },
      },
      response: {
        jobId: "job-123",
        status: "pending",
        createdAt: "2024-01-15T10:30:00Z",
      },
    },
  },
  {
    id: "job-status",
    method: "GET",
    path: "/api/v1/jobs/{jobId}",
    title: "Get Job Status",
    description: "Get the status of a print job",
    headers: {
      Authorization: "Bearer {token}",
    },
    response: {
      jobId: "string - Print job identifier",
      status: "string - Current job status (queued/printing/completed/failed/cancelled)",
      progress: "number - Job progress percentage (0-100)",
      createdAt: "string - Job creation timestamp",
      completedAt: "string - Job completion timestamp (if completed)",
      errorMessage: "string - Error details (if failed)",
    },
    example: {
      response: {
        jobId: "job-123",
        status: "completed",
        progress: 100,
        createdAt: "2024-01-15T10:30:00Z",
        completedAt: "2024-01-15T10:30:45Z",
      },
    },
  },
  {
    id: "job-cancel",
    method: "DELETE",
    path: "/api/v1/jobs/{jobId}",
    title: "Cancel Job",
    description: "Cancel a pending or printing job",
    headers: {
      Authorization: "Bearer {token}",
    },
    response: {
      cancelled: "boolean - Whether job was successfully cancelled",
    },
    example: {
      response: {
        cancelled: true,
      },
    },
  },
];

const baseUrl = computed(() => `http://localhost:${systemStore.settings.serverPort}`);

function toggleEndpoint(endpointId: string): void {
  selectedEndpoint.value = selectedEndpoint.value === endpointId ? null : endpointId;
}

async function copyToClipboard(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    toast.success("Copied to clipboard");
  } catch (error) {
    console.error("Failed to copy to clipboard:", error);
    toast.error("Failed to copy to clipboard");
  }
}

async function testEndpoint(endpoint: any): Promise<void> {
  testing.value[endpoint.id] = true;
  try {
    let path = endpoint.path;
    const headers: Record<string, string> = {};
    if (endpoint.method !== "GET") headers["Content-Type"] = "application/json";
    if (endpoint.headers && testToken.value.trim()) {
      headers.Authorization = `Bearer ${testToken.value}`;
    }

    const options: RequestInit = {
      method: endpoint.method,
      headers,
    };

    if (endpoint.method !== "GET" && endpoint.requestBody) {
      const body = { ...(endpoint.example.request || {}) };
      if (typeof body.document === "string" && body.document.includes("base64,")) {
        body.document = body.document.split("base64,").pop();
      }
      options.body = JSON.stringify(body);
    }

    if (path.includes("{jobId}") || path.includes("{job_id}")) {
      try {
        const createRes = await fetch(`${baseUrl.value}/api/v1/print`, {
          method: "POST",
          headers,
          body: JSON.stringify({
            document: (endpoint.example.request?.document || "").toString().includes("base64,")
              ? (endpoint.example.request?.document || "").toString().split("base64,").pop()
              : (endpoint.example.request?.document || ""),
            documentType: endpoint.example.request?.documentType || endpoint.example.request?.document_type || "pdf",
            options: endpoint.example.request?.options || { copies: 1 },
          }),
        });
        const created = await createRes.json();
        const jobId = created?.data?.jobId || created?.data?.job_id || created?.jobId || created?.job_id;
        path = path.replace("{jobId}", jobId || "invalid").replace("{job_id}", jobId || "invalid");
      } catch (_) {
        path = path.replace("{jobId}", "invalid").replace("{job_id}", "invalid");
      }
    }

    const response = await fetch(`${baseUrl.value}${path}`, options);
    const text = await response.text();
    let data: any = null;
    try {
      data = text ? JSON.parse(text) : null;
    } catch (_) {
      data = text;
    }

    testResults.value[endpoint.id] = {
      status: response.status,
      statusText: response.statusText,
      data,
    };
  } catch (error) {
    testResults.value[endpoint.id] = {
      error: error instanceof Error ? error.message : "Unknown error",
    };
  } finally {
    testing.value[endpoint.id] = false;
  }
}

function getMethodTone(method: string): "neutral" | "success" | "warning" | "danger" | "info" {
  const tones = {
    GET: "info",
    POST: "success",
    PUT: "warning",
    DELETE: "danger",
  } as const;
  return tones[method as keyof typeof tones] || "neutral";
}

function getResultTone(result: any): "success" | "danger" {
  return result?.status && result.status < 400 ? "success" : "danger";
}

function formatJson(obj: any): string {
  return JSON.stringify(obj, null, 2);
}
</script>

<template>
  <div class="space-y-6">
    <div class="flex flex-col gap-4 xl:flex-row xl:items-start xl:justify-between">
      <div>
        <h1 class="text-2xl font-semibold text-[var(--text-strong)]">API Documentation</h1>
        <p class="mt-1 text-sm text-[var(--muted)]">Interactive reference for the local API.</p>
      </div>
      <Card class="px-4 py-3">
        <p class="text-sm text-[var(--muted)]">
          <span class="font-semibold text-[var(--text-strong)]">Base URL:</span>
          <code class="rounded bg-[var(--surface-muted)] px-2 py-1 font-mono text-[var(--text)]">{{ baseUrl }}</code>
        </p>
      </Card>
    </div>

    <Card>
      <div class="border-b border-[var(--border)] px-5 py-4">
        <h2 class="text-base font-semibold text-[var(--text-strong)]">API Testing</h2>
      </div>
      <div class="grid grid-cols-1 gap-4 p-5 lg:grid-cols-[1fr_auto] lg:items-end">
        <Input id="testToken" v-model="testToken" type="password" label="API Token" placeholder="Enter your API token..." />
        <p class="pb-2 text-xs text-[var(--muted)]">
          Get tokens from the
          <router-link to="/tokens" class="font-medium text-brand-700 hover:text-brand-800 dark:text-brand-300">
            Tokens page
          </router-link>
        </p>
      </div>
    </Card>

    <div class="space-y-4">
      <Card v-for="endpoint in apiEndpoints" :key="endpoint.id" class="overflow-hidden">
        <button
          class="flex w-full flex-col gap-3 border-b border-[var(--border)] px-5 py-4 text-left transition-colors hover:bg-[var(--surface-muted)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--ring)] sm:flex-row sm:items-center sm:justify-between"
          @click="toggleEndpoint(endpoint.id)"
        >
          <span class="min-w-0">
            <span class="flex flex-wrap items-center gap-3">
              <Badge :tone="getMethodTone(endpoint.method)">{{ endpoint.method }}</Badge>
              <code class="font-mono text-sm text-[var(--text-strong)]">{{ endpoint.path }}</code>
              <span class="text-base font-semibold text-[var(--text-strong)]">{{ endpoint.title }}</span>
            </span>
            <span class="mt-2 block text-sm text-[var(--muted)]">{{ endpoint.description }}</span>
          </span>

          <span class="flex items-center gap-2">
            <Button size="sm" :loading="testing[endpoint.id]" @click.stop="testEndpoint(endpoint)">
              <PlayIcon class="h-4 w-4" aria-hidden="true" />
              Test
            </Button>
            <Badge v-if="testResults[endpoint.id] && !testing[endpoint.id]" :tone="getResultTone(testResults[endpoint.id])">
              {{ testResults[endpoint.id].status || 'Error' }}
            </Badge>
            <component
              :is="selectedEndpoint === endpoint.id ? ChevronDownIcon : ChevronRightIcon"
              class="h-5 w-5 text-[var(--muted)]"
              aria-hidden="true"
            />
          </span>
        </button>

        <div v-if="selectedEndpoint === endpoint.id" class="bg-[var(--surface-muted)] p-5">
          <div class="grid grid-cols-1 gap-5 xl:grid-cols-2">
            <div class="space-y-4">
              <h3 class="text-sm font-semibold text-[var(--text-strong)]">Request</h3>

              <CodeBlock v-if="endpoint.headers" :code="formatJson(endpoint.headers)" language="headers" @copy="copyToClipboard" />

              <div v-if="endpoint.requestBody" class="rounded-[var(--radius-card)] border border-[var(--border)] bg-[var(--surface)] p-4">
                <h4 class="mb-3 text-sm font-semibold text-[var(--text-strong)]">Request Body</h4>
                <dl class="space-y-2">
                  <div v-for="(desc, field) in endpoint.requestBody" :key="field">
                    <dt class="font-mono text-sm text-[var(--text-strong)]">{{ field }}</dt>
                    <dd class="ml-4 text-xs text-[var(--muted)]">{{ desc }}</dd>
                  </div>
                </dl>
              </div>

              <CodeBlock v-if="endpoint.example.request" :code="formatJson(endpoint.example.request)" language="json" @copy="copyToClipboard" />
            </div>

            <div class="space-y-4">
              <h3 class="text-sm font-semibold text-[var(--text-strong)]">Response</h3>

              <div class="rounded-[var(--radius-card)] border border-[var(--border)] bg-[var(--surface)] p-4">
                <h4 class="mb-3 text-sm font-semibold text-[var(--text-strong)]">Response Schema</h4>
                <dl class="space-y-2">
                  <div v-for="(desc, field) in endpoint.response" :key="field">
                    <dt class="font-mono text-sm text-[var(--text-strong)]">{{ field }}</dt>
                    <dd class="ml-4 text-xs text-[var(--muted)]">{{ desc }}</dd>
                  </div>
                </dl>
              </div>

              <CodeBlock :code="formatJson(endpoint.example.response)" language="json" @copy="copyToClipboard" />

              <div v-if="testResults[endpoint.id]" class="space-y-2">
                <h4 class="text-sm font-semibold text-[var(--text-strong)]">Test Results</h4>
                <div
                  v-if="testResults[endpoint.id].error"
                  class="rounded-[var(--radius-card)] border border-red-500/25 bg-red-500/10 p-4 text-sm text-red-900 dark:text-red-200"
                >
                  {{ testResults[endpoint.id].error }}
                </div>
                <div v-else class="space-y-2">
                  <Badge :tone="getResultTone(testResults[endpoint.id])">
                    {{ testResults[endpoint.id].status }} {{ testResults[endpoint.id].statusText }}
                  </Badge>
                  <CodeBlock :code="formatJson(testResults[endpoint.id].data)" language="json" @copy="copyToClipboard" />
                </div>
              </div>
            </div>
          </div>
        </div>
      </Card>
    </div>

    <Card>
      <div class="border-b border-[var(--border)] px-5 py-4">
        <h2 class="text-base font-semibold text-[var(--text-strong)]">Authentication</h2>
      </div>
      <div class="space-y-5 p-5">
        <div class="rounded-[var(--radius-card)] border border-brand-500/20 bg-brand-500/10 p-4">
          <div class="flex items-start gap-3">
            <DocumentTextIcon class="mt-0.5 h-5 w-5 text-brand-600 dark:text-brand-300" aria-hidden="true" />
            <p class="text-sm leading-6 text-[var(--muted)]">
              API endpoints require Bearer tokens. Include your token in the Authorization header.
            </p>
          </div>
        </div>

        <div class="grid grid-cols-1 gap-4 xl:grid-cols-2">
          <CodeBlock :code="javascriptExample.replace('http://localhost:8080', baseUrl)" language="js" @copy="copyToClipboard" />
          <CodeBlock :code="curlExample.replace('http://localhost:8080', baseUrl)" language="sh" @copy="copyToClipboard" />
        </div>
      </div>
    </Card>

    <Card>
      <div class="border-b border-[var(--border)] px-5 py-4">
        <h2 class="text-base font-semibold text-[var(--text-strong)]">HTTP Status Codes</h2>
      </div>
      <div class="grid grid-cols-1 gap-6 p-5 md:grid-cols-2">
        <div>
          <h3 class="mb-3 text-sm font-semibold text-[var(--text-strong)]">Success Codes</h3>
          <dl class="space-y-2 text-sm">
            <div class="flex justify-between gap-4">
              <dt class="font-mono text-emerald-600 dark:text-emerald-300">200</dt>
              <dd class="text-[var(--muted)]">Request successful</dd>
            </div>
            <div class="flex justify-between gap-4">
              <dt class="font-mono text-emerald-600 dark:text-emerald-300">201</dt>
              <dd class="text-[var(--muted)]">Resource created successfully</dd>
            </div>
          </dl>
        </div>

        <div>
          <h3 class="mb-3 text-sm font-semibold text-[var(--text-strong)]">Error Codes</h3>
          <dl class="space-y-2 text-sm">
            <div class="flex justify-between gap-4"><dt class="font-mono text-red-600 dark:text-red-300">400</dt><dd class="text-[var(--muted)]">Invalid request format</dd></div>
            <div class="flex justify-between gap-4"><dt class="font-mono text-red-600 dark:text-red-300">401</dt><dd class="text-[var(--muted)]">Invalid or missing token</dd></div>
            <div class="flex justify-between gap-4"><dt class="font-mono text-red-600 dark:text-red-300">403</dt><dd class="text-[var(--muted)]">Insufficient permissions</dd></div>
            <div class="flex justify-between gap-4"><dt class="font-mono text-red-600 dark:text-red-300">404</dt><dd class="text-[var(--muted)]">Resource not found</dd></div>
            <div class="flex justify-between gap-4"><dt class="font-mono text-red-600 dark:text-red-300">500</dt><dd class="text-[var(--muted)]">Internal server error</dd></div>
          </dl>
        </div>
      </div>
    </Card>
  </div>
</template>
