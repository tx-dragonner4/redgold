import type { CapacitorConfig } from '@capacitor/cli';

const config: CapacitorConfig = {
  appId: 'io.redgold.app',
  appName: 'redgold-explorer',
  webDir: 'dist',
  server: {
    androidScheme: 'https',
    // Enable this to allow PWA web deployment
    // url: 'https://your-app-url.com',
    // cleartext: true
  },
  plugins: {
    // Configure permissions
    CapacitorVoiceRecorder: {
      requestAudioPermission: true
    }
  }
};

export default config;
