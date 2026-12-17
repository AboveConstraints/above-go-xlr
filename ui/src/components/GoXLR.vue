<template>
  <div id="main">
    <DeviceSelector v-if="!isDeviceSet()"/>
    <template v-if="isDeviceSet()">
      <div class="app-body">
        <!-- ===== Profiles sidebar (icon rail, hover to expand) — hosts brand, profiles, system & mixer toggle ===== -->
        <ProfileSidebar />

        <!-- ===== Main content ===== -->
        <main class="content">
          <div class="top-right">
            <QuickProfiles/>
            <SaveStatus/>
          </div>
          <AccentSync/>
          <h1 class="sr-only">{{ $t('message.navigation.accessibilityDeviceSection') }}</h1>
          <div aria-hidden="true" class="visualiser">
            <GoXLRVisualiser :highlighted-areas="this.visualiserHighlightAreas" @area-click="onAreaClicked"/>
          </div>
          <p v-if="showDeviceHint" class="device-hint">{{ $t('message.deviceCard.hint') }}</p>
          <DeviceCard ref="deviceCard"/>
          <Tabs ref="device-tabs" variant="pill" centered @on-change="onTabChange"
                :label="$t('message.navigation.accessibilityDeviceSection')">
            <Tab id="mixer" :name="$t('message.navigation.mixer')">
              <ContentContainer>
                <Mixer/>
              </ContentContainer>
            </Tab>
            <Tab id="mic" :name="$t('message.navigation.microphone')" selected>
              <Mic/>
            </Tab>
            <Tab id="effects" v-if="!isDeviceMini()" :name="$t('message.navigation.effects')">
              <EffectsTab ref="effects" @on-effect-preset-change="onEffectPresetChange"/>
            </Tab>
            <Tab id="sampler" v-if="!isDeviceMini()" :name="$t('message.navigation.sampler')">
              <ContentContainer>
                <SamplerTab ref="sampler" @on-sample-bank-change="onSampleBankChange"/>
              </ContentContainer>
            </Tab>
            <Tab id="routing" :name="$t('message.navigation.routing')">
              <ContentContainer>
                <Routing/>
              </ContentContainer>
            </Tab>
          </Tabs>
        </main>
      </div>
    </template>
    <VersionCheck @firmware-click="onFirmwareClicked" />
    <Language v-if="!utilitySupportsLanguages()" />
    <A11yNotifications/>

    <AccessibleModal id="firmware_update_progress_modal" ref="firmware_update_progress_modal" width="620px" :show_footer=false :show_close=false>
      <template v-slot:title>{{$t('message.system.firmwareUpdate.title')}}</template>

      <div v-if="getFirmwareUpdateState() == 'Pause'">
        {{ $t('message.system.firmwareUpdate.updatePaused', {version: getFirmwareTargetVersion()}) }}

        <ProgressBar
            :progress="getUpdateProgress()"
            :status_message="getFirmwareUpdateStateLocalized()"
            status_position="top"
        />

        <div class="modalButtonBox">
          <button @click="continueFirmwareUpdate">{{$t('message.modalButtons.continue')}}</button>
          <button @click="completeFirmwareUpdate" class="cancel">{{$t('message.modalButtons.cancel')}}</button>
        </div>
      </div>

      <div v-else-if="getFirmwareUpdateState() == 'Complete'">
        {{ $t('message.system.firmwareUpdate.completed') }}

        <ProgressBar
            :progress="getUpdateProgress()"
            :status_message="getFirmwareUpdateStateLocalized()"
            status_position="top"
        />

        <div class="modalButtonBox">
          <button @click="completeFirmwareUpdate" class="close">{{$t('message.modalButtons.close')}}</button>
        </div>
      </div>

      <div v-else-if="getFirmwareUpdateState() == 'Failed'">
        {{ $t('message.system.firmwareUpdate.failed') }}

        <ProgressBar
            :progress="getUpdateProgress()"
            :status_message="getFirmwareUpdateStateLocalized()"
            status_position="top"
        />

        <div class="modalButtonBox">
          <button @click="completeFirmwareUpdate" class="close">{{$t('message.modalButtons.close')}}</button>
        </div>
      </div>

      <div v-else>
        {{ $t('message.system.firmwareUpdate.updateInProgress') }}

        <ProgressBar
            :progress="getUpdateProgress()"
            :status_message="getFirmwareUpdateStateLocalized()"
            status_position="top"
        />
      </div>

      <!--<textarea :value="JSON.stringify(firmwareUpdateStatus, null, 2)"></textarea>-->

    </AccessibleModal>
  </div>
