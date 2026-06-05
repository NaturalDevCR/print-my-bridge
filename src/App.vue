<script setup lang="ts">
import { RouterView } from "vue-router";
import { ref, onMounted } from "vue";
import { useSystemStore } from "./stores/system";
import Sidebar from "./components/Sidebar.vue";
import Header from "./components/Header.vue";
const systemStore = useSystemStore();

const sidebarOpen = ref(false);

/**
 * Initialize the application on mount
 */
onMounted(async () => {
  try {
    console.log('App.vue: Starting system initialization...');
    
    // Debug Tauri detection
    console.log('=== TAURI DEBUG INFO ===');
    console.log('window.__TAURI__ exists:', typeof window !== 'undefined' && '__TAURI__' in window);
    console.log('window.__TAURI__ value:', typeof window !== 'undefined' ? window.__TAURI__ : 'window undefined');
    
    // Test Tauri invoke function
    try {
      console.log('Attempting to import Tauri API...');
      const { invoke } = await import('@tauri-apps/api/core');
      console.log('invoke function imported successfully:', !!invoke);
      console.log('invoke function type:', typeof invoke);
      
      // Try to call a simple Tauri command
      console.log('Attempting to call get_system_status...');
      const testResult = await invoke('get_system_status');
      console.log('Tauri command test successful:', testResult);
    } catch (invokeError) {
      console.error('Tauri invoke test failed:', invokeError);
      console.error('Error details:', invokeError instanceof Error ? invokeError.message : String(invokeError));
      console.error('Error stack:', invokeError instanceof Error ? invokeError.stack : 'No stack available');
    }
    
    // Also test window.__TAURI__ directly
    if (typeof window !== 'undefined') {
      console.log('window.__TAURI__ keys:', window.__TAURI__ ? Object.keys(window.__TAURI__) : 'not available');
      if (window.__TAURI__ && window.__TAURI__.core) {
        console.log('window.__TAURI__.core keys:', Object.keys(window.__TAURI__.core));
      }
    }
    
    await systemStore.initializeSystem();
    console.log('App.vue: System initialization completed');
  } catch (error) {
    console.error('App.vue: System initialization failed, but UI will still render:', error);
    // Don't throw - let the UI render anyway
  }
});

/**
 * Toggle sidebar visibility
 */
function toggleSidebar() {
  sidebarOpen.value = !sidebarOpen.value;
}
</script>

<template>
  <div class="flex h-screen bg-gray-50">
    <!-- Loading State -->
    <div v-if="systemStore.loading && !systemStore.initialized" class="fixed inset-0 bg-gray-50 flex items-center justify-center z-50">
      <div class="text-center">
        <div class="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600 mx-auto mb-4"></div>
        <p class="text-gray-600">Initializing Print My Bridge...</p>
      </div>
    </div>
    
    <!-- Main App UI -->
    <div v-else class="flex h-screen bg-gray-50">
      <!-- Sidebar -->
      <Sidebar :open="sidebarOpen" @toggle="toggleSidebar" />
      
      <!-- Main Content -->
      <div class="flex-1 flex flex-col overflow-hidden">
        <!-- Header -->
        <Header @toggle-sidebar="toggleSidebar" />
        
        <!-- Page Content -->
        <main class="flex-1 overflow-x-hidden overflow-y-auto bg-gray-50 p-6">
          <div class="w-full">
            <!-- Initialization Error Alert -->
            <div v-if="systemStore.error" class="mb-6 bg-yellow-50 border border-yellow-200 rounded-lg p-4">
              <div class="flex items-center">
                <div class="flex-shrink-0">
                  <svg class="h-5 w-5 text-yellow-400" viewBox="0 0 20 20" fill="currentColor">
                    <path fill-rule="evenodd" d="M8.257 3.099c.765-1.36 2.722-1.36 3.486 0l5.58 9.92c.75 1.334-.213 2.98-1.742 2.98H4.42c-1.53 0-2.493-1.646-1.743-2.98l5.58-9.92zM11 13a1 1 0 11-2 0 1 1 0 012 0zm-1-8a1 1 0 00-1 1v3a1 1 0 002 0V6a1 1 0 00-1-1z" clip-rule="evenodd" />
                  </svg>
                </div>
                <div class="ml-3">
                  <p class="text-sm font-medium text-yellow-800">
                    System initialization warning
                  </p>
                  <p class="text-sm text-yellow-700 mt-1">
                    {{ systemStore.error }}
                  </p>
                </div>
                <div class="ml-auto pl-3">
                  <button @click="systemStore.error = null" class="text-yellow-400 hover:text-yellow-600">
                    <svg class="h-5 w-5" viewBox="0 0 20 20" fill="currentColor">
                      <path fill-rule="evenodd" d="M4.293 4.293a1 1 0 011.414 0L10 8.586l4.293-4.293a1 1 0 111.414 1.414L11.414 10l4.293 4.293a1 1 0 01-1.414 1.414L10 11.414l-4.293 4.293a1 1 0 01-1.414-1.414L8.586 10 4.293 5.707a1 1 0 010-1.414z" clip-rule="evenodd" />
                    </svg>
                  </button>
                </div>
              </div>
            </div>
            
            <router-view />
          </div>
        </main>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* Component-specific styles only - global styles handled by Tailwind CSS */
</style>