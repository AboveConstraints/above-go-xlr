<script>
import ContentContainer from "@/components/containers/ContentContainer.vue";
import GroupContainer from "@/components/containers/GroupContainer.vue";
import RadioSelection from "@/components/lists/RadioSelection.vue";
import ColourPicker from "@/components/sections/lighting/elements/ColourPicker.vue";

import {store} from "@/store";
import {websocket} from "@/util/sockets";
import CenteredContainer from "@/components/containers/CenteredContainer.vue";
import {FontAwesomeIcon} from "@fortawesome/vue-fontawesome";
import {isDeviceMini} from "@/util/util";
import Toggle from "@/components/design/Toggle.vue";
import Segmented from "@/components/design/Segmented.vue";
import RangeRow from "@/components/design/RangeRow.vue";

export default {
  name: "LightingGlobal",
  components: {
    RangeRow,
    FontAwesomeIcon,
    Toggle,
    Segmented,
    CenteredContainer,
    ContentContainer,
    GroupContainer,
    RadioSelection,
    ColourPicker
  },

  data() {
    return {
      selected: 'Global',
      mod1Value: 0,
      mod2Value: 0,
      lock_updates: false,

      // Above: reactive lighting state. Synced from the daemon's status
      // (reactive_lighting) when available; kept locally so sliders can be dragged.
      reactive_enabled: false,
      reactive_mode: 'Spectrum',
      reactive_source: 'System',
      reactive_colour: 'B03636',
      reactive_brightness: 100,
      reactive_speed: 50,
    }
  },

  methods: {
    getNodes() {
      return [];
    },

    syncReactiveFromStatus() {
      const r = store.getActiveDevice()?.reactive_lighting;
      if (!r) return; // older daemon without reactive status
      this.reactive_enabled = r.enabled;
      this.reactive_mode = r.mode;
      this.reactive_source = r.settings.source;
      this.reactive_colour = r.settings.colour;
      this.reactive_brightness = r.settings.brightness;
      this.reactive_speed = r.settings.speed;
    },

    setReactive(enabled) {
      this.reactive_enabled = enabled;
      websocket.send_command(store.getActiveSerial(), {"SetReactiveLighting": this.reactive_enabled});
    },

    getReactiveModes() {
      return [
        { id: 'Spectrum', label: this.$t('message.lighting.global.reactive.modes.spectrum') },
        { id: 'Pulse', label: this.$t('message.lighting.global.reactive.modes.pulse') },
        { id: 'Level', label: this.$t('message.lighting.global.reactive.modes.level') },
      ];
    },

    setReactiveMode(mode) {
      this.reactive_mode = mode;
      websocket.send_command(store.getActiveSerial(), {"SetReactiveMode": mode});
    },

    getReactiveSources() {
      return [
        { id: 'System', label: this.$t('message.lighting.global.reactive.sources.system') },
        { id: 'Game', label: this.$t('message.lighting.global.reactive.sources.game') },
        { id: 'Music', label: this.$t('message.lighting.global.reactive.sources.music') },
        { id: 'Chat', label: this.$t('message.lighting.global.reactive.sources.chat') },
        { id: 'Broadcast', label: this.$t('message.lighting.global.reactive.sources.broadcast') },
        { id: 'Default', label: this.$t('message.lighting.global.reactive.sources.default') },
      ];
    },

    sendReactiveConfig() {
      websocket.send_command(store.getActiveSerial(), {
        "SetReactiveConfig": {
          source: this.reactive_source,
          colour: this.reactive_colour,
          brightness: parseInt(this.reactive_brightness),
          speed: parseInt(this.reactive_speed),
        }
      });
    },

    setReactiveSource(id) {
      this.reactive_source = id;
      this.sendReactiveConfig();
    },

    onReactiveColour(value) {
      // ColourPicker emits "#RRGGBB"
      this.reactive_colour = value.substr(1, 6);
      this.sendReactiveConfig();
    },

    getAreaOptions() {
      return [
        {
          id: 'Global',
          label: this.$t('message.lighting.global.areas.areas.global'),
        },
        {
          id: 'Accent',
          label: this.$t('message.lighting.global.areas.areas.accent')
        }
      ];
    },

    getAnimationOptions() {
      let animations = [
        {
          id: 'None',
          label: this.$t("message.lighting.global.animations.modes.none"),
        },
        {
          id: 'RetroRainbow',
          label: this.$t("message.lighting.global.animations.modes.rainbowRetro")
        },
        {
          id: 'RainbowBright',
          label: this.$t("message.lighting.global.animations.modes.rainbowBright")
        },
        {
          id: 'RainbowDark',
          label: this.$t("message.lighting.global.animations.modes.rainbowDark")
        },
        {
          id: 'Simple',
          label: this.$t("message.lighting.global.animations.modes.simple")
        },
      ];

      // Apparently Ripple isn't supported on the mini..
      if (!isDeviceMini()) {
        animations.push({
          id: 'Ripple',
          label: this.$t("message.lighting.global.animations.modes.ripple")
        });
      }
      return animations;
    },

    color() {
      return "#" + store.getActiveDevice().lighting.simple[this.selected].colour_one;
    },

    onSelectionChange(option) {
      this.selected = option
    },

    onColourChange(value) {
      if (this.selected === "Accent") {
        websocket.send_command(store.getActiveSerial(), {"SetSimpleColour": [this.selected, value.substr(1, 6)]});
      } else {
        websocket.send_command(store.getActiveSerial(), {"SetGlobalColour": value.substr(1, 6)});
      }
    },

    animationSupported() {
      return store.getActiveDevice().lighting.animation.supported;
    },

    animationModeSelected() {
      return store.getActiveDevice().lighting.animation.mode;
    },

    onAnimationModeChange(id) {
      websocket.send_command(store.getActiveSerial(), {"SetAnimationMode": id});
    },

    // Range Helpers
    getRangeColour(enabled) {
      if (enabled) {
        return "var(--ag-accent)";
      }
      return "var(--ag-accent-dim)";
    },

    // Mod1 Settings..
    isMod1Enabled() {
      return this.animationModeSelected() !== "None";
    },

    getMod1StorePath() {
      return "/mixers/" + store.getActiveSerial() + "/lighting/animation/mod1"
    },

    getMod1Value() {
      return store.getActiveDevice().lighting.animation.mod1;
    },

    setMod1Value(value) {
      value = parseInt(value);
      this.mod1Value = value;
      store.getActiveDevice().lighting.animation.mod1 = value;
      if (this.lock_updates) {
        return;
      }

      this.lock_updates = true;
      websocket.send_command(store.getActiveSerial(), {"SetAnimationMod1": value}).then(() => {
        this.lock_updates = false;
      });
    },

    // Mod2 Settings..
    isMod2Enabled() {
      let mode = this.animationModeSelected();
      return mode === "RainbowBright" || mode === "RainbowDark";
    },

    getMod2StorePath() {
      return "/mixers/" + store.getActiveSerial() + "/lighting/animation/mod2"
    },

    getMod2Value() {
      return store.getActiveDevice().lighting.animation.mod2;
    },

    setMod2Value(value) {
      value = parseInt(value);
      this.mod2Value = value;
      store.getActiveDevice().lighting.animation.mod2 = value;
      if (this.lock_updates) {
        return;
      }

      this.lock_updates = true;
      websocket.send_command(store.getActiveSerial(), {"SetAnimationMod2": value}).then(() => {
        this.lock_updates = false;
      });
    },

    mouseUp(id) {
      if (id === "mod1") {
        // Force an update with this value..
        store.getActiveDevice().lighting.animation.mod1 = this.mod1Value;
        websocket.send_command(store.getActiveSerial(), {"SetAnimationMod1": this.mod1Value});
        return;
      }

      store.getActiveDevice().lighting.animation.mod2 = this.mod2Value;
      websocket.send_command(store.getActiveSerial(), {"SetAnimationMod2": this.mod2Value});
    },

    // Waterfall Settings..
    isWaterfallEnabled() {
      let mode = this.animationModeSelected();
      return mode !== "None" && mode !== "RetroRainbow";
    },

    getWaterfallOptions() {
      return [
        { id: 'Up', icon: 'fa-solid fa-up-long', ariaLabel: 'Waterfall Animation Up' },
        { id: 'Down', icon: 'fa-solid fa-down-long', ariaLabel: 'Waterfall Animation Down' },
        { id: 'Off', label: this.$t('message.lighting.global.animations.waterfallOff') },
      ];
    },

    getWaterfallDirection() {
      return store.getActiveDevice().lighting.animation.waterfall_direction;
    },

    isWaterFallActive(type) {
      return store.getActiveDevice().lighting.animation.waterfall_direction === type;
    },

    setWaterfall(mode) {
      if (!this.isWaterfallEnabled()) {
        return;
      }
      websocket.send_command(store.getActiveSerial(), {"SetAnimationWaterfall": mode});
    }

  },
  computed: {
    reactiveStatus() {
      return store.getActiveDevice()?.reactive_lighting;
    },
  },

  watch: {
    reactiveStatus: {
      handler() { this.syncReactiveFromStatus(); },
      deep: true,
    },
  },

  mounted() {
    this.syncReactiveFromStatus();
    this.mod1Value = store.getActiveDevice().lighting.animation.mod1;
    this.mod2Value = store.getActiveDevice().lighting.animation.mod2;
  }
}
</script>

