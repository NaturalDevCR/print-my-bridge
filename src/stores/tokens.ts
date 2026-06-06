import { defineStore } from "pinia";
import { ref, computed } from "vue";
import type { Token, ValidationResult } from "../types";
import { invoke } from "@tauri-apps/api/core";

/**
 * Token management store for API authentication
 */
export const useTokenStore = defineStore(
  "tokens",
  () => {
    // State
    const tokens = ref<Token[]>([]);
    const loading = ref(false);
    const error = ref<string | null>(null);

    // Getters
    const activeTokens = computed(() => 
      tokens.value.filter(token => token.isActive)
    );
    
    const expiredTokens = computed(() => 
      tokens.value.filter(token => {
        if (!token.expiresAt) return false;
        return new Date(token.expiresAt) < new Date();
      })
    );

    const tokenCount = computed(() => tokens.value.length);
    const activeTokenCount = computed(() => activeTokens.value.length);

    // Actions
    /**
     * Load all tokens from backend
     */
    async function loadTokens(): Promise<void> {
      loading.value = true;
      error.value = null;

      try {
        const loadedTokens = await invoke<Token[]>("get_tokens");
        tokens.value = loadedTokens;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to load tokens";
        console.error("Failed to load tokens:", err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Create a new API token
     */
    async function createToken(
      name: string, 
      permissions: string[], 
      expiresInDays?: number
    ): Promise<Token> {
      loading.value = true;
      error.value = null;

      try {
        const newToken = await invoke<Token>("create_token", {
          name,
          permissions,
          expiresInDays,
        });
        tokens.value.push(newToken);
        return newToken;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to create token";
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Delete a token
     */
    async function deleteToken(id: string): Promise<void> {
      loading.value = true;
      error.value = null;

      try {
        await invoke("delete_token", { tokenId: id });
        tokens.value = tokens.value.filter(token => token.id !== id);
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to delete token";
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Regenerate a token (creates new token with same permissions)
     */
    async function regenerateToken(id: string): Promise<Token> {
      loading.value = true;
      error.value = null;

      try {
        const existingToken = tokens.value.find(token => token.id === id);
        if (!existingToken) {
          throw new Error('Token not found');
        }

        const regeneratedToken = await invoke<Token>("regenerate_token", { tokenId: id });
        
        const index = tokens.value.findIndex(token => token.id === id);
        if (index !== -1) {
          tokens.value[index] = regeneratedToken;
        }
        
        return regeneratedToken;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to regenerate token";
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Toggle token active status
     */
    async function toggleTokenStatus(id: string): Promise<void> {
      loading.value = true;
      error.value = null;
      
      try {
        const token = tokens.value.find(t => t.id === id);
        if (!token) throw new Error("Token not found");
        
        await invoke("toggle_token", { tokenId: id, isActive: !token.isActive });
        token.isActive = !token.isActive;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to toggle token status";
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Update token permissions
     */
    async function updateTokenPermissions(
      id: string, 
      permissions: string[]
    ): Promise<void> {
      loading.value = true;
      error.value = null;
      
      try {
        const token = tokens.value.find(t => t.id === id);
        if (!token) throw new Error("Token not found");

        await invoke("update_token_permissions", { tokenId: id, permissions });
        token.permissions = permissions;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to update token permissions";
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Validate a token
     */
    async function validateToken(token: string): Promise<ValidationResult> {
      try {
        return await invoke<ValidationResult>("validate_token", { token });
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Token validation failed";
        throw err;
      }
    }

    /**
     * Get token by ID
     */
    function getTokenById(id: string): Token | undefined {
      return tokens.value.find(token => token.id === id);
    }

    /**
     * Get tokens by permission
     */
    function getTokensByPermission(permission: string): Token[] {
      return tokens.value.filter(token => 
        token.isActive && token.permissions.includes(permission)
      );
    }

    /**
     * Check if token is expired
     */
    function isTokenExpired(token: Token): boolean {
      if (!token.expiresAt) return false;
      return new Date(token.expiresAt) < new Date();
    }

    /**
     * Get token expiration info
     */
    function getTokenExpirationInfo(token: Token): {
      isExpired: boolean;
      daysUntilExpiration?: number;
      expirationDate?: string;
    } {
      if (!token.expiresAt) {
        return { isExpired: false };
      }
      
      const expirationDate = new Date(token.expiresAt);
      const now = new Date();
      const isExpired = expirationDate < now;
      
      if (isExpired) {
        return { isExpired: true, expirationDate: expirationDate.toISOString().split('T')[0] };
      }
      
      const daysUntilExpiration = Math.ceil(
        (expirationDate.getTime() - now.getTime()) / (1000 * 60 * 60 * 24)
      );
      
      return {
        isExpired: false,
        daysUntilExpiration,
        expirationDate: expirationDate.toISOString().split('T')[0],
      };
    }

    /**
     * Clean up expired tokens
     */
    async function cleanupExpiredTokens(): Promise<void> {
      const expiredTokenIds = expiredTokens.value.map(token => token.id);
      
      for (const id of expiredTokenIds) {
        try {
          await deleteToken(id);
        } catch (err) {
          console.error(`Failed to delete expired token ${id}:`, err);
        }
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
      tokens,
      loading,
      error,
      
      // Getters
      activeTokens,
      expiredTokens,
      tokenCount,
      activeTokenCount,
      
      // Actions
      loadTokens,
      createToken,
      deleteToken,
      regenerateToken,
      toggleTokenStatus,
      updateTokenPermissions,
      validateToken,
      getTokenById,
      getTokensByPermission,
      isTokenExpired,
      getTokenExpirationInfo,
      cleanupExpiredTokens,
      clearError,
    };
  }
);
