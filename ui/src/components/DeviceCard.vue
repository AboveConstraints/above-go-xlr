<template>
  <AccessibleModal ref="modal" id="device_card" width="460px" :show_footer="false">
    <template v-slot:title>
      <span class="title">
        <span class="light" :style="{ background: lightColour, boxShadow: `0 0 10px ${lightColour}` }"></span>
        {{ heading }}
      </span>
    </template>

    <div v-if="device && target" class="card">
      <!-- ===== Fader ===== -->
      <template v-if="isFader">
        <section>
          <h3>{{ $t('message.deviceCard.channel') }}</h3>
          <div class="chips">
            <button v-for="option in channelOptions" :key="option" class="chip"
                    :class="{ on: option === channel }" :title="swapTitle(option)"
                    @click="setChannel(option)">
              {{ $t(`message.channels.${option}`) }}
              <span v-if="faderOf(option) && option !== channel" class="badge">F{{ faderNumber(faderOf(option)) }}</span>
            </button>
          </div>
          <p class="hint">{{ $t('message.deviceCard.swapHint') }}</p>
        </section>

        <section>
          <RangeRow :label="$t('message.deviceCard.volume')" suffix="%" :min="0" :max="100"
                    :model-value="volumePercent" @update:model-value="setVolume"/>
        </section>

        <section>
          <div class="row">
            <h3>{{ $t('message.deviceCard.muted') }}</h3>
            <Toggle :model-value="isMuted" :aria-label="$t('message.deviceCard.muted')"
                    @update:model-value="setMuted"/>
          </div>
          <label class="select-row">
            <span>{{ $t('message.deviceCard.muteTo') }}</span>
            <select :value="activeMuteBehaviour" @change="e => setMuteFunction(e.target.value)">
              <option v-for="b in muteBehaviours" :key="b.id" :value="b.id" :disabled="b.disabled">{{ b.label }}</option>
            </select>
          </label>
          <p v-if="holdAction" class="hint">{{ $t('message.deviceCard.holdAction', { action: holdAction }) }}</p>
        </section>
      </template>

      <!-- ===== Mic mute (cough) ===== -->
      <template v-else>
        <section>
          <h3>{{ $t('message.configuration.cough.behaviourTitle') }}</h3>
          <Segmented block :options="coughBehaviours" :model-value="coughBehaviour"
                     @update:model-value="setCoughBehaviour"/>
        </section>
        <section>
          <label class="select-row">
            <span>{{ $t('message.deviceCard.muteTo') }}</span>
            <select :value="coughMuteType" @change="e => send({ SetCoughMuteFunction: e.target.value })">
              <option v-for="b in coughMuteBehaviours" :key="b.id" :value="b.id">{{ b.label }}</option>
            </select>
          </label>
        </section>
      </template>

      <!-- ===== Lights ===== -->
      <section class="lights">
        <span class="swatches">
          <span v-for="c in lightColours" :key="c" class="swatch" :style="{ background: '#' + c }"></span>
        </span>
        <button class="link" @click="openLighting">
          <font-awesome-icon icon="fa-solid fa-wand-magic-sparkles"/> {{ $t('message.deviceCard.editLights') }}
        </button>
      </section>
    </div>
  </AccessibleModal>
</template>

<script>
import AccessibleModal from "@/components/design/modal/AccessibleModal.vue";
import Toggle from "@/components/design/Toggle.vue";
import Segmented from "@/components/design/Segmented.vue";
import RangeRow from "@/components/design/RangeRow.vue";
import Faders from "@/components/sections/Faders.vue";
import Cough from "@/components/sections/Cough.vue";
import {store} from "@/store";
import {websocket} from "@/util/sockets";

const FADERS = ["A", "B", "C", "D"];
const MUTE_BUTTONS = {A: "Fader1Mute", B: "Fader2Mute", C: "Fader3Mute", D: "Fader4Mute"};
const CHANNELS = ["Mic", "Chat", "Music", "Game", "Console", "LineIn", "System", "Sample", "Headphones", "LineOut"];

