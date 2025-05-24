import { registerPlugin } from '@capacitor/core';

export interface BackgroundAudioPlugin {
  /**
   * Check if the app has microphone permission
   */
  checkPermissions(): Promise<PermissionStatus>;
  
  /**
   * Request microphone permission
   */
  requestPermissions(): Promise<PermissionStatus>;
  
  /**
   * Start the background audio service
   */
  start(): Promise<{ status: string }>;
  
  /**
   * Stop the background audio service
   */
  stop(): Promise<{ status: string }>;
  
  /**
   * Check if the background audio service is running
   */
  isRunning(): Promise<{ running: boolean }>;
}

export interface PermissionStatus {
  microphone: PermissionState;
}

export type PermissionState = 'granted' | 'denied' | 'prompt';

const BackgroundAudio = registerPlugin<BackgroundAudioPlugin>('BackgroundAudio');

export default BackgroundAudio;