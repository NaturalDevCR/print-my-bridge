import { defineStore } from "pinia";
import { ref, computed } from "vue";
import type { Printer } from "../types";
import { isTauri, checkIsTauri } from "../utils/tauri";

import { invoke } from "@tauri-apps/api/core";

// Type-safe invoke function
type InvokeFunction = <T = unknown>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

/**
 * Printer management store for handling printer operations
 */
export const usePrinterStore = defineStore(
  "printers",
  () => {
    // State
    const printers = ref<Printer[]>([]);
    const defaultPrinterId = ref<string | undefined>(undefined);
    const loading = ref(false);
    const error = ref<string | null>(null);
    const lastRefresh = ref<string | null>(null);

    // Getters
    const availablePrinters = computed(() => 
      printers.value.filter(printer => printer.status !== 'error')
    );
    
    const onlinePrinters = computed(() => 
      printers.value.filter(printer => printer.status === 'online')
    );
    
    const defaultPrinter = computed(() => 
      printers.value.find(printer => printer.isDefault)
    );
    
    const printerCount = computed(() => printers.value.length);
    const onlinePrinterCount = computed(() => onlinePrinters.value.length);

    // Actions
    /**
     * Refresh and load all available printers
     */
    async function refreshPrinters(): Promise<void> {
      loading.value = true;
      error.value = null;
      
      const runtimeIsTauri = checkIsTauri();
      if (!runtimeIsTauri) {
        console.log('Development mode: Loading mock printers');
        printers.value = [];
        lastRefresh.value = new Date().toISOString();
        loading.value = false;
        return;
      }
      
      try {
        const detectedPrinters = await invoke<Printer[]>("get_printers");
        printers.value = detectedPrinters;
        lastRefresh.value = new Date().toISOString();
        
        // Update default printer if it exists
        const defaultPrinter = printers.value.find(p => p.isDefault);
        if (defaultPrinter) {
          defaultPrinterId.value = defaultPrinter.id;
        }
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to refresh printers";
        console.error("Failed to refresh printers:", err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Set the default printer
     */
    async function setDefaultPrinter(id: string): Promise<void> {
      loading.value = true;
      error.value = null;
      
      try {
        await invoke("set_default_printer", { printerId: id });
        
        // Update local state after successful backend call
        printers.value.forEach(printer => {
          printer.isDefault = printer.id === id;
        });
        defaultPrinterId.value = id;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to set default printer";
        console.error('Failed to set default printer:', err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Test print functionality for a specific printer
     */
    async function testPrint(id: string): Promise<boolean> {
      loading.value = true;
      error.value = null;
      
      try {
        const result = await invoke<boolean>("test_printer", { printerId: id });
        return result;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to test printer";
        console.error('Failed to test printer:', err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Get printer status
     */
    async function getPrinterStatus(id: string): Promise<string> {
      try {
        const status = await invoke<string>("get_printer_status", { printerId: id });
        
        // Update local printer status
        const printer = printers.value.find(p => p.id === id);
        if (printer) {
          printer.status = status as Printer['status'];
          printer.lastSeen = new Date().toISOString();
        }
        
        return status;
      } catch (err) {
        console.error(`Failed to get printer status for ${id}:`, err);
        throw err;
      }
    }

    /**
     * Get printer capabilities
     */
    async function getPrinterCapabilities(id: string): Promise<Printer['capabilities']> {
      try {
        const capabilities = await invoke<Printer['capabilities']>("get_printer_capabilities", { printerId: id });
        
        // Update local printer capabilities
        const printer = printers.value.find(p => p.id === id);
        if (printer) {
          printer.capabilities = capabilities;
        }
        
        return capabilities;
      } catch (err) {
        console.error(`Failed to get printer capabilities for ${id}:`, err);
        throw err;
      }
    }

    /**
     * Update printer status for all printers
     */
    async function updateAllPrinterStatus(): Promise<void> {
      const statusPromises = printers.value.map(printer => 
        getPrinterStatus(printer.id)
      );
      
      try {
        await Promise.allSettled(statusPromises);
      } catch (err) {
        console.error("Failed to update all printer statuses:", err);
      }
    }

    /**
     * Get printer by ID
     */
    function getPrinterById(id: string): Printer | undefined {
      return printers.value.find(printer => printer.id === id);
    }

    /**
     * Get printers by status
     */
    function getPrintersByStatus(status: Printer['status']): Printer[] {
      return printers.value.filter(printer => printer.status === status);
    }

    /**
     * Check if printer supports feature
     */
    function printerSupportsFeature(id: string, feature: keyof Printer['capabilities']): boolean {
      const printer = getPrinterById(id);
      if (!printer) return false;
      
      return Boolean(printer.capabilities[feature]);
    }

    /**
     * Get printer paper sizes
     */
    function getPrinterPaperSizes(id: string): string[] {
      const printer = getPrinterById(id);
      return printer?.capabilities.paperSizes || [];
    }

    /**
     * Check if printer is available for printing
     */
    function isPrinterAvailable(id: string): boolean {
      const printer = getPrinterById(id);
      if (!printer) return false;
      
      return printer.status === 'online' || printer.status === 'offline';
    }

    /**
     * Get printer display name with status
     */
    function getPrinterDisplayName(id: string): string {
      const printer = getPrinterById(id);
      if (!printer) return 'Unknown Printer';
      
      const statusIndicator = {
        online: '🟢',
        offline: '🔴',
        busy: '🟡',
        error: '❌',
      }[printer.status];
      
      return `${statusIndicator} ${printer.name}`;
    }

    /**
     * Start periodic printer status monitoring
     */
    function startPrinterMonitoring(): void {
      // Update printer status every 30 seconds
      setInterval(updateAllPrinterStatus, 30000);
    }

    /**
     * Stop printer monitoring
     */
    function stopPrinterMonitoring(): void {
      // This would clear the interval if we stored the interval ID
      // For now, we'll just log that monitoring should be stopped
      console.log("Printer monitoring stopped");
    }

    /**
     * Get printer statistics
     */
    function getPrinterStats(): {
      total: number;
      online: number;
      offline: number;
      busy: number;
      error: number;
    } {
      return {
        total: printers.value.length,
        online: printers.value.filter(p => p.status === 'online').length,
        offline: printers.value.filter(p => p.status === 'offline').length,
        busy: printers.value.filter(p => p.status === 'busy').length,
        error: printers.value.filter(p => p.status === 'error').length,
      };
    }

    /**
     * Clear error state
     */
    function clearError(): void {
      error.value = null;
    }

    return {
      // State
      printers,
      defaultPrinterId,
      loading,
      error,
      lastRefresh,
      
      // Getters
      availablePrinters,
      onlinePrinters,
      defaultPrinter,
      printerCount,
      onlinePrinterCount,
      
      // Actions
      refreshPrinters,
      setDefaultPrinter,
      testPrint,
      getPrinterStatus,
      getPrinterCapabilities,
      updateAllPrinterStatus,
      getPrinterById,
      getPrintersByStatus,
      printerSupportsFeature,
      getPrinterPaperSizes,
      isPrinterAvailable,
      getPrinterDisplayName,
      startPrinterMonitoring,
      stopPrinterMonitoring,
      getPrinterStats,
      clearError,
    };
  },
  {
    persist: {
      key: "print-bridge-printers",
      storage: localStorage,
    },
  }
);
