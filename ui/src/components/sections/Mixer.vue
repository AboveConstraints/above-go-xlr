<template>
  <div class="mixer-wrap">
    <CenteredContainer>
    <!-- Inputs tab -->
    <template v-if="activeTab === 'inputs'">
      <MixAssignment v-if="submixEnabled()"/>

      <GroupContainer v-if="!submixEnabled()">
        <template #title>
          <Segmented :options="tabOptions" v-model="activeTab" :label="$t('message.navigation.mixer')"/>
        </template>
        <template v-if="isSubMixSupported()" #right>
          <Toggle id="submix_enabled" :model-value="submixEnabled()" @update:model-value="setSubmixEnabled"
                  :label="$t('message.mixer.submix')"/>
        </template>
        <template v-for="(item, index) in inputMixer" :key="item">
          <div v-if="index === hardwareCount && index > 0" class="strip-gap" aria-hidden="true"></div>
          <Slider :id="channelNames.indexOf(item)" :title="getChannelName(item)"
                  :slider-min-value="0" :slider-max-value="255" :text-min-value="0" :text-max-value="100"
                  :text-suffix="$t('message.suffixes.percentage')" :slider-value="getValue(item)"
                  :store-path="getStorePath(item)" @value-changed="valueChange">
            <template #header>
              <div class="strip-head">
                <span v-if="faderFor(item)" class="fader-badge" :style="{ '--fc': faderColour(item) }">
                  F{{ faderNumber(item) }}
                </span>
                <span v-else class="fader-badge empty" aria-hidden="true"></span>
                <button v-if="faderFor(item)" class="strip-name link" :title="$t('message.mixer.strip.open')"
                        @click="openCard(item)">{{ getChannelName(item) }}</button>
                <span v-else class="strip-name">{{ getChannelName(item) }}</span>
              </div>
            </template>
            <template #footer>
              <button class="strip-mute" :class="{ muted: isMuted(item) }"
                      :aria-pressed="isMuted(item)"
                      :aria-label="`${getChannelName(item)}: ${isMuted(item) ? $t('message.mixer.strip.unmute') : $t('message.mixer.strip.mute')}`"
                      :title="isMuted(item) ? $t('message.mixer.strip.unmute') : $t('message.mixer.strip.mute')"
                      @click="toggleMute(item)">
                <font-awesome-icon :icon="isMuted(item) ? 'fa-solid fa-volume-xmark' : 'fa-solid fa-volume-high'"/>
              </button>
            </template>
          </Slider>
        </template>
      </GroupContainer>
      <GroupContainer v-else>
        <template #title>
          <Segmented :options="tabOptions" v-model="activeTab" :label="$t('message.navigation.mixer')"/>
        </template>
        <template v-if="isSubMixSupported()" #right>
          <Toggle id="submix_enabled" :model-value="submixEnabled()" @update:model-value="setSubmixEnabled"
                  :label="$t('message.mixer.submix')"/>
        </template>
        <SubmixSlider v-for="item in inputMixer" :key="item" :id="channelNames.indexOf(item)"
                      :title="getChannelName(item)" :slider-min-value="0" :slider-max-value="255"
                      :text-min-value="0" :text-max-value="100" :text-suffix="$t('message.suffixes.percentage')"
                      :slider-a-value="getValue(item)" :slider-b-value="getSubmixValue(item)"
                      :submix-linked="isSubMixLinked(item)" :dimmed="isSubmixDimmed(item)"
                      :store-path="getSubmixPaths(item)" @value-changed="submixValueChange"
                      @submix-linked="submixLinkChanged"
        />
      </GroupContainer>
    </template>

    <!-- Outputs tab -->
    <template v-if="activeTab === 'outputs'">
      <GroupContainer>
        <template #title>
          <Segmented :options="tabOptions" v-model="activeTab" :label="$t('message.navigation.mixer')"/>
        </template>
        <Slider v-for="item in outputMixer" :key="item" :id="channelNames.indexOf(item)"
                :title="getChannelName(item)" :slider-min-value="0" :slider-max-value="255"
                :text-min-value="0" :text-max-value="100" :text-suffix="$t('message.suffixes.percentage')"
                :slider-value="getValue(item)" :store-path="getStorePath(item)" @value-changed="valueChange"
                v-show="!submixEnabled() || !submixHide.includes(item)"
        />
      </GroupContainer>
    </template>
  </CenteredContainer>
  </div>