</template>

<script>
import A11yNotifications from "./A11yNotifications.vue";
import Faders from "./sections/Faders.vue";
import Mixer from "./sections/Mixer.vue";
import Tabs from "@/components/tabs/Tabs.vue";
import Tab from "@/components/tabs/Tab.vue";
import Routing from "@/components/sections/Routing.vue";
import Mic from "@/components/sections/Mic.vue";
import DeviceSelector from "@/components/sections/DeviceSelector.vue";
import {store} from "@/store";
import Cough from "@/components/sections/Cough.vue";
import {runWebsocket, websocket} from "@/util/sockets";
import SystemComponent from "@/components/sections/System.vue";
import SaveStatus from "@/components/SaveStatus.vue";
import QuickProfiles from "@/components/QuickProfiles.vue";
import DeviceCard from "@/components/DeviceCard.vue";
import AccentSync from "@/components/AccentSync.vue";
import ProfileSidebar from "@/components/sections/files/ProfileSidebar.vue";
import EffectsTab from "@/components/sections/EffectsTab.vue";
import {isDeviceMini} from "@/util/util";
import SamplerTab from "@/components/sections/SamplerTab.vue";
import ContentContainer from "@/components/containers/ContentContainer.vue";
import CenteredContainer from "@/components/containers/CenteredContainer.vue";
import GoXLRVisualiser from "@/components/visualisation/GoXLRVisualiser.vue";
import VersionCheck from "@/components/VersionCheck.vue";
import {HighlightArea} from "@/components/visualisation/VisualiserHelper";
import Language from "@/components/Language.vue";
import AccessibleModal from "@/components/design/modal/AccessibleModal.vue";
import ProgressBar from "@/components/design/ProgressBar.vue";

