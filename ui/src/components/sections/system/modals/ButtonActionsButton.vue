<template>
  <div>
    <BigButton id="button_actions" ref="ba_button" :title="$t('message.system.buttonActions.title')"
               @button-clicked="openModal">
      <font-awesome-icon icon="fa-solid fa-keyboard"/>
    </BigButton>

    <AccessibleModal width="620px" ref="modal" id="button_actions_modal" :show_footer="false">
      <template v-slot:title>{{ $t('message.system.buttonActions.title') }}</template>

      <div v-if="config" class="ba">
        <!-- Master switch -->
        <div class="row master">
          <div>
            <Toggle :model-value="config.enabled" @update:model-value="v => update(c => c.enabled = v)"
                    :label="$t('message.system.buttonActions.enable')"/>
            <p class="hint">{{ $t('message.system.buttonActions.enableHint') }}</p>
          </div>
          <div class="chips">
            <span v-if="layerActive" class="chip">{{ $t('message.system.buttonActions.layerActive') }}</span>
            <span v-if="soundboardActive" class="chip">{{ $t('message.system.buttonActions.soundboardActive') }}</span>
          </div>
        </div>

        <!-- Main faders: always editable, independent of the master switch -->
        <Accordion :title="$t('message.system.buttonActions.mainFaders')" :summary="mainSummary" open>
          <p class="hint">{{ layerActive ? $t('message.system.buttonActions.mainFadersLocked') : $t('message.system.buttonActions.mainFadersHint') }}</p>
          <div class="strips">
            <label v-for="fader in faderIds" :key="fader" class="strip">
              <span class="light" :style="{ background: faderColour(fader) }"></span>
              <span class="label">{{ $t('message.system.buttonActions.fader', { n: faderIds.indexOf(fader) + 1 }) }}</span>
              <select class="select" :value="faderChannel(fader)" :disabled="layerActive"
                      @change="e => setMainFader(fader, e.target.value)">
                <option v-for="option in mainChannelOptions" :key="option" :value="option">
                  {{ mainOptionLabel(fader, option) }}
                </option>
              </select>
            </label>
          </div>
        </Accordion>

        <!-- Standard mute hold ('mute to all'): always available -->
        <div class="row hold mute-hold">
          <div>
            <span class="label">{{ $t('message.system.buttonActions.muteHold') }}</span>
            <p class="hint">{{ $t('message.system.buttonActions.muteHoldHint') }}</p>
          </div>
          <Segmented :options="muteHoldOptions" :model-value="muteHold"
                     @update:model-value="v => send({ SetMuteHoldDuration: v })"/>
        </div>

        <fieldset :disabled="!config.enabled" class="body" :class="{ off: !config.enabled }">
          <!-- Hold time -->
          <div class="row hold">
            <span class="label">{{ $t('message.system.buttonActions.holdTime') }}</span>
            <Segmented :options="holdOptions" :model-value="config.hold_ms" :disabled="!config.enabled"
                       @update:model-value="v => update(c => c.hold_ms = v)"/>
          </div>

          <!-- One accordion per button -->
          <Accordion v-for="button in buttons" :key="button.id" :summary="bindingSummary(button.id)">
            <template #title>
              <span class="dot" :class="{ on: binding(button.id).enabled }"></span>{{ button.label }}
            </template>
            <div class="row">
              <Toggle :model-value="binding(button.id).enabled" :label="$t('message.system.buttonActions.enable')"
                      @update:model-value="v => updateBinding(button.id, b => b.enabled = v)"/>
              <select class="select" :value="actionKind(button.id)"
                      :aria-label="`${button.label}: ${$t('message.system.buttonActions.action')}`"
                      @change="e => setActionKind(button.id, e.target.value)">
                <option v-for="kind in actionKinds" :key="kind" :value="kind">
                  {{ $t(`message.system.buttonActions.actions.${kind}`) }}
                </option>
              </select>
            </div>

            <div v-if="actionKind(button.id) === 'PressShortcut'">
              <input class="text" type="text" :value="shortcut(button.id)"
                     :placeholder="$t('message.system.buttonActions.shortcutPlaceholder')"
                     @change="e => setShortcut(button.id, e.target.value)"/>
              <p class="hint">{{ $t('message.system.buttonActions.shortcutHint') }}</p>
            </div>

            <div v-if="button.id === 'Bleep'">
              <Toggle :model-value="config.bleep_disabled" :label="$t('message.system.buttonActions.bleepDisabled')"
                      @update:model-value="v => update(c => c.bleep_disabled = v)"/>
              <p class="hint">{{ $t('message.system.buttonActions.bleepDisabledHint') }}</p>
            </div>

            <p v-if="button.id.startsWith('Fader')" class="hint">{{ $t('message.system.buttonActions.shortHoldNote') }}</p>
          </Accordion>

          <!-- Layer 2 -->
          <Accordion :title="$t('message.system.buttonActions.layerTitle')" :summary="layerSummary">
            <p class="hint">{{ $t('message.system.buttonActions.layerHint') }}</p>
            <div class="strips">
              <label v-for="(channel, i) in config.layer.channels" :key="i" class="strip">
                <span class="light" :style="{ background: '#' + config.layer.colour }"></span>
                <span class="label">{{ $t('message.system.buttonActions.fader', { n: i + 1 }) }}</span>
                <select class="select" :value="channel" @change="e => setLayerChannel(i, e.target.value)">
                  <option v-for="option in layerChannelOptions" :key="option" :value="option"
                          :disabled="option !== channel && config.layer.channels.includes(option)">
                    {{ $t(`message.channels.${option}`) }}
                  </option>
                </select>
              </label>
            </div>
            <label class="row">
              <span class="label">{{ $t('message.system.buttonActions.layerColour') }}</span>
              <input class="colour" type="color" :value="'#' + config.layer.colour"
                     @change="e => update(c => c.layer.colour = e.target.value.substring(1).toUpperCase())"/>
            </label>
          </Accordion>

          <!-- Soundboard pads -->
          <Accordion :title="$t('message.system.buttonActions.padsTitle')" :summary="padsSummary">
            <p class="hint">{{ $t('message.system.buttonActions.padsHint') }}</p>
            <div class="strips">
              <label v-for="(pad, i) in config.soundboard_pads" :key="i" class="strip">
                <span class="label">{{ $t('message.system.buttonActions.pad', { n: i + 1 }) }}</span>
                <select class="select" :value="pad || ''" @change="e => setPad(i, e.target.value)">
                  <option value="">{{ $t('message.system.buttonActions.noSound') }}</option>
                  <option v-for="file in sampleFiles" :key="file" :value="file">{{ displayName(file) }}</option>
                </select>
              </label>
            </div>
          </Accordion>
        </fieldset>
      </div>
    </AccessibleModal>
  </div>
