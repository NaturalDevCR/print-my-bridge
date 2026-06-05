import { defineStore } from "pinia";
import { ref, computed } from "vue";
import type { SystemStatus, AppSettings } from "../types";
import { isTauri, checkIsTauri } from "../utils/tauri";

import { invoke } from "@tauri-apps/api/core";

// Type-safe invoke function
type InvokeFunction = <T = unknown>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

/**
 * System store for managing application state and settings
 */
export const useSystemStore = defineStore(
  "system",
  () => {
    // State
    const status = ref<SystemStatus>({
      serverRunning: false,
      serverPort: 8080,
      activeConnections: 0,
      totalPrintJobs: 0,
      activePrintJobs: 0,
      uptime: 0,
    });

    const settings = ref<AppSettings>({
      serverPort: 8080,
      enableLogging: true,
      logLevel: "info",
      autoStartServer: true,
      minimizeToTray: true,
      checkForUpdates: true,
      maxJobHistory: 100,
      tokenExpirationDays: 365,
    });

    const initialized = ref(false);
    const loading = ref(false);
    const error = ref<string | null>(null);

    // Getters
    const isServerRunning = computed(() => status.value.serverRunning);
    const serverInfo = computed(() => ({
      port: status.value.serverPort,
      connections: status.value.activeConnections,
      uptime: status.value.uptime,
    }));

    // Actions
    /**
     * Initialize the system and start services
     */
    async function initializeSystem(): Promise<void> {
      if (initialized.value) return;
      
      loading.value = true;
      error.value = null;
      
      console.log('Starting system initialization...');
      console.log('DEBUG: isTauri (static) =', isTauri);
      console.log('DEBUG: checkIsTauri (runtime) =', checkIsTauri());
      console.log('DEBUG: invoke function available =', !!invoke);
      
      // Enhanced Tauri environment debugging
      if (typeof window !== 'undefined') {
        console.log('DEBUG: Window globals:', {
          __TAURI__: '__TAURI__' in window,
          __TAURI_INTERNALS__: '__TAURI_INTERNALS__' in window,
          __TAURI_METADATA__: '__TAURI_METADATA__' in window,
          protocol: window.location.protocol,
          userAgent: navigator.userAgent
        });
      }
      
      try {
        // Load settings from Tauri backend (non-blocking)
        try {
          await loadSettings();
          console.log('Settings loaded successfully');
        } catch (settingsErr) {
          console.warn('Failed to load settings, using defaults:', settingsErr);
          // Use default settings if loading fails
          settings.value = {
            serverPort: 9847,
            enableLogging: true,
            logLevel: "info",
            autoStartServer: false, // Don't auto-start if settings failed
            minimizeToTray: true,
            checkForUpdates: true,
            maxJobHistory: 100,
            tokenExpirationDays: 365,
          };
        }
        
        // Start HTTP server if auto-start is enabled (non-blocking)
        if (settings.value.autoStartServer) {
          try {
            await startServer();
            console.log('Server started successfully');
          } catch (serverErr) {
            console.warn('Failed to start server during initialization:', serverErr);
            // Don't throw - let the UI render and user can start manually
          }
        }
        
        // Start status monitoring (always safe)
        startStatusMonitoring();
        
        // Perform initial status update to sync with backend
        await updateStatus();
        
        initialized.value = true;
        console.log('System initialization completed successfully');
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to initialize system";
        console.error("System initialization failed:", err);
        // Still mark as initialized so UI can render
        initialized.value = true;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Load application settings from backend
     */
    async function loadSettings(): Promise<void> {
      loading.value = true;
      error.value = null;
      
      const runtimeIsTauri = checkIsTauri();
      console.log(`DEBUG loadSettings: isTauri (static) = ${isTauri}, checkIsTauri (runtime) = ${runtimeIsTauri}, invoke = ${typeof invoke}`);
      
      // Check if we're in Tauri environment using runtime detection
      if (!runtimeIsTauri) {
        console.log('Not in Tauri environment, using default settings');
        console.log('DEBUG: Falling back to mock mode - runtime check:', runtimeIsTauri, 'invoke:', typeof invoke);
        settings.value = {
          serverPort: 9847,
          enableLogging: true,
          logLevel: "info",
          autoStartServer: false,
          minimizeToTray: true,
          checkForUpdates: true,
          maxJobHistory: 100,
          tokenExpirationDays: 365,
        };
        loading.value = false;
        return;
      }
      
      try {
        const loadedSettings = await invoke<AppSettings>("get_settings");
        settings.value = loadedSettings;
        console.log('Settings loaded from backend:', loadedSettings);
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to load settings";
        console.error("Failed to load settings:", err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Update application settings
     */
    async function updateSettings(newSettings: Partial<AppSettings>): Promise<void> {
      loading.value = true;
      error.value = null;
      
      try {
        const mergedSettings = { ...settings.value, ...newSettings };
        await invoke("update_settings", { settings: mergedSettings });
        settings.value = mergedSettings;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to update settings";
        console.error('Failed to update settings:', err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Save application settings (alias for updateSettings)
     */
    async function saveSettings(newSettings: AppSettings): Promise<void> {
      await updateSettings(newSettings);
    }

    /**
     * Start the HTTP server
     */
    async function startServer(): Promise<void> {
      loading.value = true;
      error.value = null;
      
      const runtimeIsTauri = checkIsTauri();
      if (!runtimeIsTauri) {
        // Mock server start in development mode
        console.log('Development mode: Mock server started');
        status.value.serverRunning = true;
        status.value.serverPort = settings.value.serverPort;
        loading.value = false;
        return;
      }
      
      try {
        // Add timeout to prevent infinite loading
        const timeoutPromise = new Promise((_, reject) => {
          setTimeout(() => reject(new Error('Server startup timeout after 30 seconds')), 30000);
        });
        
        const startPromise = invoke("start_server");
        
        await Promise.race([startPromise, timeoutPromise]);
        
        // Wait a moment for server to fully initialize
        await new Promise(resolve => setTimeout(resolve, 1000));
        
        // Verify server is actually running by checking status
        // Give the server a bit more time to initialize before checking
        await new Promise(resolve => setTimeout(resolve, 500));
        await updateStatus();
        
        // If status check fails, don't throw error - the server might still be starting
        if (!status.value.serverRunning) {
          console.warn('Status check shows server offline, but start command succeeded. Server may still be initializing.');
          // Don't throw error - let the periodic status monitoring detect when it's ready
        }
        
        console.log('HTTP server started successfully on port', settings.value.serverPort);
      } catch (err) {
        const errorMessage = err instanceof Error ? err.message : "Failed to start server";
        
        // Handle "Server is already running" as success case
        if (errorMessage.includes('Server is already running') || errorMessage.includes('already running')) {
          console.log('Server is already running - this is expected');
          await updateStatus(); // Update status to reflect running server
          return; // Exit successfully
        }
        
        error.value = errorMessage;
        console.error('Failed to start server:', err);
        
        // In development, simulate server running
        if (!runtimeIsTauri) {
          console.log('Development mode: Simulating server start');
          status.value.serverRunning = true;
          status.value.serverPort = settings.value.serverPort;
        } else {
          // Ensure server is marked as stopped on failure
          status.value.serverRunning = false;
          throw new Error(errorMessage);
        }
      } finally {
        loading.value = false;
      }
    }

    /**
     * Stop the HTTP server
     */
    async function stopServer(): Promise<void> {
      loading.value = true;
      error.value = null;
      
      const runtimeIsTauri = checkIsTauri();
      if (!runtimeIsTauri) {
        console.log('Development mode: Mock server stopped');
        status.value.serverRunning = false;
        status.value.activeConnections = 0;
        loading.value = false;
        return;
      }
      
      try {
        // Add timeout for stop operation
        const timeoutPromise = new Promise((_, reject) => {
          setTimeout(() => reject(new Error('Server stop timeout after 10 seconds')), 10000);
        });
        
        const stopPromise = invoke("stop_server");
        
        await Promise.race([stopPromise, timeoutPromise]);
        
        // Update status to reflect server stopped
        status.value.serverRunning = false;
        status.value.activeConnections = 0;
        
        console.log('HTTP server stopped successfully');
      } catch (err) {
        const errorMessage = err instanceof Error ? err.message : "Failed to stop server";
        error.value = errorMessage;
        console.error('Failed to stop server:', err);
        
        if (runtimeIsTauri) {
          // Even if stop fails, mark as stopped to prevent UI issues
          status.value.serverRunning = false;
          status.value.activeConnections = 0;
          throw new Error(errorMessage);
        }
      } finally {
        loading.value = false;
      }
    }

    /**
     * Restart the HTTP server
     */
    async function restartServer(): Promise<void> {
      await stopServer();
      await new Promise(resolve => setTimeout(resolve, 1000)); // Wait 1 second
      await startServer();
    }

    /**
     * Update system status
     */
    async function updateStatus(): Promise<void> {
      const runtimeIsTauri = checkIsTauri();
      console.log(`DEBUG updateStatus: isTauri (static) = ${isTauri}, checkIsTauri (runtime) = ${runtimeIsTauri}, invoke = ${typeof invoke}`);
      console.log('DEBUG updateStatus: window.__TAURI_INTERNALS__ =', typeof window !== 'undefined' ? '__TAURI_INTERNALS__' in window : 'window undefined');
      console.log('DEBUG updateStatus: window.__TAURI__ =', typeof window !== 'undefined' ? '__TAURI__' in window : 'window undefined');
      console.log('DEBUG updateStatus: protocol =', typeof window !== 'undefined' ? window.location.protocol : 'window undefined');
      
      // Force Tauri detection if invoke function is available and working
      const forceIsTauri = typeof invoke === 'function';
      console.log('DEBUG updateStatus: forceIsTauri based on invoke function =', forceIsTauri);
      
      if (!runtimeIsTauri && !forceIsTauri) {
        console.log('DEBUG: updateStatus falling back to mock mode');
        // Mock status update in development mode
        status.value = {
          ...status.value,
          serverRunning: false,
          activeConnections: 0,
          totalPrintJobs: 0,
          activePrintJobs: 0,
          uptime: 0
        };
        return;
      }
      
      try {
        console.log('DEBUG: Attempting to call get_system_status via Tauri invoke');
        const newStatus = await invoke<SystemStatus>("get_system_status");
        console.log('DEBUG: get_system_status response:', newStatus);
        status.value = { ...status.value, ...newStatus };
        console.log('DEBUG: Status updated successfully, serverRunning:', status.value.serverRunning);
      } catch (err) {
        console.warn("Failed to update system status:", err);
        console.error('DEBUG: Full error details:', err);
      }
    }

    /**
     * Start periodic status monitoring
     */
    function startStatusMonitoring(): void {
      // Update status immediately, then every 5 seconds
      updateStatus();
      setInterval(updateStatus, 5000);
    }

    /**
     * Export configuration
     */
    async function exportConfig(): Promise<string> {
      if (!invoke) {
        // Mock config export in development mode
        const config = {
          settings: settings.value,
          timestamp: new Date().toISOString(),
          version: '1.0.0'
        };
        return JSON.stringify(config, null, 2);
      }
      
      try {
        return await invoke<string>("export_config");
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to export config";
        console.warn('Failed to export config:', err);
        if (isTauri) throw err;
        return JSON.stringify({ error: 'Export failed' });
      }
    }

    /**
     * Import configuration
     */
    async function importConfig(configData: string): Promise<void> {
      if (!invoke) {
        console.log('Development mode: Config imported locally');
        try {
          const config = JSON.parse(configData);
          if (config.settings) {
            settings.value = { ...settings.value, ...config.settings };
          }
        } catch (err) {
          console.warn('Failed to parse config data:', err);
        }
        return;
      }
      
      try {
        await invoke("import_config", { configJson: configData });
        await loadSettings();
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to import config";
        console.warn('Failed to import config:', err);
        if (isTauri) throw err;
      }
    }

    /**
     * Clear error state
     */
    function clearError(): void {
      error.value = null;
    }

    /**
     * Reset to default settings
     */
    async function resetToDefaults(): Promise<void> {
      if (!invoke) {
        console.log('Development mode: Reset to defaults');
        settings.value = {
          serverPort: 9847,
          enableLogging: true,
          logLevel: "info",
          autoStartServer: true,
          minimizeToTray: true,
          checkForUpdates: true,
          maxJobHistory: 100,
          tokenExpirationDays: 365,
        };
        return;
      }
      
      try {
        await invoke("reset_to_defaults");
        await loadSettings();
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to reset settings";
        console.warn('Failed to reset settings:', err);
        if (isTauri) throw err;
      }
    }

    

    return {
      // State
      status,
      settings,
      initialized,
      loading,
      error,
      
      // Getters
      isServerRunning,
      serverInfo,
      
      // Actions
      initializeSystem,
      loadSettings,
      updateSettings,
      saveSettings,
      startServer,
      stopServer,
      restartServer,
      updateStatus,
      startStatusMonitoring,
      exportConfig,
      importConfig,
      resetToDefaults,
      clearError,
    };
  },
  {
    persist: {
      key: "print-bridge-settings",
      storage: localStorage,
    },
  }
);
