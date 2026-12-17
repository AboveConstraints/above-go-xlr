<template>
  <ExpandoGroupContainer :title="$t('message.microphone.gate.title')" @expando-clicked="toggleAdvanced" :expanded="isAdvanced()" variant="toggle" :show-toggle="false">
      <Slider :title="$t('message.microphone.gate.threshold')" :id=1 :slider-min-value=-59 :slider-max-value=0
              :text-suffix="$t('message.suffixes.decibels')" :slider-value=getThreshold() @value-changed="setValue"
              :store-path="getStorePath('threshold')"/>
      <button v-if="!showWaveForm" class="preview-tile" @click="toggleWaveForm">
        <font-awesome-icon icon="fa-solid fa-wave-square"/>
        <span>{{ $t('message.microphone.waveform.preview') }}</span>
      </button>
      <div v-if="showWaveForm" class="meter-wrap">
        <AudioMeter ref="audioMeter" :active="showWaveForm" :fade_below="getAdjustedThreshold()" :show_estimated=true
                    :width="380" :height="168"/>
        <button class="meter-close" @click="closeWaveForm" :title="$t('message.modalButtons.close')">
          <font-awesome-icon icon="fa-solid fa-xmark" />
        </button>
      </div>

      <Slider v-show="isAdvanced()" :title="$t('message.microphone.gate.attenuation')" :id=2 :slider-min-value=0
              :slider-max-value=100 :text-suffix="$t('message.suffixes.percentage')" :slider-value=getAttenuation()
              @value-changed="setValue" :store-path="getStorePath('attenuation')"/>
      <Slider v-show="isAdvanced()" :title="$t('message.microphone.gate.attack')" :id=3 :slider-min-value=10
              :slider-max-value=2000 :text-suffix="$t('message.suffixes.milliseconds')"
              :value-map="getGateValueMap()" :slider-value=getAttack() @value-changed="setValue"
              :store-path="getStorePath('attack')"/>
      <Slider v-show="isAdvanced()" :title="$t('message.microphone.gate.release')" :id=4 :slider-min-value=10
              :slider-max-value=2000 :text-suffix="$t('message.suffixes.milliseconds')"
              :value-map="getGateValueMap()" :slider-value=getRelease() @value-changed="setValue"
              :store-path="getStorePath('release')"/>
  </ExpandoGroupContainer>
</template>

<script>
import Slider from "@/components/slider/Slider.vue";
import {store} from "@/store";
import {websocket} from "@/util/sockets";
import ExpandoGroupContainer from "@/components/containers/ExpandoGroupContainer.vue";

import AudioMeter from "@/components/sections/mic/AudioMeter.vue";

export default {
  name: "MicGate",
  components: {AudioMeter, ExpandoGroupContainer, Slider },

  data() {
    return {
      updatesPaused: false,
      showWaveForm: false,
      timeout: undefined,
    }
  },

  methods: {
    force_stop_graph() {
      if (this.showWaveForm === true) {
        // Forcefully End the Graph for the Gate..
        this.showWaveForm = false;
        clearTimeout(this.timeout);
      }
    },

    getAmount() {
      return Math.round((this.getThreshold() + 59) / 59 * 100)
    },

    getThreshold() {
      return store.getActiveDevice().mic_status.noise_gate.threshold;
    },

    getAdjustedThreshold() {
      let value = store.getActiveDevice().mic_status.noise_gate.threshold;
      if (value + 13 >= 0) {
        return 0;
      }

      // -59 means 'Off', force line to the bottom
      if (value === -59) {
        return -60;
      }

      return store.getActiveDevice().mic_status.noise_gate.threshold + 13;
    },
    closeWaveForm() {
      this.showWaveForm = false;
    },

    getAttack() {
      return store.getActiveDevice().mic_status.noise_gate.attack;
    },

    getRelease() {
      return store.getActiveDevice().mic_status.noise_gate.release;
    },

    getAttenuation() {
      return store.getActiveDevice().mic_status.noise_gate.attenuation;
    },

    isAdvanced() {
      return store.getActiveDevice().settings.display.gate === "Advanced";
    },

    toggleAdvanced() {
      let mode = (store.getActiveDevice().settings.display.gate === "Advanced" ? "Simple" : "Advanced");
      store.getActiveDevice().settings.display.gate = mode;
      websocket.send_command(store.getActiveSerial(), {"SetElementDisplayMode": ["NoiseGate", mode]})
    },

    toggleWaveForm() {
      this.showWaveForm = true;
      this.timeout = setTimeout(this.closeWaveForm, 15000);
    },

    setValue: function (id, value, last) {
      if (this.updatesPaused && !last) {
        return;
      }

      this.updatesPaused = true;
      switch (id) {
        case 0:
          this.commitValue("SetGateThreshold", this.calculateThreshold(value));
          break
        case 1:
          this.commitValue("SetGateThreshold", value);
          if (this.timeout !== undefined) {
            clearTimeout(this.timeout);
          }
          this.timeout = setTimeout(this.closeWaveForm, 15000)
          break
        case 2:
          this.commitValue("SetGateAttenuation", value);
          break
        case 3:
          this.commitValue("SetGateAttack", value);
          break
        case 4:
          this.commitValue("SetGateRelease", value);
          break
      }
    },

    commitValue: function (name, value) {
      let serial = store.getActiveSerial();

      let command = {
        [name]: value
      }
      websocket.send_command(serial, command).then(() => this.updatesPaused = false);

      switch (name) {
        case "SetGateThreshold":
          store.getActiveDevice().mic_status.noise_gate.threshold = value;
          break;
        case "SetGateAttenuation":
          store.getActiveDevice().mic_status.noise_gate.attenuation = value;
          break;
        case "SetGateAttack":
          store.getActiveDevice().mic_status.noise_gate.attack = value;
          break;
        case "SetGateRelease":
          store.getActiveDevice().mic_status.noise_gate.release = value;
          break;
      }
    },

    getGateValueMap: function () {
      return [10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160,
        170, 180, 190, 200, 250, 300, 350, 400, 450, 500, 550, 600, 650, 700, 750, 800,
        850, 900, 950, 1000, 1200, 1300, 1400, 1500, 1600, 1700, 1800, 1900, 2000];
    },

    calculateThreshold: function (value) {
      return Math.round(value / 100 * 59) - 59;
    },

    getStorePath: function (target) {
      return "/mixers/" + store.getActiveSerial() + "/mic_status/noise_gate/" + target;
    }
  }
}
</script>

<style scoped>
.meter-wrap {
  position: relative;
  display: inline-flex;
}

.preview-tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  width: 78px;
  border: 1px dashed var(--ag-divider);
  border-radius: 10px;
  background: transparent;
  color: var(--ag-text-dim);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  line-height: 1.3;
  cursor: pointer;
  transition: all var(--ag-speed) ease;
}

.preview-tile svg {
  font-size: 18px;
}

.preview-tile:hover {
  border-style: solid;
  border-color: var(--ag-accent);
  color: var(--ag-text);
  background: color-mix(in srgb, var(--ag-accent) 8%, transparent);
}

.meter-close {
  position: absolute;
  top: 8px;
  right: 8px;
  z-index: 1;
  width: 24px;
  height: 24px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(0, 0, 0, 0.45);
  border: 1px solid var(--ag-divider);
  border-radius: 50%;
  color: var(--ag-text-dim);
  cursor: pointer;
  font-size: 11px;
  transition: all var(--ag-speed) ease;
}

.meter-close:hover {
  border-color: var(--ag-accent);
  color: var(--ag-text);
}
</style>