</template>

<script>
import Slider from "../slider/Slider.vue";
import {
  ChannelName,
  channelNameToInputDevice,
  InputMixer,
  OutputDevice,
  OutputMixer,
  OutputMixerSubmixHidden,
} from "@/util/mixerMapping";
import {store} from "@/store";
import {websocket} from "@/util/sockets";
import GroupContainer from "@/components/containers/GroupContainer.vue";
import ExpandoGroupContainer from "@/components/containers/ExpandoGroupContainer.vue";
import SubmixSlider from "@/components/slider/SubmixSlider.vue";
import CenteredContainer from "@/components/containers/CenteredContainer.vue";
import MixAssignment from "@/components/sections/mixer/MixAssignment.vue";
import Toggle from "@/components/design/Toggle.vue";
import Segmented from "@/components/design/Segmented.vue";

export default {
  name: "MixerTop",
  components: {Toggle, Segmented, MixAssignment, CenteredContainer, SubmixSlider, GroupContainer, ExpandoGroupContainer, Slider},

  data() {
    return {
      outputMixer: OutputMixer,
      submixHide: OutputMixerSubmixHidden,
      outputDevices: OutputDevice,
      channelNames: ChannelName,

      activeTab: 'inputs',
      updatesPaused: false,
      volumes: [],
      softMuted: {},  // channel -> volume to restore (channels without a fader)
    }
  },

  created() {
    this.loadSoftMuted();
  },

  methods: {
    faderFor(channel) {
      const status = store.getActiveDevice()?.fader_status;
      if (!status) return undefined;
      return ["A", "B", "C", "D"].find(f => status[f]?.channel === channel);
    },

    faderNumber(channel) {
      return ["A", "B", "C", "D"].indexOf(this.faderFor(channel)) + 1;
    },

    faderColour(channel) {
      // The fader's brighter colour (one of top/bottom is often near-black)
      const colours = store.getActiveDevice()?.lighting?.faders?.[this.faderFor(channel)]?.colours;
      if (!colours) return "var(--ag-accent)";
      const light = hex => {
        const n = parseInt(hex, 16);
        return 0.2126 * (n >> 16 & 255) + 0.7152 * (n >> 8 & 255) + 0.0722 * (n & 255);
      };
      const best = [colours.colour_one, colours.colour_two]
        .filter(c => /^[0-9A-Fa-f]{6}$/.test(c))
        .sort((x, y) => light(y) - light(x))[0];
      return best && light(best) > 30 ? `#${best}` : "var(--ag-accent)";
    },

    // Muted by volume: at 0 with a level to go back to (channels without a fader,
    // which have no hardware mute)
    isSoftMuted(channel) {
      return store.getActiveDevice().levels.volumes[channel] === 0 && this.softMuted[channel] !== undefined;
    },

    isMuted(channel) {
      if (this.isSoftMuted(channel)) return true;
      const fader = this.faderFor(channel);
      if (!fader) return false;
      const state = store.getActiveDevice().fader_status[fader]?.mute_state;
      return state !== undefined && state !== "Unmuted";
    },

    toggleMute(channel) {
      const volumes = store.getActiveDevice().levels.volumes;
      const saved = {...this.softMuted};
      const setVolume = volume => {
        this.softMuted = saved;
        localStorage.setItem(this.softMuteKey(), JSON.stringify(saved));
        volumes[channel] = volume;
        websocket.send_command(store.getActiveSerial(), {"SetVolume": [channel, volume]});
      };

      // A volume mute (possibly from the other fader layer) is always undone first
      if (this.isSoftMuted(channel)) {
        const volume = saved[channel] || 191;
        delete saved[channel];
        setVolume(volume);
        return;
      }

      const fader = this.faderFor(channel);
      if (fader) {
        websocket.send_command(store.getActiveSerial(), {
          "SetFaderMuteState": [fader, this.isMuted(channel) ? "Unmuted" : "MutedToX"]
        });
        return;
      }

      saved[channel] = volumes[channel] || 191;
      setVolume(0);
    },

    softMuteKey() {
      return `above.softMute.${store.getActiveSerial()}`;
    },

    loadSoftMuted() {
      try {
        this.softMuted = JSON.parse(localStorage.getItem(this.softMuteKey())) || {};
      } catch {
        this.softMuted = {};
      }
    },

    openCard(channel) {
      window.dispatchEvent(new CustomEvent("ag-open-device-card", {detail: this.faderFor(channel)}));
    },

    getChannelName(channel) {
      return this.$t(`message.channels.${channel}`);
    },

    valueChange(id, volume, last) {
      let str_id = this.channelNames[id];
      let command = undefined;

      command = {
        "SetVolume": [
          str_id,
          volume
        ]
      };

      if (!this.updatesPaused || last) {
        this.updatesPaused = true;
        websocket.send_command(store.getActiveSerial(), command).then(() => this.updatesPaused = false);
      }

      store.getActiveDevice().levels.volumes[str_id] = volume;
    },

    submixValueChange(id, volume, side, last) {
      let str_id = this.channelNames[id];
      let command = undefined;
      if (side === 'A') {
        command = {
          "SetVolume": [str_id, volume]
        };
        store.getActiveDevice().levels.volumes[str_id] = volume;
      } else {
        command = {
          "SetSubMixVolume": [str_id, volume]
        };
        store.getActiveDevice().levels.submix.inputs[str_id].volume = volume;
      }

      if (!this.updatesPaused || last) {
        this.updatesPaused = true;
        websocket.send_command(store.getActiveSerial(), command).then(() => this.updatesPaused = false);
      }

      if (store.getActiveDevice().levels.submix.inputs[str_id].linked) {
        if (side === 'A') {
          this.syncSubmix(str_id, volume);
        } else {
          this.syncMix(str_id, volume);
        }
      }
    },

    syncMix(name, volume) {
      let ratio = store.getActiveDevice().levels.submix.inputs[name].ratio;

      // Calculate the Main volume..
      let calculated_volume = parseInt(volume) / ratio;
      store.getActiveDevice().levels.volumes[name] = Math.min(Math.floor(calculated_volume), 255);
    },

    syncSubmix(name, volume) {
      let ratio = store.getActiveDevice().levels.submix.inputs[name].ratio;

      // Calculate the Submix Volume..
      let calculated_volume = Math.min(parseInt(volume) * ratio, 255);
      store.getActiveDevice().levels.submix.inputs[name].volume = Math.max(Math.floor(calculated_volume), 0);
    },

    getValue(id) {
      if (id === 11) {
        return store.getActiveDevice().levels.bleep;
      }
      return store.getActiveDevice().levels.volumes[id];
    },

    getSubmixValue(name) {
      return store.getActiveDevice().levels.submix.inputs[name].volume;
    },

    getStorePath(id) {
      return "/mixers/" + store.getActiveSerial() + "/levels/volumes/" + id;
    },

    getSubmixPaths(id) {
      return this.getStorePath(id) + ";/mixers/" + store.getActiveSerial() + "/levels/submix/inputs/" + id + "/volume"
    },

    isSubMixLinked(name) {
      return store.getActiveDevice().levels.submix.inputs[name].linked;
    },

    isSubmixDimmed(name) {
      // Get the Active Monitor...
      let monitor = store.getActiveDevice().levels.output_monitor;
      return !store.getActiveDevice().router[channelNameToInputDevice(name)][monitor];
    },

    submixEnabled() {
      if (!this.isSubMixSupported()) {
        return false;
      }

      return store.getActiveDevice().levels.submix !== null;
    },

    setSubmixEnabled(enabled) {
      let command = {
        "SetSubMixEnabled": enabled
      };

      websocket.send_command(store.getActiveSerial(), command);
    },

    isSubMixSupported() {
      return store.getActiveDevice().levels.submix_supported;
    },

    getOutputMix(name) {
      return store.getActiveDevice().levels.submix.outputs[name];
    },

    submixLinkChanged(id, value) {
      let str_id = this.channelNames[id];
      let command = {
        "SetSubMixLinked": [str_id, value]
      };
      websocket.send_command(store.getActiveSerial(), command);
    }
  },

  computed: {
    tabOptions() {
      return [
        {id: 'inputs', label: this.$t('message.mixer.inputs')},
        {id: 'outputs', label: this.$t('message.mixer.outputs')},
      ];
    },

    // How many of the shown input channels sit on a physical fader (they come first)
    // The gap sits after the main-layer channels (4 when known)
    hardwareCount() {
      return this.mainChannels.length;
    },

    /**
     * The channels on faders A-D in the normal layer. While the device shows the
     * second fader layer the daemon only reports the layer's channels, so the
     * normal layout is remembered from the last time it was showing.
     */
    mainChannels() {
      const device = store.getActiveDevice();
      if (!device || !device.fader_status) return [];
      const key = `above.mainFaders.${store.getActiveSerial()}`;

      if (!device.fader_layer_active) {
        const main = ["A", "B", "C", "D"]
          .map(f => device.fader_status[f]?.channel)
          .filter(c => c && InputMixer.includes(c));
        const json = JSON.stringify(main);
        if (localStorage.getItem(key) !== json) localStorage.setItem(key, json);
        return main;
      }

      try {
        const saved = JSON.parse(localStorage.getItem(key));
        if (Array.isArray(saved) && saved.every(c => InputMixer.includes(c))) return saved;
      } catch {
        // fall through
      }
      // Never seen the normal layer: the channels the layer isn't using
      const onFaders = Object.values(device.fader_status).map(f => f.channel);
      return InputMixer.filter(c => !onFaders.includes(c)).slice(0, 4);
    },

    /**
     * Orders the Inputs panel like the device's normal layout: the main fader
     * channels first (A-D), then the rest. The order stays put when the second
     * fader layer is switched on; only the F1-F4 badges move.
     */
    inputMixer() {
      const main = this.mainChannels;
      return [...main, ...InputMixer.filter(c => !main.includes(c))];
    },
  }
}
</script>

