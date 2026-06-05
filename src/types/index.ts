/**
 * Core data types for Print My Bridge application
 */

// Token Management Types
export interface Token {
  id: string;
  name: string;
  token?: string; // Only shown once during creation
  tokenHash: string; // Stored hash
  permissions: string[];
  createdAt: string;
  expiresAt?: string;
  isActive: boolean;
}

export interface ValidationResult {
  valid: boolean;
  permissions: string[];
  expiresAt?: string;
}

// Printer Management Types
export interface Printer {
  id: string;
  name: string;
  systemName: string;
  status: 'online' | 'offline' | 'busy' | 'error';
  isDefault: boolean;
  capabilities: PrinterCapabilities;
  lastSeen: string;
}

export interface PrinterCapabilities {
  color: boolean;
  duplex: boolean;
  paperSizes: string[];
  maxResolution: string;
}

// Print Job Types
export type JobStatus = 'pending' | 'queued' | 'printing' | 'completed' | 'failed' | 'cancelled';

export interface PrintJob {
  id: string;
  tokenId: string;
  printerId: string;
  documentType: 'pdf' | 'html' | 'image';
  status: JobStatus;
  options: {
    copies?: number;
    orientation?: 'portrait' | 'landscape';
    paperSize?: string;
    color?: boolean;
    duplex?: boolean;
  };
  progress: number;
  createdAt: string;
  completedAt?: string;
  errorMessage?: string;
}

export interface PrintRequest {
  tokenId?: string;
  printerId?: string;
  document: string; // Base64 encoded or URL
  documentType: 'pdf' | 'html' | 'image';
  options?: {
    copies?: number;
    orientation?: 'portrait' | 'landscape';
    paperSize?: string;
    color?: boolean;
    duplex?: boolean;
  };
}

// CORS Configuration Types
export interface CorsDomain {
  id: string;
  domain: string;
  isActive: boolean;
  createdAt: string;
}

// Application Settings Types
export interface AppSettings {
  serverPort: number;
  enableLogging: boolean;
  logLevel: 'debug' | 'info' | 'warn' | 'error';
  autoStartServer: boolean;
  minimizeToTray: boolean;
  checkForUpdates: boolean;
  maxJobHistory: number;
  tokenExpirationDays: number;
}

// API Response Types
export interface ApiResponse<T = any> {
  success: boolean;
  data?: T;
  error?: string;
  message?: string;
}

// System Status Types
export interface SystemStatus {
  serverRunning: boolean;
  serverPort: number;
  activeConnections: number;
  totalPrintJobs: number;
  activePrintJobs: number;
  uptime: number;
}

// Navigation Types
export interface NavigationItem {
  name: string;
  path: string;
  icon: string;
  badge?: number;
}
