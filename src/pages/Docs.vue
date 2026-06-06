<script setup lang="ts">
import { ref, computed } from "vue";
import {
  DocumentTextIcon,
  ClipboardIcon,
  PlayIcon,
  ChevronDownIcon,
  ChevronRightIcon,
} from "@heroicons/vue/24/outline";
import { useSystemStore } from "../stores/system";
import { useToast } from "../components/ui/toast/useToast";

const systemStore = useSystemStore();
const toast = useToast();

const selectedEndpoint = ref<string | null>(null);
const testToken = ref('');
const testResults = ref<Record<string, any>>({});
const testing = ref<Record<string, boolean>>({});

/**
 * API endpoints documentation
 */
const apiEndpoints = [
  {
    id: 'auth-validate',
    method: 'POST',
    path: '/api/auth/validate',
    title: 'Validate Token',
    description: 'Validate an API token and get permissions',
    requestBody: {
      token: 'string (required) - API access token'
    },
    response: {
      valid: 'boolean - Token validation status',
      permissions: 'string[] - Array of granted permissions',
      expires_at: 'string - Token expiration timestamp (optional)'
    },
    example: {
      request: {
        token: 'pk_live_abc123def456'
      },
      response: {
        valid: true,
        permissions: ['print', 'query'],
        expires_at: '2024-12-31T23:59:59Z'
      }
    }
  },
  {
    id: 'printers-list',
    method: 'GET',
    path: '/api/printers',
    title: 'List Printers',
    description: 'Get all available printers',
    headers: {
      'Authorization': 'Bearer {token}'
    },
    response: {
      printers: 'Printer[] - Array of available printers'
    },
    example: {
      response: {
        printers: [
          {
            id: 'printer-1',
            name: 'HP LaserJet Pro',
            status: 'online',
            is_default: true,
            capabilities: {
              color: false,
              duplex: true,
              paperSizes: ['A4', 'Letter'],
              maxResolution: '1200x1200'
            }
          }
        ]
      }
    }
  },
  {
    id: 'print-document',
    method: 'POST',
    path: '/api/print',
    title: 'Print Document',
    description: 'Submit a document for printing',
    headers: {
      'Authorization': 'Bearer {token}',
      'Content-Type': 'application/json'
    },
    requestBody: {
      printer_id: 'string (optional) - Target printer ID, uses default if not specified',
      document: 'string (required) - Base64 encoded document or URL',
      document_type: 'string (required) - Document type: pdf, html, image, text',
      options: 'object (optional) - Print options'
    },
    response: {
      job_id: 'string - Unique print job identifier',
      status: 'string - Initial job status',
      created_at: 'string - Job creation timestamp'
    },
    example: {
      request: {
        document: 'data:application/pdf;base64,JVBERi0xLjQK...',
        document_type: 'pdf',
        options: {
          copies: 1,
          orientation: 'portrait',
          color: false
        }
      },
      response: {
        job_id: 'job-123',
        status: 'pending',
        created_at: '2024-01-15T10:30:00Z'
      }
    }
  },
  {
    id: 'job-status',
    method: 'GET',
    path: '/api/jobs/{job_id}',
    title: 'Get Job Status',
    description: 'Get the status of a print job',
    headers: {
      'Authorization': 'Bearer {token}'
    },
    response: {
      job_id: 'string - Print job identifier',
      status: 'string - Current job status (pending/printing/completed/failed)',
      progress: 'number - Job progress percentage (0-100)',
      created_at: 'string - Job creation timestamp',
      completed_at: 'string - Job completion timestamp (if completed)',
      error_message: 'string - Error details (if failed)'
    },
    example: {
      response: {
        job_id: 'job-123',
        status: 'completed',
        progress: 100,
        created_at: '2024-01-15T10:30:00Z',
        completed_at: '2024-01-15T10:30:45Z'
      }
    }
  },
  {
    id: 'job-cancel',
    method: 'DELETE',
    path: '/api/jobs/{job_id}',
    title: 'Cancel Job',
    description: 'Cancel a pending or printing job',
    headers: {
      'Authorization': 'Bearer {token}'
    },
    response: {
      cancelled: 'boolean - Whether job was successfully cancelled'
    },
    example: {
      response: {
        cancelled: true
      }
    }
  }
];

/**
 * Base API URL
 */
const baseUrl = computed(() => {
  return `http://localhost:${systemStore.settings.serverPort}`;
});

/**
 * Toggle endpoint details
 */
function toggleEndpoint(endpointId: string): void {
  selectedEndpoint.value = selectedEndpoint.value === endpointId ? null : endpointId;
}

