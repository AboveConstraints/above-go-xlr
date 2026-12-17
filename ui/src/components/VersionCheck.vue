<template>
  <div v-if="hasVersion()" class="version">
    GoXLR Above v{{getVersion()}}
    <span v-if="outdated()"> - <a :href="release_path" target="_blank"> Update Available</a></span>
    <span v-if="firmware_different()"> - <span class="click" @click="$emit('firmware-click')">Firmware {{firmware_direction()}} Available</span></span>
  </div>
  <div v-if="incompatibleDriver()" class="warning-wrap">
      <a class="warning" href="https://utility.frostycoolslug.com/update-site/drivers/TC-Helicon_GoXLR_Driver_5.68.zip" target="_blank">
        The installed drivers are incompatible with this firmware, click here to download the latest driver.
      </a>
  </div>
</template>

<script>
import {store} from "@/store";
import {driverPreVOD, firmwareSupportsMix2, hasDriverVersion, isDeviceMini, versionEqualTo, versionNewerOrEqualTo} from "@/util/util";
import AccessibleModal from "@/components/design/modal/AccessibleModal.vue";

export default {
  name: "VersionCheck",
  components: {AccessibleModal},

  data: function () {
    return {
      version: undefined,
      release_path: "#",
    }
  },

  methods: {
    getLatest() {
      fetch(this.getPath())
          .then(response => {
            if (response.status !== 200) {
              return undefined;
            }
            return response.json()
          })
          .then(data => {
            if (data === undefined || !Array.isArray(data) || data.length === 0) {
              // No releases published on the Above repo yet — don't prompt.
              return;
            }
            fetch(data[0].url)
                .then(response => response.json())
                .then(data => {
                  this.version = data.tag_name.substring(1);
                  this.release_path = data.html_url;
                })
          });
    },

    hasVersion() {
      return (store.daemonVersion() !== undefined);
    },

    getVersion() {
      return store.daemonVersion();
    },

    getFirmwareVersion() {
      if (store.getActiveDevice() === undefined) {
        return false;
      }

      if (store.getConfig() === undefined) {
        return false;
      }

      if (store.getConfig().latest_firmware !== undefined && store.getConfig().latest_firmware !== null) {
        let latest = isDeviceMini() ? store.getConfig().latest_firmware.Mini : store.getConfig().latest_firmware.Full;
        if (latest === undefined || latest === null) {
          return false;
        }

        return latest.version.join(".");
      }
      return true;
    },

    outdated() {
      if (store.daemonVersion() === undefined) {
        return false;
      }
      return this.isOutdated(store.daemonVersion(), this.version);
    },

    firmware_different() {
      if (store.getActiveDevice() === undefined) {
        return false;
      }

      if (store.getConfig() === null || store.getConfig() === undefined) {
        return false;
      }

      if (store.getConfig().latest_firmware !== undefined && store.getConfig().latest_firmware !== null) {
        let latest = isDeviceMini() ? store.getConfig().latest_firmware.Mini : store.getConfig().latest_firmware.Full;
        if (latest === undefined || latest === null) {
          return false;
        }
        latest = latest.version;

        let current = store.getActiveDevice().hardware.versions.firmware;
        return !versionEqualTo(latest, current);
      }

      // Fail Safe if versions are missing..
      return false;
    },

    firmware_direction() {
      if (store.getActiveDevice() === undefined) {
        return false;
      }

      if (store.getConfig() === null || store.getConfig() === undefined) {
        return false;
      }

      if (store.getConfig().latest_firmware !== undefined && store.getConfig().latest_firmware !== null) {
        let latest = isDeviceMini() ? store.getConfig().latest_firmware.Mini : store.getConfig().latest_firmware.Full;
        if (latest === undefined || latest === null) {
          return false;
        }
        latest = latest.version;

        let current = store.getActiveDevice().hardware.versions.firmware;
        if (versionNewerOrEqualTo(latest, current)) {
          return "Update"
        } else {
          return "Downgrade"
        }
      }

      return "UNKNOWN";
    },

    incompatibleDriver() {
      return driverPreVOD() && firmwareSupportsMix2() && hasDriverVersion();
    },

    getPath() {
      // Above fork — check our own releases, not upstream goxlr-utility.
      return "https://api.github.com/repos/AboveConstraints/above-go-xlr/releases";
    },

    isOutdated(base_version, match_version) {
      if (match_version === undefined) {
        // If we can't map the current version, assume they match to avoid bugging the user.
        return false;
      }

      let base = base_version.split(".");
      let match = match_version.split(".");

      // This isn't perfect, but it doesn't need to be. If the util is reporting a different version from github, there
      // has likely been an update, we'll deal with edge cases separately..
      if (base[0] !== match[0]) {
        return true;
      }

      if (base[1] !== match[1]) {
        return true;
      }

      if (base[2] !== undefined) {
        if (match[2] !== undefined) {
          if (base[2] !== match[2]) {
            return true;
          }
        } else {
          return true;
        }
      }

      if (base[3] !== undefined) {
        if (match[3] !== undefined) {
          if (base[3] !== match[3]) {
            return true;
          }
        } else {
          return true;
        }
      }
      return false;
    }
  },

  mounted() {
    this.getLatest();
  }
}
</script>

<style scoped>
 /* Pinned in the corner so it never adds height (and a scrollbar) under the page */
 .version {
   position: fixed;
   right: 14px;
   bottom: 6px;
   z-index: 5;
   font-family: var(--ag-font);
   font-size: 11px;
   color: var(--ag-text-dim);
   opacity: 0.55;
 }

 .version a,
 .version span.click {
   pointer-events: auto;
 }

 .version a {
   color: var(--ag-divider);
 }

 .version span.click {
   color: var(--ag-divider);
   cursor: pointer;
   text-decoration: underline;
 }

 .warning-wrap {
   text-align: center;
 }

 .warning {
   margin: auto;
   background-color: #370000;
   border: 1px solid #6e0000;
   color: var(--ag-text-dim);
   font-weight: bold;
   padding: 6px;
   text-align: center;
 }

 .warning a {
   color: var(--ag-text-dim);
   text-decoration: none;
 }
</style>
