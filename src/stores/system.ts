import { defineStore } from "pinia";
import { ref, computed } from "vue";
import type { SystemStatus, AppSettings, UpdateCheckResult } from "../types";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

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
    const autostartLoading = ref(false);
    const autostartEnabled = ref(false);
    const updateCheckLoading = ref(false);
    const lastUpdateCheck = ref<UpdateCheckResult | null>(null);
    const error = ref<string | null>(null);
    let statusUnlisten: UnlistenFn | null = null;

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
      
      try {
        await loadSettings();
        await loadAutostartEnabled().catch((autostartErr) => {
          console.warn("Failed to load autostart preference:", autostartErr);
        });
        
        if (settings.value.autoStartServer) {
          try {
            await startServer();
          } catch (serverErr) {
            console.warn('Failed to start server during initialization:', serverErr);
          }
        }
        
        await startStatusMonitoring();
        await updateStatus();
        initialized.value = true;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to initialize system";
        console.error("System initialization failed:", err);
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

      try {
        const loadedSettings = await invoke<AppSettings>("get_settings");
        settings.value = loadedSettings;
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
      } catch (err) {
        const errorMessage = err instanceof Error ? err.message : "Failed to start server";
        
        // Handle "Server is already running" as success case
        if (errorMessage.includes('Server is already running') || errorMessage.includes('already running')) {
          await updateStatus(); // Update status to reflect running server
          return; // Exit successfully
        }
        
        error.value = errorMessage;
        console.error('Failed to start server:', err);
        status.value.serverRunning = false;
        throw new Error(errorMessage);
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
      } catch (err) {
        const errorMessage = err instanceof Error ? err.message : "Failed to stop server";
        error.value = errorMessage;
        console.error('Failed to stop server:', err);
        throw new Error(errorMessage);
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
     * Load operating-system launch-at-login state.
     */
    async function loadAutostartEnabled(): Promise<void> {
      autostartLoading.value = true;

      try {
        autostartEnabled.value = await invoke<boolean>("get_autostart_enabled");
      } catch (err) {
        console.warn("Failed to load autostart state:", err);
        throw err;
      } finally {
        autostartLoading.value = false;
      }
    }

    /**
     * Enable or disable operating-system launch-at-login state.
     */
    async function setAutostartEnabled(enabled: boolean): Promise<void> {
      autostartLoading.value = true;
      error.value = null;

      try {
        autostartEnabled.value = await invoke<boolean>("set_autostart_enabled", { enabled });
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to update launch at login";
        console.error("Failed to update autostart state:", err);
        throw err;
      } finally {
        autostartLoading.value = false;
      }
    }

    /**
     * Check for application updates through the Tauri updater plugin.
     */
    async function checkForAppUpdates(): Promise<UpdateCheckResult> {
      updateCheckLoading.value = true;

      try {
        const result = await invoke<UpdateCheckResult>("check_for_app_updates");
        lastUpdateCheck.value = result;
        return result;
      } catch (err) {
        console.error("Failed to check for application updates:", err);
        throw err;
      } finally {
        updateCheckLoading.value = false;
      }
    }

    /**
     * Update system status
     */
    async function updateStatus(): Promise<void> {
      try {
        const newStatus = await invoke<SystemStatus>("get_system_status");
        status.value = { ...status.value, ...newStatus };
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to update system status";
        console.warn("Failed to update system status:", err);
      }
    }

    /**
     * Start periodic status monitoring
     */
    async function startStatusMonitoring(): Promise<void> {
      if (statusUnlisten) return;
      await updateStatus();
      statusUnlisten = await listen<SystemStatus>("server://status", (event) => {
        status.value = { ...status.value, ...event.payload };
      });
    }

    function stopStatusMonitoring(): void {
      if (statusUnlisten) {
        statusUnlisten();
        statusUnlisten = null;
      }
    }

    /**
     * Export configuration
     */
    async function exportConfig(): Promise<string> {
      try {
        return await invoke<string>("export_config");
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to export config";
        console.warn('Failed to export config:', err);
        throw err;
      }
    }

    /**
     * Import configuration
     */
    async function importConfig(configData: string): Promise<void> {
      try {
        await invoke("import_config", { configJson: configData });
        await loadSettings();
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to import config";
        console.warn('Failed to import config:', err);
        throw err;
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
      try {
        await invoke("reset_to_defaults");
        await loadSettings();
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to reset settings";
        console.warn('Failed to reset settings:', err);
        throw err;
      }
    }

    

    return {
      // State
      status,
      settings,
      initialized,
      loading,
      autostartLoading,
      autostartEnabled,
      updateCheckLoading,
      lastUpdateCheck,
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
      loadAutostartEnabled,
      setAutostartEnabled,
      checkForAppUpdates,
      updateStatus,
      startStatusMonitoring,
      stopStatusMonitoring,
      exportConfig,
      importConfig,
      resetToDefaults,
      clearError,
    };
  }
);