</template>

<script>
import BigButton from "@/components/buttons/BigButton.vue";
import AccessibleModal from "@/components/design/modal/AccessibleModal.vue";
import Toggle from "@/components/design/Toggle.vue";
import Segmented from "@/components/design/Segmented.vue";
import Accordion from "@/components/design/Accordion.vue";
import {store} from "@/store";
import {websocket} from "@/util/sockets";

const ACTION_KINDS = ["None", "ToggleFaderLayer", "ToggleSoundboardMode", "SoundboardStop", "PressShortcut"];
const LAYER_CHANNELS = ["Mic", "Chat", "Music", "Game", "Console", "LineIn", "System", "Sample"];
const MAIN_CHANNELS = [...LAYER_CHANNELS, "Headphones", "LineOut"];
const FADERS = ["A", "B", "C", "D"];

export default {
  name: "ButtonActionsButton",
  components: {BigButton, AccessibleModal, Toggle, Segmented, Accordion},

  data() {
    return {
      actionKinds: ACTION_KINDS,
      layerChannelOptions: LAYER_CHANNELS,
      mainChannelOptions: MAIN_CHANNELS,
      faderIds: FADERS,
    };
  },

  computed: {
    // The daemon's saved configuration (undefined on older daemons)
    config() {
      return store.getActiveDevice()?.button_actions;
    },
    layerActive() {
      return store.getActiveDevice()?.fader_layer_active;
    },
    soundboardActive() {
      return store.getActiveDevice()?.soundboard_mode_active;
    },
    muteHold() {
      return store.getActiveDevice()?.settings?.mute_hold_duration;
    },
    muteHoldOptions() {
      const options = [300, 500, 750, 1000];
      if (this.muteHold != null && !options.includes(this.muteHold)) options.push(this.muteHold);
      return options.sort((a, b) => a - b).map(ms => ({id: ms, label: `${ms} ms`}));
    },
    holdOptions() {
      return [1000, 1500, 2000, 3000].map(ms => ({
        id: ms, label: this.$t('message.system.buttonActions.seconds', {n: ms / 1000}),
      }));
    },
    buttons() {
      const faders = store.getActiveDevice()?.fader_status || {};
      const withChannel = (n, fader) => {
        const channel = faders[fader]?.channel;
        const base = this.$t('message.system.buttonActions.faderMute', {n});
        return channel ? `${base} (${this.$t(`message.channels.${channel}`)})` : base;
      };
      return [
        {id: "Fader1Mute", label: withChannel(1, "A")},
        {id: "Fader2Mute", label: withChannel(2, "B")},
        {id: "Fader3Mute", label: withChannel(3, "C")},
        {id: "Fader4Mute", label: withChannel(4, "D")},
        {id: "Bleep", label: this.$t('message.system.buttonActions.bleep')},
        {id: "MicrophoneMute", label: this.$t('message.system.buttonActions.micMute')},
      ];
    },
    mainSummary() {
      return FADERS.map(f => this.channelName(this.faderChannel(f))).join(" · ");
    },
    layerSummary() {
      return this.config.layer.channels.map(c => this.channelName(c)).join(" · ");
    },
    padsSummary() {
      const n = this.config.soundboard_pads.filter(p => p).length;
      return this.$t('message.system.buttonActions.padsSummary', {n});
    },
    sampleFiles() {
      const samples = store.getSampleFiles();
      return samples ? Object.keys(samples) : [];
    },
  },

  methods: {
    send(command) {
      return websocket.send_command(store.getActiveSerial(), command);
    },

    openModal() {
      this.$refs.modal.openModal(undefined, this.$refs.ba_button);
    },

    // Every change sends the full configuration; the daemon saves it.
    update(mutate) {
      const next = JSON.parse(JSON.stringify(this.config));
      mutate(next);
      websocket.send_command(store.getActiveSerial(), {"SetButtonActions": next});
    },

    binding(id) {
      return this.config.bindings[id] || {enabled: false, action: "None"};
    },

    updateBinding(id, mutate) {
      this.update(c => {
        const b = c.bindings[id] || {enabled: false, action: "None"};
        mutate(b);
        c.bindings[id] = b;
      });
    },

    // Actions serialise as "Name" or {"PressShortcut": "keys"}
    actionKind(id) {
      const action = this.binding(id).action;
      return typeof action === "string" ? action : Object.keys(action)[0];
    },

    shortcut(id) {
      const action = this.binding(id).action;
      return (typeof action === "object" && action.PressShortcut) || "";
    },

    setActionKind(id, kind) {
      this.updateBinding(id, b => {
        b.action = kind === "PressShortcut" ? {PressShortcut: this.shortcut(id)} : kind;
      });
    },

    setShortcut(id, value) {
      this.updateBinding(id, b => b.action = {PressShortcut: value.trim().toLowerCase()});
    },

    setLayerChannel(index, channel) {
      this.update(c => c.layer.channels[index] = channel);
    },

    setPad(index, file) {
      this.update(c => c.soundboard_pads[index] = file === "" ? null : file);
    },

    channelName(channel) {
      return channel ? this.$t(`message.channels.${channel}`) : "";
    },

    faderChannel(fader) {
      return store.getActiveDevice()?.fader_status?.[fader]?.channel;
    },

    // The fader's light colour, as the device currently shows it
    faderColour(fader) {
      const colour = store.getActiveDevice()?.lighting?.faders?.[fader]?.colours?.colour_one;
      return colour ? '#' + colour : 'var(--ag-divider)';
    },

    mainOptionLabel(fader, channel) {
      const other = FADERS.find(f => f !== fader && this.faderChannel(f) === channel);
      const name = this.channelName(channel);
      return other
        ? this.$t('message.system.buttonActions.swapWith', {channel: name, n: FADERS.indexOf(other) + 1})
        : name;
    },

    // Same command as the Faders tab; the daemon swaps if the channel is on another fader
    setMainFader(fader, channel) {
      websocket.send_command(store.getActiveSerial(), {"SetFader": [fader, channel]});
    },

    bindingSummary(id) {
      const b = this.binding(id);
      if (!b.enabled) return this.$t('message.system.buttonActions.off');
      const kind = this.actionKind(id);
      const label = this.$t(`message.system.buttonActions.actions.${kind}`);
      return kind === 'PressShortcut' && this.shortcut(id) ? `${label}: ${this.shortcut(id)}` : label;
    },

    displayName(name) {
      return name.replace(/\.[^/.]+$/, "");
    },
  },
};
</script>