export default {
  name: "GoXLR",
  expose: ['openFirmwareUpdateProgressModal'],
  components: {
    ProgressBar,
    AccessibleModal,
    Language,
    VersionCheck,
    GoXLRVisualiser,
    SaveStatus,
    QuickProfiles,
    DeviceCard,
    AccentSync,
    A11yNotifications,
    CenteredContainer,
    ContentContainer,
    SamplerTab,
    EffectsTab,
    ProfileSidebar,
    SystemComponent,
    Cough,
    DeviceSelector,
    Routing,
    Tab,
    Tabs,
    Mixer,
    Faders,
    Mic,
  },

  computed: {
    HighlightArea() {
      return HighlightArea
    },
    firmwareUpdateStatus() {
      const updateState = store.status.firmware;

      if (this.$refs.firmware_update_progress_modal === undefined)
        return updateState;

      // open progress modal if there is an update in progress
      const isPerformingUpdate = updateState !== undefined && Object.keys(updateState).length > 0;
      if (isPerformingUpdate && !this.$refs.firmware_update_progress_modal.isOpen()) {
        this.$refs.firmware_update_progress_modal.openModal(undefined, undefined);
      } else if (!isPerformingUpdate && this.$refs.firmware_update_progress_modal.isOpen()){
        this.$refs.firmware_update_progress_modal.closeModal();
      }

      return updateState;
    }
  },

  data() {
    return {
      showDeviceHint: localStorage.getItem("above.deviceHintSeen") !== "true",
      visualiserHighlightAreas: [],
    }
  },

  methods: {
    isDeviceMini,

    loadLocale() {
      if (!this.utilitySupportsLanguages()) {
        return;
      }

      // Load up the Locale..
      let locale = store.getConfig().locale.system_locale;
      if (store.getConfig().locale.user_locale !== null) {
        locale = store.getConfig().locale.user_locale;
      }
      this.$i18n.locale = locale;
    },

    utilitySupportsLanguages() {
      if (!store.isConnected()) {
        return false;
      }

      if (store.getConfig() == undefined) {
        return false;
      }

      return store.getConfig().hasOwnProperty("locale");
    },

    isDeviceSet() {
      let ready = store.hasActiveDevice() && store.isConnected();
      return ready;
    },

    onTabChange(tab) {
      let id = tab.id;
      if (id === "configuration") {
        this.visualiserHighlightAreas = [
          HighlightArea.COUGH,
          HighlightArea.CHANNEL_A
        ];
      } else if (id === "effects") {
        // This one comes initially from the store...
        this.visualiserHighlightAreas = [
          HighlightArea[`EFFECTS_PRESET${this.$refs.effects.getActivePreset().slice(-1)}`]
        ];
      } else if (id === "sampler") {
        this.visualiserHighlightAreas = [
          HighlightArea[`SAMPLER_BANK_${this.$refs.sampler.activeBank}`]
        ];
      } else {
        this.visualiserHighlightAreas = []
      }
    },

    onFaderChannelChange(activeChannel) {
      this.visualiserHighlightAreas[this.visualiserHighlightAreas.length - 1] = HighlightArea[`CHANNEL_${activeChannel}`];
    },

    onEffectPresetChange(activePreset) {
      this.visualiserHighlightAreas = [HighlightArea[`EFFECTS_PRESET${activePreset.slice(-1)}`]];
    },

    onSampleBankChange(activeBank) {
      this.visualiserHighlightAreas = [HighlightArea[`SAMPLER_BANK_${activeBank}`]];
    },

    onFirmwareClicked() {
      if (store.getActiveDevice() === null || store.getActiveDevice() === undefined) {
        // This should never happen, the message only shows if there's an active device!
        return;
      }
      this.loadSystemTab();
    },

    onAreaClicked(area) {
      if (area.alt) {
        // Right click opens the Lighting Studio on that part of the device
        const name = Object.keys(HighlightArea).find(k => HighlightArea[k] === area.area);
        window.dispatchEvent(new CustomEvent("ag-open-lighting", {detail: name}));
        return;
      }

      switch (area.area) {
        case HighlightArea.COUGH: {
          this.loadConfigurationTab();
          break;
        }
        case HighlightArea.CHANNEL_A:
          this.loadConfigurationTab("A");
          break;
        case HighlightArea.CHANNEL_B:
          this.loadConfigurationTab("B");
          break;
        case HighlightArea.CHANNEL_C:
          this.loadConfigurationTab("C");
          break;
        case HighlightArea.CHANNEL_D: {
          this.loadConfigurationTab("D");
          break;
        }
        case HighlightArea.SAMPLER_BANK_A: {
          this.loadSampleBank("A");
          break;
        }
        case HighlightArea.SAMPLER_BANK_B: {
          this.loadSampleBank("B");
          break;
        }
        case HighlightArea.SAMPLER_BANK_C: {
          this.loadSampleBank("C");
          break;
        }
        case HighlightArea.EFFECTS_PRESET1: {
          this.loadEffectsTab("Preset1");
          break;
        }
        case HighlightArea.EFFECTS_PRESET2: {
          this.loadEffectsTab("Preset2");
          break;
        }
        case HighlightArea.EFFECTS_PRESET3: {
          this.loadEffectsTab("Preset3");
          break;
        }
        case HighlightArea.EFFECTS_PRESET4: {
          this.loadEffectsTab("Preset4");
          break;
        }
        case HighlightArea.EFFECTS_PRESET5: {
          this.loadEffectsTab("Preset5");
          break;
        }
        case HighlightArea.EFFECTS_PRESET6: {
          this.loadEffectsTab("Preset6");
          break;
        }
      }
    },

    // Above: clicking the device opens a card for that fader / the mic mute button
    loadConfigurationTab(channel = undefined) {
      this.$refs.deviceCard.open(channel === undefined ? "Cough" : channel);
      // The hint has done its job once the device has been used
      if (this.showDeviceHint) {
        localStorage.setItem("above.deviceHintSeen", "true");
        this.showDeviceHint = false;
      }
    },

    onOpenDeviceCard(e) {
      if (e.detail) this.$refs.deviceCard.open(e.detail);
    },

    loadSampleBank(bank) {
      this.$refs['device-tabs'].selectTabById("sampler");
      this.$nextTick(() => {
        this.$refs.sampler.setActiveBank(bank);
      })
    },

    loadEffectsTab(preset) {
      this.$refs['device-tabs'].selectTabById("effects");
      this.$nextTick(() => {
        this.$refs.effects.onEffectSelectionChange(preset);
      });
    },

    loadSystemTab() {
      // System now lives in the sidebar (opened as a modal), not a device tab,
      // so there's no tab to navigate to here.
    },

    getFirmwareUpdateState() {
      if (this.firmwareUpdateStatus === undefined)
        return false;

      const firstDevice = Object.values(store.status.firmware)[0];
      if (firstDevice === undefined)
        return false;

      if (typeof firstDevice.state === "string")
        return firstDevice.state;

      return Object.keys(firstDevice.state)[0];
    },

    getFirmwareUpdateStateLocalized() {
      const state = this.getFirmwareUpdateState();
      if (state === false) return "";

      return this.$t(`message.system.firmwareUpdate.progress.${state[0].toLowerCase() + state.slice(1)}`) ;
    },

    continueFirmwareUpdate() {
      if (this.firmwareUpdateStatus  === undefined)
        return false;

      const firstDeviceSerial = Object.keys(store.status.firmware)[0];
      websocket.continue_firmware_update(firstDeviceSerial);
    },

    completeFirmwareUpdate() {
      if (this.firmwareUpdateStatus  === undefined)
        return false;

      const firstDeviceSerial = Object.keys(store.status.firmware)[0];
      websocket.clear_firmware_state(firstDeviceSerial);
    },

    getUpdateProgress() {
      if (this.firmwareUpdateStatus  === undefined)
        return 0;

      if (this.getFirmwareUpdateState() === "Complete")
        return 100;

      const firstDevice = Object.values(store.status.firmware)[0];
      if (firstDevice === undefined)
        return 0;

      return firstDevice.progress;
    },

    getFirmwareTargetVersion() {
      if (this.firmwareUpdateStatus  === undefined)
        return "Unknown";

      if (this.getFirmwareUpdateState() !== "Pause")
        return "Unknown";

      const firstDevice = Object.values(store.status.firmware)[0];
      const firmwareInfo = firstDevice.state["Pause"];
      return firmwareInfo.version.join('.');
    }
  },

  created() {
    runWebsocket();
  },

  mounted() {
    store.onConnected(() => {
      this.loadLocale();
    });
    window.addEventListener("ag-open-device-card", this.onOpenDeviceCard);
  },

  beforeUnmount() {
    window.removeEventListener("ag-open-device-card", this.onOpenDeviceCard);
  }
};
</script>

