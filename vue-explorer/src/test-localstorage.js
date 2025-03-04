// This file tests the localStorage functionality in the store

// Import the store
import { store } from './store';

// Function to test localStorage persistence
export function testLocalStoragePersistence() {
    console.log('Testing localStorage persistence...');
    
    // Get current config data
    const currentConfig = store.getters.getConfigData;
    console.log('Current config data:', currentConfig);
    
    // Create a test config with a timestamp to verify it's new
    const testConfig = {
        ...currentConfig,
        test: {
            timestamp: new Date().toISOString(),
            message: 'This is a test config to verify localStorage persistence'
        }
    };
    
    // Save the test config
    console.log('Saving test config to store:', testConfig);
    store.commit('setConfigData', testConfig);
    
    // Verify it was saved to localStorage
    const savedConfig = localStorage.getItem('configData');
    console.log('Config saved to localStorage:', savedConfig);
    
    // Parse the saved config
    try {
        const parsedConfig = JSON.parse(savedConfig);
        console.log('Parsed config from localStorage:', parsedConfig);
        console.log('Test successful: Config saved to localStorage');
        return true;
    } catch (error) {
        console.error('Error parsing saved config:', error);
        return false;
    }
}

// Function to verify localStorage persistence after page reload
export function verifyLocalStoragePersistence() {
    console.log('Verifying localStorage persistence after page reload...');
    
    // Get the config from localStorage
    const savedConfig = localStorage.getItem('configData');
    
    if (!savedConfig) {
        console.error('No config found in localStorage');
        return false;
    }
    
    // Parse the saved config
    try {
        const parsedConfig = JSON.parse(savedConfig);
        console.log('Parsed config from localStorage:', parsedConfig);
        
        // Check if the test property exists
        if (parsedConfig.test && parsedConfig.test.timestamp) {
            console.log('Test successful: Config persisted in localStorage');
            console.log('Timestamp:', parsedConfig.test.timestamp);
            return true;
        } else {
            console.warn('Config found in localStorage, but test property is missing');
            return false;
        }
    } catch (error) {
        console.error('Error parsing saved config:', error);
        return false;
    }
}

// Export a function to add this test to the window object
export function addTestToWindow() {
    window.testLocalStorage = {
        test: testLocalStoragePersistence,
        verify: verifyLocalStoragePersistence
    };
    console.log('LocalStorage test functions added to window.testLocalStorage');
}