<template>
  <CenteredContainer>
    <ContentContainer style="padding-top: 15px; padding-bottom: 20px">
      <GroupContainer :title="$t('message.lighting.global.areas.title')">
        <RadioSelection :title="$t('message.lighting.global.areas.area')" group="lighting_global_areas"
                        :options="getAreaOptions()" :selected="this.selected"
                        @selection-changed="onSelectionChange"/>
        <ColourPicker :title="$t('message.lighting.common.colour')" :color-value="color()"
                      @colour-changed="onColourChange"/>
      </GroupContainer>
      <GroupContainer v-if="animationSupported()" :title="$t('message.lighting.global.animations.title')">
        <RadioSelection :title="$t('message.lighting.global.animations.mode')" group="lighting_animation"
                        :options="getAnimationOptions()" :selected="this.animationModeSelected()"
                        @selection-changed="onAnimationModeChange"/>

        <div class="anim-controls">
          <RangeRow :label="$t('message.lighting.global.animations.mod1')" :min="0" :max="255"
                    :model-value="getMod1Value()" :disabled="!isMod1Enabled()"
                    @update:model-value="setMod1Value" @change="mouseUp('mod1')"/>

          <RangeRow :label="$t('message.lighting.global.animations.mod2')" :min="0" :max="255"
                    :model-value="getMod2Value()" :disabled="!isMod2Enabled()"
                    @update:model-value="setMod2Value" @change="mouseUp('mod2')"/>

          <div class="title" :class="{ disabled: !isWaterfallEnabled()}">
            {{ $t('message.lighting.global.animations.waterfall') }}
          </div>
          <Segmented block :options="getWaterfallOptions()" :model-value="getWaterfallDirection()"
                     :disabled="!isWaterfallEnabled()" :label="$t('message.lighting.global.animations.waterfall')"
                     @update:model-value="setWaterfall"/>
        </div>
      </GroupContainer>

      <GroupContainer :title="$t('message.lighting.global.reactive.title')">
        <div class="reactive">
          <Toggle :model-value="reactive_enabled" @update:model-value="setReactive"
                  :label="reactive_enabled ? $t('message.lighting.global.reactive.on') : $t('message.lighting.global.reactive.off')"/>
          <div class="reactive-desc">{{ $t('message.lighting.global.reactive.description') }}</div>
        </div>
        <RadioSelection v-if="reactive_enabled" :title="$t('message.lighting.global.reactive.mode')" group="reactive_mode"
                        :options="getReactiveModes()" :selected="reactive_mode"
                        @selection-changed="setReactiveMode"/>
        <RadioSelection v-if="reactive_enabled" :title="$t('message.lighting.global.reactive.source')" group="reactive_source"
                        :options="getReactiveSources()" :selected="reactive_source"
                        @selection-changed="setReactiveSource"/>
        <ColourPicker v-if="reactive_enabled" :title="$t('message.lighting.global.reactive.colour')" :color-value="'#' + reactive_colour"
                      @colour-changed="onReactiveColour"/>
        <div v-if="reactive_enabled" class="reactive-sliders">
          <RangeRow :label="$t('message.lighting.global.reactive.brightness')" suffix="%"
                    :model-value="parseInt(reactive_brightness)" @update:model-value="v => reactive_brightness = v"
                    @change="sendReactiveConfig"/>
          <RangeRow :label="$t('message.lighting.global.reactive.speed')"
                    :model-value="parseInt(reactive_speed)" @update:model-value="v => reactive_speed = v"
                    @change="sendReactiveConfig"/>
        </div>
      </GroupContainer>
    </ContentContainer>
  </CenteredContainer>
</template>

<style scoped>
.title {
  margin-bottom: 10px;
  margin-top: 1px;
  text-transform: uppercase;
}

.title.disabled {
  color: var(--ag-text-dim);
}

.reactive {
  padding: 6px 8px 2px;
}

.reactive-desc {
  margin-top: 8px;
  font-size: var(--ag-fs-sm);
  color: var(--ag-text-dim);
}

.reactive-sliders {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px;
  color: var(--ag-text);
  font-size: var(--ag-fs-sm);
}

.anim-controls {
  display: flex;
  flex-direction: column;
  gap: 14px;
  width: 200px;
  padding: 10px 12px;
  color: var(--ag-text);
}

.anim-controls .title {
  margin: 0;
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  letter-spacing: 0.06em;
  color: var(--ag-text-dim);
}

</style>