<style>
.screenreader-only {
  position: absolute;
  left: -10000px;
  top: 0;
  width: 1px;
  height: 1px;
  overflow: hidden;
}

#main {
  width: 100%;
  font-size: var(--ag-fs-md);
}
</style>

<style scoped>
/* ===== App shell ===== */
.app-body {
  display: flex;
  align-items: stretch;
  min-height: 100vh;
  box-sizing: border-box;
}

/* ===== Content ===== */
.content {
  flex: 1;
  min-width: 0;
  padding: 18px 12px;
}

.visualiser {
  width: 100%;
  max-width: 250px;
  margin: 0 auto 18px auto;
}

.top-right {
  position: fixed;
  top: 12px;
  right: 18px;
  z-index: 30;
  display: flex;
  align-items: center;
  gap: 8px;
}

.device-hint {
  margin: -8px 0 16px;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  text-align: center;
}


.modalButtonBox {
  display: flex;
  flex-direction: row;
  justify-content: right;
  gap: 5px;

  button {
    padding: 5px;
    color: var(--ag-text-dim);
    border: 1px solid var(--ag-text-dim);
    background-color: transparent;
    padding: 4px 8px;
    cursor: pointer;

    &:hover {
      color: var(--ag-text);
      border-color: var(--ag-text);
    }

    &.cancel {
      border-color: #c00;

      &:hover {
        border-color: #ff0000;
      }
    }

    &.close {
      border-color: var(--ag-accent-dim);

      &:hover {
        border-color: var(--ag-accent);
      }
    }
  }
}
</style>