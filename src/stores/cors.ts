import { defineStore } from "pinia";
import { ref, computed } from "vue";
import type { CorsDomain } from "../types";
import { isTauri, checkIsTauri } from "../utils/tauri";

import { invoke } from "@tauri-apps/api/core";

// Type-safe invoke function
type InvokeFunction = <T = unknown>(cmd: string, args?: Record<string, unknown>) => Promise<T>;



/**
 * CORS configuration store for managing allowed domains
 */
export const useCorsStore = defineStore(
  "cors",
  () => {
    // State
    const domains = ref<CorsDomain[]>([]);
    const loading = ref(false);
    const error = ref<string | null>(null);

    // Getters
    const activeDomains = computed(() => 
      domains.value.filter(domain => domain.isActive)
    );
    
    const inactiveDomains = computed(() => 
      domains.value.filter(domain => !domain.isActive)
    );
    
    const domainCount = computed(() => domains.value.length);
    const activeDomainCount = computed(() => activeDomains.value.length);

    // Actions
    /**
     * Load all CORS domains from backend
     */
    async function loadDomains(): Promise<void> {
      loading.value = true;
      error.value = null;
      
      const runtimeIsTauri = checkIsTauri();
      if (!runtimeIsTauri) {
        console.log('Development mode: Loading mock CORS domains');
        domains.value = [];
        loading.value = false;
        return;
      }
      
      try {
        const loadedDomains = await invoke<CorsDomain[]>("get_cors_domains");
        domains.value = loadedDomains;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to load domains";
        console.error("Failed to load domains:", err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Add a new CORS domain
     */
    async function addDomain(
      domain: string, 
      description?: string
    ): Promise<CorsDomain> {
      loading.value = true;
      error.value = null;
      
      try {
        const newDomain = await invoke<CorsDomain>("add_cors_domain", {
          domain,
          description,
        });
        
        domains.value.push(newDomain);
        return newDomain;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to add domain";
        console.error('Failed to add domain:', err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Remove a CORS domain
     */
    async function removeDomain(id: string): Promise<void> {
      loading.value = true;
      error.value = null;
      
      try {
        await invoke("remove_cors_domain", { domainId: id });
        domains.value = domains.value.filter(domain => domain.id !== id);
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to remove domain";
        console.error('Failed to remove domain:', err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Toggle domain active status
     */
    async function toggleDomain(id: string): Promise<void> {
      loading.value = true;
      error.value = null;
      
      try {
        const domain = domains.value.find(d => d.id === id);
        if (!domain) throw new Error("Domain not found");
        
        await invoke("toggle_cors_domain", { domainId: id });
        domain.isActive = !domain.isActive;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to toggle CORS domain";
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Update domain configuration
     */
    async function updateDomain(id: string, newDomain: string): Promise<void> {
      loading.value = true;
      error.value = null;
      
      try {
        // Validate domain format
        if (!isValidDomain(newDomain)) {
          throw new Error("Invalid domain format");
        }
        
        // Check if domain already exists (excluding current domain)
        if (domains.value.some(d => d.domain === newDomain && d.id !== id)) {
          throw new Error("Domain already exists");
        }
        
        await invoke("update_cors_domain", { domainId: id, description: newDomain });
        
        const domain = domains.value.find(d => d.id === id);
        if (domain) {
          domain.domain = newDomain;
        }
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to update CORS domain";
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Check if an origin is allowed by CORS policy
     */
    function isOriginAllowed(origin: string): boolean {
      // Allow localhost and 127.0.0.1 for development
      if (origin.includes('localhost') || origin.includes('127.0.0.1')) {
        return true;
      }
      
      // Check against active domains
      return activeDomains.value.some(domain => {
        return matchesDomain(origin, domain.domain);
      });
    }

    /**
     * Validate domain format
     */
    function isValidDomain(domain: string): boolean {
      // Allow wildcards
      if (domain.startsWith('*.')) {
        domain = domain.substring(2);
      }
      
      // Basic domain validation regex
      const domainRegex = /^[a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(\.([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?))*$/;
      
      // Allow special cases
      if (domain === '*' || domain === 'localhost') {
        return true;
      }
      
      // Allow IP addresses
      const ipRegex = /^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$/;
      if (ipRegex.test(domain)) {
        return true;
      }
      
      return domainRegex.test(domain);
    }

    /**
     * Check if origin matches domain pattern
     */
    function matchesDomain(origin: string, domainPattern: string): boolean {
      // Extract hostname from origin
      let hostname: string;
      try {
        hostname = new URL(origin).hostname;
      } catch {
        hostname = origin;
      }
      
      // Handle wildcard domains
      if (domainPattern.startsWith('*.')) {
        const baseDomain = domainPattern.substring(2);
        return hostname === baseDomain || hostname.endsWith('.' + baseDomain);
      }
      
      // Handle exact match or wildcard
      if (domainPattern === '*') {
        return true;
      }
      
      return hostname === domainPattern;
    }

    /**
     * Get domain by ID
     */
    function getDomainById(id: string): CorsDomain | undefined {
      return domains.value.find(domain => domain.id === id);
    }

    /**
     * Get domains by pattern
     */
    function getDomainsByPattern(pattern: string): CorsDomain[] {
      const regex = new RegExp(pattern.replace(/\*/g, '.*'), 'i');
      return domains.value.filter(domain => regex.test(domain.domain));
    }

    /**
     * Add multiple domains at once
     */
    async function addMultipleDomains(domainList: string[]): Promise<void> {
      const results = [];
      
      for (const domain of domainList) {
        try {
          await addDomain(domain.trim());
          results.push({ domain, success: true });
        } catch (err) {
          results.push({ 
            domain, 
            success: false, 
            error: err instanceof Error ? err.message : 'Unknown error'
          });
        }
      }
      
      // If any failed, throw an error with details
      const failed = results.filter(r => !r.success);
      if (failed.length > 0) {
        const errorMsg = `Failed to add ${failed.length} domains: ${failed.map(f => f.domain).join(', ')}`;
        throw new Error(errorMsg);
      }
    }

    /**
     * Export CORS configuration
     */
    function exportConfiguration(): string {
      return JSON.stringify({
        domains: domains.value,
        exportedAt: new Date().toISOString(),
        version: '1.0.0',
      }, null, 2);
    }

    /**
     * Import CORS configuration
     */
    async function importConfiguration(configData: string): Promise<void> {
      try {
        const config = JSON.parse(configData);
        
        if (!config.domains || !Array.isArray(config.domains)) {
          throw new Error("Invalid configuration format");
        }
        
        // Clear existing domains
        domains.value = [];
        
        // Add imported domains
        for (const domainData of config.domains) {
          if (domainData.domain) {
            await addDomain(domainData.domain);
            
            // Set active status if specified
            if (typeof domainData.isActive === 'boolean') {
              const addedDomain = domains.value.find(d => d.domain === domainData.domain);
              if (addedDomain && addedDomain.isActive !== domainData.isActive) {
                await toggleDomain(addedDomain.id);
              }
            }
          }
        }
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to import configuration";
        throw err;
      }
    }

    /**
     * Reset to default CORS configuration
     */
    async function resetToDefaults(): Promise<void> {
      try {
        // Clear all domains
        const domainIds = domains.value.map(d => d.id);
        for (const id of domainIds) {
          await removeDomain(id);
        }
        
        // Add default domains
        const defaultDomains = [
          'localhost',
          '127.0.0.1',
          '*.localhost',
        ];
        
        for (const domain of defaultDomains) {
          await addDomain(domain);
        }
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to reset to defaults";
        throw err;
      }
    }

    /**
     * Clear error state
     */
    function clearError(): void {
      error.value = null;
    }

    return {
      // State
      domains,
      loading,
      error,
      
      // Getters
      activeDomains,
      inactiveDomains,
      domainCount,
      activeDomainCount,
      
      // Actions
      loadDomains,
      addDomain,
      removeDomain,
      toggleDomain,
      updateDomain,
      isOriginAllowed,
      isValidDomain,
      matchesDomain,
      getDomainById,
      getDomainsByPattern,
      addMultipleDomains,
      exportConfiguration,
      importConfiguration,
      resetToDefaults,
      clearError,
    };
  },
  {
    persist: {
      key: "print-bridge-cors",
      storage: localStorage,
    },
  }
);
