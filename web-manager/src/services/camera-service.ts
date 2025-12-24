import { apiClient } from '../utils/api-client';
import type { CameraWithStatus } from '../types/camera';

class CameraService {
  /**
   * Fetch all cameras with their status
   */
  async getCameras(): Promise<CameraWithStatus[]> {
    return apiClient.get<CameraWithStatus[]>('/cameras');
  }

  /**
   * Get a specific camera by ID
   */
  async getCamera(id: string): Promise<CameraWithStatus> {
    return apiClient.get<CameraWithStatus>(`/cameras/${id}`);
  }

  /**
   * Enable a camera
   */
  async enableCamera(id: string): Promise<CameraWithStatus> {
    return apiClient.post<CameraWithStatus>(`/cameras/${id}/enable`, {});
  }

  /**
   * Disable a camera
   */
  async disableCamera(id: string): Promise<CameraWithStatus> {
    return apiClient.post<CameraWithStatus>(`/cameras/${id}/disable`, {});
  }

  /**
   * Update camera configuration
   */
  async updateCamera(
    id: string,
    updates: Partial<CameraWithStatus>
  ): Promise<CameraWithStatus> {
    return apiClient.put<CameraWithStatus>(`/cameras/${id}`, updates);
  }

  /**
   * Delete a camera
   */
  async deleteCamera(id: string): Promise<{ message: string; camera_id: string }> {
    return apiClient.delete(`/cameras/${id}`);
  }
}

export const cameraService = new CameraService();