<style scoped>
.ba {
  display: flex;
  flex-direction: column;
  gap: 12px;
  font-size: var(--ag-fs-md);
}

.row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.master {
  align-items: flex-start;
  padding-bottom: 12px;
  border-bottom: 1px solid var(--ag-divider);
}

.chips {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 4px;
}

.chip {
  padding: 2px 8px;
  border-radius: 10px;
  background: var(--ag-accent);
  color: #fff;
  font-size: var(--ag-fs-sm);
  white-space: nowrap;
}

.body {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin: 0;
  padding: 0;
  border: none;
  min-width: 0;
  transition: opacity var(--ag-speed) ease;
}

.body.off {
  opacity: 0.45;
}

h3 {
  margin: 8px 0 0;
  font-size: var(--ag-fs-sm);
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--ag-text-dim);
}

.hint {
  margin: 2px 0 0;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  line-height: 1.4;
}

.label {
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
}

.mute-hold {
  margin: 4px 0 12px;
}

.hold {
  padding: 4px 2px;
}

.dot {
  display: inline-block;
  width: 7px;
  height: 7px;
  margin-right: 8px;
  border-radius: 50%;
  background: var(--ag-divider);
  vertical-align: middle;
}

.dot.on {
  background: var(--ag-accent);
  box-shadow: 0 0 6px var(--ag-accent-glow);
}

/* Four columns, like the faders on the device */
.strips {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 8px;
}

.strip {
  display: flex;
  flex-direction: column;
  gap: 5px;
  min-width: 0;
}

.light {
  height: 4px;
  border-radius: 2px;
  box-shadow: 0 0 6px rgba(255, 255, 255, 0.08);
}

.select:disabled {
  opacity: 0.5;
}

.select,
.text {
  min-width: 0;
  padding: 5px 8px;
  background: var(--ag-bg);
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
}

.select:focus,
.text:focus {
  outline: none;
  border-color: var(--ag-accent);
}

.text {
  width: 100%;
  box-sizing: border-box;
}

.colour {
  width: 44px;
  height: 26px;
  padding: 0 2px;
  background: var(--ag-bg);
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  cursor: pointer;
}
</style>
