package io.redgold.app;

import android.Manifest;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.os.Build;
import android.util.Log;

import androidx.annotation.RequiresApi;
import androidx.core.content.ContextCompat;

import com.getcapacitor.JSObject;
import com.getcapacitor.PermissionState;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;
import com.getcapacitor.annotation.Permission;
import com.getcapacitor.annotation.PermissionCallback;

@CapacitorPlugin(
    name = "BackgroundAudio",
    permissions = {
        @Permission(
            alias = "microphone",
            strings = { Manifest.permission.RECORD_AUDIO }
        )
    }
)
public class BackgroundAudioPlugin extends Plugin {
    private static final String TAG = "BackgroundAudioPlugin";

    @PluginMethod
    public void checkPermissions(PluginCall call) {
        JSObject result = new JSObject();
        
        boolean hasMicPermission = ContextCompat.checkSelfPermission(
                getContext(), 
                Manifest.permission.RECORD_AUDIO
        ) == PackageManager.PERMISSION_GRANTED;
        
        result.put("microphone", hasMicPermission ? "granted" : "denied");
        call.resolve(result);
    }

    @PluginMethod
    public void requestPermissions(PluginCall call) {
        if (getPermissionState("microphone") != PermissionState.GRANTED) {
            requestPermissionForAlias("microphone", call, "permissionsCallback");
        } else {
            JSObject result = new JSObject();
            result.put("microphone", "granted");
            call.resolve(result);
        }
    }

    @PermissionCallback
    private void permissionsCallback(PluginCall call) {
        JSObject result = new JSObject();
        
        boolean hasMicPermission = getPermissionState("microphone") == PermissionState.GRANTED;
        result.put("microphone", hasMicPermission ? "granted" : "denied");
        
        call.resolve(result);
    }

    @RequiresApi(api = Build.VERSION_CODES.O)
    @PluginMethod
    public void start(PluginCall call) {
        if (getPermissionState("microphone") != PermissionState.GRANTED) {
            call.reject("Microphone permission is required");
            return;
        }
        
        try {
            Intent serviceIntent = new Intent(getContext(), AudioCaptureService.class);
            getContext().startForegroundService(serviceIntent);
            
            JSObject result = new JSObject();
            result.put("status", "started");
            call.resolve(result);
            
            Log.d(TAG, "Background audio service started");
        } catch (Exception e) {
            Log.e(TAG, "Error starting background audio service", e);
            call.reject("Failed to start background audio service: " + e.getMessage());
        }
    }

    @PluginMethod
    public void stop(PluginCall call) {
        try {
            Intent serviceIntent = new Intent(getContext(), AudioCaptureService.class);
            getContext().stopService(serviceIntent);
            
            JSObject result = new JSObject();
            result.put("status", "stopped");
            call.resolve(result);
            
            Log.d(TAG, "Background audio service stopped");
        } catch (Exception e) {
            Log.e(TAG, "Error stopping background audio service", e);
            call.reject("Failed to stop background audio service: " + e.getMessage());
        }
    }

    @PluginMethod
    public void isRunning(PluginCall call) {
        // This is a simple implementation that doesn't actually check if the service is running
        // In a production app, you would use ActivityManager to check if the service is running
        JSObject result = new JSObject();
        result.put("running", false);
        call.resolve(result);
    }
}