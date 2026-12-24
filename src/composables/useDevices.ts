import { invoke } from "@tauri-apps/api/core";
import { onMounted, onUnmounted, ref } from "vue";
import { isRecentlySeen } from "../utils/time";

export interface Device {
  id: string;
  name: string;
  ip: string;
  all_ips: string[];
  port: number;
  last_seen: number;
  /** Pairing state from the backend. "needs_repair": paired before keys were verified. */
  trust: "paired" | "needs_repair" | "none";
  isTrusted?: boolean;
  isReachable?: boolean;
}

/** Reachable now, or announced on the network recently. */
export const isDeviceOnline = (d: Device): boolean => Boolean(d.isReachable) || isRecentlySeen(d.last_seen);

export function useDevices() {
  const devices = ref<Device[]>([]);
  const isDiscovering = ref(false);
  const error = ref<string | null>(null);
  let pollInterval: number | null = null;

  const startDiscovery = async () => {
    try {
      await invoke("start_discovery");
      error.value = null;
      fetchDevices();
    } catch (e) {
      console.error("Failed to start discovery:", e);
      error.value = String(e);
    }
  };

  const testConnectivity = async (ip: string, port: number): Promise<boolean> => {
    try {
      return await invoke<boolean>("test_device_connectivity", { ip, port });
    } catch {
      return false;
    }
  };

  const findReachableIp = async (deviceId: string): Promise<string | null> => {
    try {
      return await invoke<string | null>("find_reachable_device_ip", { deviceId });
    } catch {
      return null;
    }
  };

  const fetchDevices = async () => {
    try {
      const result = await invoke<Device[]>("get_discovered_devices");
      // Check connectivity concurrently for all devices
      await Promise.all(result.map(async (device) => {
        device.isTrusted = device.trust === "paired";
        // Test connectivity to primary IP
        device.isReachable = await testConnectivity(device.ip, device.port);
      }));
      devices.value = result;
    } catch (e) {
      error.value = "Failed to fetch devices";
    }
  };

  const triggerScan = async () => {
    isDiscovering.value = true;
    await startDiscovery();
    
    // Aggressively poll for devices during the 5-second scan window
    // since mDNS responses arrive asynchronously.
    let scanCount = 0;
    const scanInterval = setInterval(() => {
      fetchDevices();
      scanCount++;
      if (scanCount >= 5) {
        clearInterval(scanInterval);
        isDiscovering.value = false;
      }
    }, 1000);
  };

  onMounted(() => {
    // A timed scan, like the Scan button. Discovery itself keeps running in the
    // background; `isDiscovering` only covers the scan window, so it used to
    // stick at true (and keep the Scan button disabled) after startup.
    triggerScan();
    // Poll every 15 seconds for updates in the background instead of aggressively every 3s
    pollInterval = window.setInterval(fetchDevices, 15000);
  });

  onUnmounted(() => {
    if (pollInterval) {
      clearInterval(pollInterval);
    }
  });

  return {
    devices,
    isDiscovering,
    error,
    refreshDevices: fetchDevices,
    triggerScan,
    testConnectivity,
    findReachableIp,
  };
}
