package io.redgold.app;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.Service;
import android.content.Intent;
import android.media.AudioFormat;
import android.media.AudioRecord;
import android.media.MediaRecorder;
import android.os.Build;
import android.os.IBinder;
import android.util.Log;

import androidx.core.app.NotificationCompat;

public class AudioCaptureService extends Service {
    private static final String TAG = "AudioCaptureService";
    private static final String CHANNEL_ID = "audio_capture_channel";
    private static final int NOTIFICATION_ID = 1;
    
    private AudioRecord recorder;
    private boolean isRecording = false;
    private Thread recordingThread;

    @Override
    public void onCreate() {
        super.onCreate();
        createNotificationChannel();
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        Notification notification = createNotification();
        startForeground(NOTIFICATION_ID, notification);
        
        startRecording();
        
        return START_STICKY;
    }

    private void createNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            NotificationChannel channel = new NotificationChannel(
                    CHANNEL_ID,
                    "Audio Capture",
                    NotificationManager.IMPORTANCE_LOW
            );
            channel.setDescription("Used for background audio recording");
            
            NotificationManager notificationManager = getSystemService(NotificationManager.class);
            notificationManager.createNotificationChannel(channel);
        }
    }

    private Notification createNotification() {
        NotificationCompat.Builder builder = new NotificationCompat.Builder(this, CHANNEL_ID)
                .setContentTitle("Redgold Voice Assistant")
                .setContentText("Listening...")
                .setSmallIcon(R.drawable.ic_launcher_foreground)
                .setPriority(NotificationCompat.PRIORITY_LOW);
        
        return builder.build();
    }

    private void startRecording() {
        if (isRecording) {
            return;
        }
        
        try {
            int sampleRate = 16000;
            int bufferSize = AudioRecord.getMinBufferSize(
                    sampleRate,
                    AudioFormat.CHANNEL_IN_MONO,
                    AudioFormat.ENCODING_PCM_16BIT
            );
            
            recorder = new AudioRecord(
                    MediaRecorder.AudioSource.MIC,
                    sampleRate,
                    AudioFormat.CHANNEL_IN_MONO,
                    AudioFormat.ENCODING_PCM_16BIT,
                    bufferSize
            );
            
            recorder.startRecording();
            isRecording = true;
            
            recordingThread = new Thread(() -> {
                short[] buffer = new short[bufferSize];
                while (isRecording) {
                    int read = recorder.read(buffer, 0, buffer.length);
                    if (read > 0) {
                        // Process audio data here
                        // This is where you would send the audio data to your AI pipeline
                        processAudioData(buffer, read);
                    }
                }
            });
            
            recordingThread.start();
            Log.d(TAG, "Background recording started");
        } catch (Exception e) {
            Log.e(TAG, "Error starting recording", e);
        }
    }
    
    private void processAudioData(short[] buffer, int size) {
        // This is where you would process the audio data
        // For example, you could:
        // 1. Convert to the format needed by your AI model
        // 2. Run voice activity detection
        // 3. Send to a cloud API or local model for processing
        // 4. Notify the app of any results via events
        
        // For now, we'll just log the max amplitude for debugging
        if (size > 0) {
            short max = 0;
            for (int i = 0; i < size; i++) {
                max = (short) Math.max(max, Math.abs(buffer[i]));
            }
            
            // Only log occasionally to avoid flooding the logs
            if (Math.random() < 0.01) {
                Log.d(TAG, "Max amplitude: " + max);
            }
        }
    }

    private void stopRecording() {
        isRecording = false;
        
        if (recorder != null) {
            try {
                recorder.stop();
                recorder.release();
                recorder = null;
                
                if (recordingThread != null) {
                    recordingThread.join();
                    recordingThread = null;
                }
                
                Log.d(TAG, "Background recording stopped");
            } catch (Exception e) {
                Log.e(TAG, "Error stopping recording", e);
            }
        }
    }

    @Override
    public void onDestroy() {
        stopRecording();
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}