/**
 * Copy text to clipboard
 */
async function copyToClipboard(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    toast.success('Copied to clipboard');
  } catch (error) {
    console.error('Failed to copy to clipboard:', error);
    toast.error('Failed to copy to clipboard');
  }
}

/**
 * Test API endpoint
 */
async function testEndpoint(endpoint: any): Promise<void> {
  testing.value[endpoint.id] = true;
  try {
    let path = endpoint.path;
    const headers: Record<string, string> = {};
    if (endpoint.method !== 'GET') {
      headers['Content-Type'] = 'application/json';
    }
    if (endpoint.headers && testToken.value.trim()) {
      headers['Authorization'] = `Bearer ${testToken.value}`;
    }

    const options: RequestInit = {
      method: endpoint.method,
      headers,
    };

    if (endpoint.method !== 'GET' && endpoint.requestBody) {
      const body = { ...(endpoint.example.request || {}) };
      if (typeof body.document === 'string' && body.document.includes('base64,')) {
        body.document = body.document.split('base64,').pop();
      }
      options.body = JSON.stringify(body);
    }

    if (path.includes('{job_id}')) {
      try {
        const createRes = await fetch(`${baseUrl.value}/api/print`, {
          method: 'POST',
          headers,
          body: JSON.stringify({
            document: (endpoint.example.request?.document || '').toString().includes('base64,')
              ? (endpoint.example.request?.document || '').toString().split('base64,').pop()
              : (endpoint.example.request?.document || ''),
            document_type: endpoint.example.request?.document_type || 'pdf',
            options: endpoint.example.request?.options || { copies: 1 },
          }),
        });
        const created = await createRes.json();
        const jobId = created?.data?.job_id || created?.job_id;
        if (jobId) {
          path = path.replace('{job_id}', jobId);
        } else {
          path = path.replace('{job_id}', 'invalid');
        }
      } catch (_) {
        path = path.replace('{job_id}', 'invalid');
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
      error: error instanceof Error ? error.message : 'Unknown error',
    };
  } finally {
    testing.value[endpoint.id] = false;
  }
}

/**
 * Get method badge class
 */
function getMethodClass(method: string): string {
  const classes = {
    GET: 'bg-blue-100 text-blue-800',
    POST: 'bg-green-100 text-green-800',
    PUT: 'bg-yellow-100 text-yellow-800',
    DELETE: 'bg-red-100 text-red-800',
  };
  return classes[method as keyof typeof classes] || 'bg-gray-100 text-gray-800';
}

/**
 * Format JSON for display
 */
function formatJson(obj: any): string {
  return JSON.stringify(obj, null, 2);
}
</script>

<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold text-gray-900">API Documentation</h1>
        <p class="text-gray-600">Interactive documentation for the Print My Bridge API</p>
      </div>
      <div class="text-sm text-gray-600">
        <p><strong>Base URL:</strong> <code class="bg-gray-100 px-2 py-1 rounded">{{ baseUrl }}</code></p>
      </div>
    </div>

    <!-- API Testing -->
    <div class="card">
      <div class="px-6 py-4 border-b border-gray-200">
        <h3 class="text-lg font-medium text-gray-900">API Testing</h3>
      </div>
      
      <div class="p-6">
        <div class="flex items-center space-x-4">
          <div class="flex-1">
            <label for="testToken" class="block text-sm font-medium text-gray-700 mb-1">
              API Token (for testing authenticated endpoints)
            </label>
            <input
              id="testToken"
              v-model="testToken"
              type="password"
              class="input-field"
              placeholder="Enter your API token..."
            />
          </div>
          <div class="flex items-end">
            <p class="text-xs text-gray-500 mb-2">
              Get tokens from the <router-link to="/tokens" class="text-blue-600 hover:text-blue-700">Tokens page</router-link>
            </p>
          </div>
        </div>
      </div>
    </div>

    <!-- API Endpoints -->
    <div class="space-y-4">
      <div
        v-for="endpoint in apiEndpoints"
        :key="endpoint.id"
        class="card overflow-hidden"
      >
        <!-- Endpoint Header -->
        <div
          class="px-6 py-4 border-b border-gray-200 cursor-pointer hover:bg-gray-50 transition-colors duration-200"
          @click="toggleEndpoint(endpoint.id)"
        >
          <div class="flex items-center justify-between">
            <div class="flex items-center space-x-4">
              <span
                :class="[
                  'inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium',
                  getMethodClass(endpoint.method),
                ]"
              >
                {{ endpoint.method }}
              </span>
              <code class="text-sm font-mono text-gray-900">{{ endpoint.path }}</code>
              <h3 class="text-lg font-medium text-gray-900">{{ endpoint.title }}</h3>
            </div>
            
            <div class="flex items-center space-x-2">
              <button
                :disabled="testing[endpoint.id]"
                class="btn-primary text-sm flex items-center space-x-1"
                @click.stop="testEndpoint(endpoint)"
              >
                <PlayIcon class="h-4 w-4" />
                <span>{{ testing[endpoint.id] ? 'Testing...' : 'Test' }}</span>
              </button>
              <span v-if="testResults[endpoint.id] && !testing[endpoint.id]"
                :class="[
                  'inline-flex items-center px-2 py-1 rounded-full text-xs font-medium',
                  testResults[endpoint.id].status && testResults[endpoint.id].status < 400
                    ? 'bg-green-100 text-green-800'
                    : 'bg-red-100 text-red-800',
                ]"
              >
                {{ testResults[endpoint.id].status || 'Error' }}
              </span>
              
              <component
                :is="selectedEndpoint === endpoint.id ? ChevronDownIcon : ChevronRightIcon"
                class="h-5 w-5 text-gray-400"
              />
            </div>
          </div>
          
          <p class="mt-2 text-sm text-gray-600">{{ endpoint.description }}</p>
        </div>
        
        <!-- Endpoint Details -->
        <div v-if="selectedEndpoint === endpoint.id" class="p-6 bg-gray-50">
          <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
            <!-- Request Details -->
            <div class="space-y-4">
              <h4 class="text-md font-medium text-gray-900">Request</h4>
              
              <!-- Headers -->
              <div v-if="endpoint.headers">
                <h5 class="text-sm font-medium text-gray-700 mb-2">Headers</h5>
                <div class="bg-white rounded-lg border p-3">
                  <pre class="text-sm text-gray-900">{{ formatJson(endpoint.headers) }}</pre>
                  <button
                    class="mt-2 text-xs text-blue-600 hover:text-blue-700 flex items-center space-x-1"
                    @click="copyToClipboard(formatJson(endpoint.headers))"
                  >
                    <ClipboardIcon class="h-3 w-3" />
                    <span>Copy</span>
                  </button>
                </div>
              </div>
              
              <!-- Request Body -->
              <div v-if="endpoint.requestBody">
                <h5 class="text-sm font-medium text-gray-700 mb-2">Request Body</h5>
                <div class="bg-white rounded-lg border p-3">
                  <dl class="space-y-2">
                    <div v-for="(desc, field) in endpoint.requestBody" :key="field">
                      <dt class="text-sm font-mono text-gray-900">{{ field }}</dt>
                      <dd class="text-xs text-gray-600 ml-4">{{ desc }}</dd>
                    </div>
                  </dl>
                </div>
              </div>
              
              <!-- Example Request -->
              <div v-if="endpoint.example.request">
                <h5 class="text-sm font-medium text-gray-700 mb-2">Example Request</h5>
                <div class="bg-white rounded-lg border p-3">
                  <pre class="text-sm text-gray-900">{{ formatJson(endpoint.example.request) }}</pre>
                  <button
                    class="mt-2 text-xs text-blue-600 hover:text-blue-700 flex items-center space-x-1"
                    @click="copyToClipboard(formatJson(endpoint.example.request))"
                  >
                    <ClipboardIcon class="h-3 w-3" />
                    <span>Copy</span>
                  </button>
                </div>
              </div>
            </div>
            
            <!-- Response Details -->
            <div class="space-y-4">
              <h4 class="text-md font-medium text-gray-900">Response</h4>
              
              <!-- Response Schema -->
              <div>
                <h5 class="text-sm font-medium text-gray-700 mb-2">Response Schema</h5>
                <div class="bg-white rounded-lg border p-3">
                  <dl class="space-y-2">
                    <div v-for="(desc, field) in endpoint.response" :key="field">
                      <dt class="text-sm font-mono text-gray-900">{{ field }}</dt>
                      <dd class="text-xs text-gray-600 ml-4">{{ desc }}</dd>
                    </div>
                  </dl>
                </div>
              </div>
              
              <!-- Example Response -->
              <div>
                <h5 class="text-sm font-medium text-gray-700 mb-2">Example Response</h5>
                <div class="bg-white rounded-lg border p-3">
                  <pre class="text-sm text-gray-900">{{ formatJson(endpoint.example.response) }}</pre>
                  <button
                    class="mt-2 text-xs text-blue-600 hover:text-blue-700 flex items-center space-x-1"
                    @click="copyToClipboard(formatJson(endpoint.example.response))"
                  >
                    <ClipboardIcon class="h-3 w-3" />
                    <span>Copy</span>
                  </button>
                </div>
              </div>
              
              <!-- Test Results -->
              <div v-if="testResults[endpoint.id]">
                <h5 class="text-sm font-medium text-gray-700 mb-2">Test Results</h5>
                <div class="bg-white rounded-lg border p-3">
                  <div v-if="testResults[endpoint.id].error" class="text-red-600">
                    <p class="text-sm font-medium">Error:</p>
                    <p class="text-sm">{{ testResults[endpoint.id].error }}</p>
                  </div>
                  <div v-else>
                    <div class="flex items-center space-x-2 mb-2">
                      <span
                        :class="[
                          'inline-flex items-center px-2 py-1 rounded-full text-xs font-medium',
                          testResults[endpoint.id].status < 400
                            ? 'bg-green-100 text-green-800'
                            : 'bg-red-100 text-red-800',
                        ]"
                      >
                        {{ testResults[endpoint.id].status }} {{ testResults[endpoint.id].statusText }}
                      </span>
                    </div>
                    <pre class="text-sm text-gray-900">{{ formatJson(testResults[endpoint.id].data) }}</pre>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Authentication Guide -->
    <div class="card">
      <div class="px-6 py-4 border-b border-gray-200">
        <h3 class="text-lg font-medium text-gray-900">Authentication</h3>
      </div>
      
      <div class="p-6 space-y-4">
        <div class="bg-blue-50 border border-blue-200 rounded-lg p-4">
          <div class="flex items-start">
            <DocumentTextIcon class="h-5 w-5 text-blue-400 mt-0.5" />
            <div class="ml-3">
              <p class="text-sm font-medium text-blue-800">
                API Authentication
              </p>
              <p class="text-sm text-blue-700 mt-1">
                All API endpoints (except health checks) require authentication using Bearer tokens. 
                Include your API token in the Authorization header of your requests.
              </p>
            </div>
          </div>
        </div>
        
        <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div>
            <h4 class="text-sm font-medium text-gray-900 mb-2">JavaScript Example:</h4>
            <div class="bg-gray-900 text-gray-100 rounded-lg p-3 text-sm">
              <pre>const response = await fetch('{{ baseUrl }}/api/printers', {
  headers: {
    'Authorization': 'Bearer YOUR_API_TOKEN',
    'Content-Type': 'application/json'
  }
});</pre>
            </div>
          </div>
          
          <div>
            <h4 class="text-sm font-medium text-gray-900 mb-2">cURL Example:</h4>
            <div class="bg-gray-900 text-gray-100 rounded-lg p-3 text-sm">
              <pre>curl -H "Authorization: Bearer YOUR_API_TOKEN" \
     -H "Content-Type: application/json" \
     {{ baseUrl }}/api/printers</pre>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Error Codes -->
    <div class="card">
      <div class="px-6 py-4 border-b border-gray-200">
        <h3 class="text-lg font-medium text-gray-900">HTTP Status Codes</h3>
      </div>
      
      <div class="p-6">
        <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div>
            <h4 class="text-sm font-medium text-gray-900 mb-3">Success Codes:</h4>
            <dl class="space-y-2 text-sm">
              <div class="flex justify-between">
                <dt class="font-mono text-green-600">200 OK</dt>
                <dd class="text-gray-600">Request successful</dd>
              </div>
              <div class="flex justify-between">
                <dt class="font-mono text-green-600">201 Created</dt>
                <dd class="text-gray-600">Resource created successfully</dd>
              </div>
            </dl>
          </div>
          
          <div>
            <h4 class="text-sm font-medium text-gray-900 mb-3">Error Codes:</h4>
            <dl class="space-y-2 text-sm">
              <div class="flex justify-between">
                <dt class="font-mono text-red-600">400 Bad Request</dt>
                <dd class="text-gray-600">Invalid request format</dd>
              </div>
              <div class="flex justify-between">
                <dt class="font-mono text-red-600">401 Unauthorized</dt>
                <dd class="text-gray-600">Invalid or missing token</dd>
              </div>
              <div class="flex justify-between">
                <dt class="font-mono text-red-600">403 Forbidden</dt>
                <dd class="text-gray-600">Insufficient permissions</dd>
              </div>
              <div class="flex justify-between">
                <dt class="font-mono text-red-600">404 Not Found</dt>
                <dd class="text-gray-600">Resource not found</dd>
              </div>
              <div class="flex justify-between">
                <dt class="font-mono text-red-600">500 Server Error</dt>
                <dd class="text-gray-600">Internal server error</dd>
              </div>
            </dl>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