// One card for whatever was clicked on the device picture: a fader, or the mic mute button.
export default {
  name: "DeviceCard",
  components: {AccessibleModal, Toggle, Segmented, RangeRow},

  data() {
    return {
      target: null,
      channelOptions: CHANNELS,
      volumeBusy: false,
    };
  },

  computed: {
    device() {
      return store.getActiveDevice();
    },
    isFader() {
      return FADERS.includes(this.target);
    },
    fader() {
      return this.device.fader_status[this.target];
    },
    channel() {
      return this.fader?.channel;
    },
    heading() {
      if (!this.target) return "";
      if (!this.isFader) return this.$t('message.lighting.studio.parts.cough');
      return `${this.$t('message.lighting.studio.parts.fader', {n: this.faderNumber(this.target)})} · ${this.$t(`message.channels.${this.channel}`)}`;
    },
    lightColours() {
      if (!this.target) return [];
      const lighting = this.device.lighting;
      if (this.isFader) {
        const c = lighting.faders[this.target].colours;
        return [c.colour_two, c.colour_one];
      }
      const c = lighting.buttons.Cough.colours;
      return [c.colour_one, c.colour_two];
    },
    lightColour() {
      return this.lightColours.length ? '#' + this.lightColours[0] : 'transparent';
    },
    volumePercent() {
      const v = this.device.levels.volumes[this.channel] ?? 0;
      return Math.round(v / 255 * 100);
    },
    isMuted() {
      return this.fader?.mute_state && this.fader.mute_state !== "Unmuted";
    },

    // Reuse the Faders tab's driver/firmware-aware mute options
    muteBehaviours() {
      return Faders.methods.updateDisabledMuteFunctions.call(this, this.channel, Faders.methods.getMuteBehaviours.call(this));
    },
    activeMuteBehaviour() {
      return Faders.methods.getActiveMuteBehaviour.call({activeChannel: this.target});
    },
    holdAction() {
      const actions = this.device.button_actions;
      if (!actions?.enabled) return null;
      const binding = actions.bindings?.[MUTE_BUTTONS[this.target]];
      if (!binding?.enabled || binding.action === "None") return null;
      const kind = typeof binding.action === "string" ? binding.action : Object.keys(binding.action)[0];
      return this.$t(`message.system.buttonActions.actions.${kind}`);
    },

    coughBehaviours() {
      return Cough.methods.getButtonBehaviours.call(this);
    },
    coughBehaviour() {
      return this.device.cough_button.is_toggle ? "toggle" : "hold";
    },
    coughMuteBehaviours() {
      return Cough.methods.getMuteBehaviours.call(this);
    },
    coughMuteType() {
      return this.device.cough_button.mute_type;
    },
  },

  methods: {
    getNameForChannel: Faders.methods.getNameForChannel,

    open(target) {
      this.target = target;
      this.$refs.modal.openModal();
    },

    send(command) {
      return websocket.send_command(store.getActiveSerial(), command);
    },

    faderNumber(fader) {
      return FADERS.indexOf(fader) + 1;
    },

    faderOf(channel) {
      return FADERS.find(f => this.device.fader_status[f].channel === channel);
    },

    swapTitle(channel) {
      const other = this.faderOf(channel);
      if (!other || channel === this.channel) return "";
      return this.$t('message.deviceCard.swapWith', {n: this.faderNumber(other)});
    },

    setChannel(channel) {
      if (channel === this.channel) return;
      this.send({SetFader: [this.target, channel]});
    },

    setVolume(percent) {
      const value = Math.round(percent / 100 * 255);
      this.device.levels.volumes[this.channel] = value;
      if (this.volumeBusy) return;
      this.volumeBusy = true;
      this.send({SetVolume: [this.channel, value]}).finally(() => {
        this.volumeBusy = false;
        // Send the latest value if it moved while the last one was in flight
        const latest = this.device.levels.volumes[this.channel];
        if (latest !== value) this.send({SetVolume: [this.channel, latest]});
      });
    },

    setMuted(muted) {
      this.send({SetFaderMuteState: [this.target, muted ? "MutedToX" : "Unmuted"]});
    },

    setMuteFunction(value) {
      this.send({SetFaderMuteFunction: [this.target, value]});
    },

    setCoughBehaviour(id) {
      this.send({SetCoughIsHold: id === "hold"});
    },

    openLighting() {
      const area = this.isFader ? `CHANNEL_${this.target}` : "COUGH";
      this.$refs.modal.closeModal();
      window.dispatchEvent(new CustomEvent("ag-open-lighting", {detail: area}));
    },
  },
};
</script>

<style scoped>
.title {
  display: inline-flex;
  align-items: center;
  gap: 10px;
}

.light {
  width: 10px;
  height: 10px;
  border-radius: 50%;
}

.card {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

section {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

h3 {
  margin: 0;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  font-weight: 700;
  letter-spacing: 0.1em;
  text-transform: uppercase;
}

.chips {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 6px;
}

.chip {
  position: relative;
  padding: 8px 4px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius);
  background: var(--ag-bg);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  cursor: pointer;
  transition: border-color var(--ag-speed) ease, background-color var(--ag-speed) ease;
}

.chip:hover {
  border-color: var(--ag-text-dim);
}

.chip.on {
  border-color: var(--ag-accent);
  background: var(--ag-accent);
  color: #fff;
}

.badge {
  position: absolute;
  top: -6px;
  right: -4px;
  padding: 0 4px;
  border-radius: 6px;
  background: var(--ag-surface-2);
  border: 1px solid var(--ag-divider);
  color: var(--ag-text-dim);
  font-size: 9.5px;
  line-height: 14px;
}

.hint {
  margin: 0;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  line-height: 1.4;
}

.row,
.select-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.select-row {
  color: var(--ag-text);
  font-size: var(--ag-fs-md);
}

.select-row select {
  flex: 0 1 230px;
  height: 30px;
  padding: 0 8px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  background: var(--ag-bg);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  outline: none;
}

.select-row select:focus {
  border-color: var(--ag-accent);
}

.lights {
  flex-direction: row;
  align-items: center;
  justify-content: space-between;
  padding-top: 14px;
  border-top: 1px solid var(--ag-divider);
}

.swatches {
  display: flex;
  gap: 6px;
}

.swatch {
  width: 22px;
  height: 22px;
  border-radius: 6px;
  border: 1px solid rgba(255, 255, 255, 0.12);
}

.link {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 6px 12px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  background: transparent;
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  cursor: pointer;
}

.link:hover {
  border-color: var(--ag-accent);
}
</style>
