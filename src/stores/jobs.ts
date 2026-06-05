import { defineStore } from "pinia";
import { ref, computed } from "vue";
import type { PrintJob, PrintRequest } from "../types";
import { isTauri, checkIsTauri } from "../utils/tauri";

import { invoke } from "@tauri-apps/api/core";

// Type-safe invoke function
type InvokeFunction = <T = unknown>(cmd: string, args?: Record<string, unknown>) => Promise<T>;



/**
 * Print job management store for handling print operations
 */
export const useJobStore = defineStore(
  "jobs",
  () => {
    // State
    const jobs = ref<PrintJob[]>([]);
    const loading = ref(false);
    const error = ref<string | null>(null);

    // Getters
    const activeJobs = computed(() => 
      jobs.value.filter(job => 
        job.status === 'pending' || job.status === 'queued' || job.status === 'printing'
      )
    );
    
    const completedJobs = computed(() => 
      jobs.value.filter(job => job.status === 'completed')
    );
    
    const failedJobs = computed(() => 
      jobs.value.filter(job => job.status === 'failed')
    );
    
    const recentJobs = computed(() => 
      jobs.value
        .slice()
        .sort((a, b) => 
          new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime()
        )
        .slice(0, 10)
    );

    const jobStats = computed(() => ({
      total: jobs.value.length,
      active: activeJobs.value.length,
      completed: completedJobs.value.length,
      failed: failedJobs.value.length,
      pending: jobs.value.filter(j => j.status === 'pending' || j.status === 'queued').length,
      printing: jobs.value.filter(j => j.status === 'printing').length,
      cancelled: jobs.value.filter(j => j.status === 'cancelled').length,
    }));

    // Actions
    /**
     * Load all print jobs from backend
     */
    async function loadJobs(): Promise<void> {
      loading.value = true;
      error.value = null;
      
      const runtimeIsTauri = checkIsTauri();
      if (!runtimeIsTauri) {
        console.log('Development mode: Loading mock jobs');
        jobs.value = [];
        loading.value = false;
        return;
      }
      
      try {
        const loadedJobs = await invoke<PrintJob[]>("get_jobs");
        jobs.value = loadedJobs;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to load jobs";
        console.error("Failed to load jobs:", err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Create a new print job
     */
    async function createJob(request: PrintRequest): Promise<PrintJob> {
      loading.value = true;
      error.value = null;
      
      try {
        // Convert PrintRequest to proper format for Tauri invoke
        const requestData = {
          printerId: request.printerId,
          document: request.document,
          documentData: request.document,
          documentType: request.documentType,
          options: request.options
        };
        const newJob = await invoke<PrintJob>("create_print_job", { request: requestData });
        jobs.value.unshift(newJob);
        return newJob;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to create job";
        console.error('Failed to create job:', err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Update job status and progress
     */
    async function updateJobStatus(
      id: string, 
      status: PrintJob['status'], 
      progress?: number
    ): Promise<void> {
      const job = jobs.value.find(j => j.id === id);
      if (!job) {
        throw new Error('Job not found');
      }
      
      if (!invoke) {
        console.log(`Development mode: Job ${id} status updated locally to ${status}`);
        job.status = status;
        if (progress !== undefined) {
          job.progress = progress;
        }
        
        // Set completion time if job is completed or failed
        if (status === 'completed' || status === 'failed' || status === 'cancelled') {
          job.completedAt = new Date().toISOString();
        }
        return;
      }
      
      try {
        await invoke("update_job_status", { jobId: id, status });
        
        job.status = status;
        if (progress !== undefined) {
          job.progress = progress;
        }
        
        // Set completion time if job is completed or failed
        if (status === 'completed' || status === 'failed' || status === 'cancelled') {
          job.completedAt = new Date().toISOString();
        }
      } catch (err) {
        console.error(`Failed to update job status for ${id}:`, err);
        if (isTauri) throw err;
        // In development mode, still update locally
        job.status = status;
        if (progress !== undefined) {
          job.progress = progress;
        }
        if (status === 'completed' || status === 'failed' || status === 'cancelled') {
          job.completedAt = new Date().toISOString();
        }
      }
    }

    /**
     * Cancel a print job
     */
    async function cancelJob(id: string): Promise<void> {
      loading.value = true;
      error.value = null;
      
      try {
        await invoke("cancel_job", { jobId: id });
        const job = jobs.value.find(j => j.id === id);
        if (job) {
          job.status = 'cancelled';
          job.completedAt = new Date().toISOString();
        }
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to cancel job";
        console.error('Failed to cancel job:', err);
        throw err;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Retry a failed print job
     */
    async function retryJob(id: string): Promise<PrintJob> {
      loading.value = true;
      error.value = null;
      
      const existingJob = jobs.value.find(j => j.id === id);
      if (!existingJob) {
        throw new Error('Job not found');
      }
      
      if (!invoke) {
        console.log(`Development mode: Job ${id} retried locally`);
        const retriedJob: PrintJob = {
          ...existingJob,
          id: `mock-job-retry-${Date.now()}`,
          status: 'pending',
          progress: 0,
          createdAt: new Date().toISOString(),
          completedAt: undefined,
          errorMessage: undefined
        };
        
        jobs.value.unshift(retriedJob);
        loading.value = false;
        return retriedJob;
      }
      
      try {
        const retriedJob = await invoke<PrintJob>("retry_job", { jobId: id });
        
        // Replace the old job with the retried one
        const index = jobs.value.findIndex(j => j.id === id);
        if (index !== -1) {
          jobs.value[index] = retriedJob;
        }
        
        return retriedJob;
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to retry print job";
        console.warn('Failed to retry print job:', err);
        if (isTauri) throw err;
        
        // Return mock retried job on error in development
        const mockJob: PrintJob = {
          ...existingJob,
          id: `mock-job-retry-${Date.now()}`,
          status: 'pending',
          progress: 0,
          createdAt: new Date().toISOString(),
          completedAt: undefined,
          errorMessage: undefined
        };
        
        jobs.value.unshift(mockJob);
        return mockJob;
      } finally {
        loading.value = false;
      }
    }

    /**
     * Delete a print job
     */
    async function deleteJob(id: string): Promise<void> {
      loading.value = true;
      error.value = null;
      
      if (!invoke) {
        console.log(`Development mode: Job ${id} deleted locally`);
        jobs.value = jobs.value.filter(job => job.id !== id);
        loading.value = false;
        return;
      }
      
      try {
        await invoke("delete_job", { jobId: id });
        jobs.value = jobs.value.filter(job => job.id !== id);
      } catch (err) {
        error.value = err instanceof Error ? err.message : "Failed to delete print job";
        console.warn('Failed to delete print job:', err);
        if (isTauri) throw err;
        // In development mode, still delete locally
        jobs.value = jobs.value.filter(job => job.id !== id);
      } finally {
        loading.value = false;
      }
    }

    /**
     * Get job by ID
     */
    function getJobById(id: string): PrintJob | undefined {
      return jobs.value.find(job => job.id === id);
    }

    /**
     * Get jobs by status
     */
    function getJobsByStatus(status: PrintJob['status']): PrintJob[] {
      return jobs.value.filter(job => job.status === status);
    }

    /**
     * Get jobs by printer ID
     */
    function getJobsByPrinter(printerId: string): PrintJob[] {
      return jobs.value.filter(job => job.printerId === printerId);
    }

    /**
     * Get jobs by token ID
     */
    function getJobsByToken(tokenId: string): PrintJob[] {
      return jobs.value.filter(job => job.tokenId === tokenId);
    }

    /**
     * Get job history with pagination
     */
    function getJobHistory(limit = 50, offset = 0): PrintJob[] {
      return jobs.value
        .slice()
        .sort((a, b) => 
          new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime()
        )
        .slice(offset, offset + limit);
    }

    /**
     * Get job duration in milliseconds
     */
    function getJobDuration(job: PrintJob): number | null {
      if (!job.completedAt) return null;
      
      const start = new Date(job.createdAt);
      const end = new Date(job.completedAt);
      
      return end.getTime() - start.getTime();
    }

    /**
     * Get formatted job duration
     */
    function getFormattedJobDuration(job: PrintJob): string {
      const duration = getJobDuration(job);
      if (!duration) return 'In progress';
      
      const seconds = Math.floor(duration / 1000);
      const minutes = Math.floor(seconds / 60);
      const hours = Math.floor(minutes / 60);
      
      if (hours > 0) {
        return `${hours}h ${minutes % 60}m ${seconds % 60}s`;
      } else if (minutes > 0) {
        return `${minutes}m ${seconds % 60}s`;
      } else {
        return `${seconds}s`;
      }
    }

    /**
     * Get job status badge color
     */
    function getJobStatusColor(status: PrintJob['status']): string {
      const colors = {
        pending: 'bg-yellow-100 text-yellow-800',
        queued: 'bg-yellow-100 text-yellow-800',
        printing: 'bg-blue-100 text-blue-800',
        completed: 'bg-green-100 text-green-800',
        failed: 'bg-red-100 text-red-800',
        cancelled: 'bg-gray-100 text-gray-800',
      };
      
      return colors[status] || 'bg-gray-100 text-gray-800';
    }

    /**
     * Clear completed jobs older than specified days
     */
    async function clearOldJobs(daysOld = 30): Promise<void> {
      const cutoffDate = new Date();
      cutoffDate.setDate(cutoffDate.getDate() - daysOld);
      
      const jobsToDelete = jobs.value.filter(job => {
        if (job.status !== 'completed' && job.status !== 'failed') return false;
        
        const jobDate = new Date(job.createdAt);
        return jobDate < cutoffDate;
      });
      
      for (const job of jobsToDelete) {
        try {
          await deleteJob(job.id);
        } catch (err) {
          console.error(`Failed to delete old job ${job.id}:`, err);
        }
      }
    }

    /**
     * Export job history as JSON
     */
    function exportJobHistory(): string {
      return JSON.stringify(jobs.value, null, 2);
    }

    /**
     * Get print queue (pending and printing jobs)
     */
    function getPrintQueue(): PrintJob[] {
      return jobs.value
        .filter(job => job.status === 'pending' || job.status === 'printing')
        .sort((a, b) => 
          new Date(a.createdAt).getTime() - new Date(b.createdAt).getTime()
        );
    }

    /**
     * Clear error state
     */
    function clearError(): void {
      error.value = null;
    }

    return {
      // State
      jobs,
      loading,
      error,
      
      // Getters
      activeJobs,
      completedJobs,
      failedJobs,
      recentJobs,
      jobStats,
      
      // Actions
      loadJobs,
      createJob,
      updateJobStatus,
      cancelJob,
      retryJob,
      deleteJob,
      getJobById,
      getJobsByStatus,
      getJobsByPrinter,
      getJobsByToken,
      getJobHistory,
      getJobDuration,
      getFormattedJobDuration,
      getJobStatusColor,
      clearOldJobs,
      exportJobHistory,
      getPrintQueue,
      clearError,
    };
  },
  {
    persist: {
      key: "print-bridge-jobs",
      storage: localStorage,
    },
  }
);