<style scoped>
.strip-gap {
  width: 1px;
  margin: 6px 8px;
  align-self: stretch;
  background: var(--ag-divider);
}

.strip-head {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding-bottom: 10px;
}

.fader-badge {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  height: 18px;
  padding: 0 7px;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--fc) 55%, transparent);
  background: color-mix(in srgb, var(--fc) 14%, transparent);
  color: var(--ag-text);
  font-size: 10.5px;
  font-weight: 700;
  letter-spacing: 0.06em;
}

.fader-badge::before {
  content: "";
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--fc);
  box-shadow: 0 0 6px var(--fc);
}

.fader-badge.empty {
  visibility: hidden;
}

.strip-name {
  padding: 0 4px;
  border: none;
  background: none;
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  white-space: nowrap;
  opacity: 0.8;
}

.strip-name.link {
  cursor: pointer;
  border-radius: var(--ag-radius-sm);
}

.strip-name.link:hover {
  opacity: 1;
  text-decoration: underline;
  text-underline-offset: 3px;
}

.strip-mute {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 28px;
  margin-top: 8px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  background: var(--ag-bg);
  color: var(--ag-text-dim);
  font-size: 13px;
  cursor: pointer;
  transition: all var(--ag-speed) ease;
}

.strip-mute:hover {
  color: var(--ag-text);
  border-color: var(--ag-text-dim);
}

.strip-mute.muted {
  border-color: var(--ag-accent);
  background: color-mix(in srgb, var(--ag-accent) 22%, transparent);
  color: var(--ag-text);
}

.strip-mute.placeholder {
  visibility: hidden;
}
label {
  color: var(--ag-text);
}

.mixer-wrap {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
}






</style>
