<template>
  <section v-if="device" class="mic-quick" :aria-label="$t('message.micQuick.title')">
    <!-- Row 1: profile switcher + presets -->
    <div class="top">
      <label class="profile">
        <font-awesome-icon icon="fa-solid fa-microphone-lines"/>
        <span class="sr">{{ $t('message.micQuick.profile') }}</span>
        <select :value="activeProfile" @change="e => loadProfile(e.target.value)">
          <option v-for="name in profiles" :key="name" :value="name">{{ name }}</option>
        </select>
      </label>

      <div class="presets" role="group" :aria-label="$t('message.micQuick.presets')">
        <button v-for="preset in presets" :key="preset.id" class="preset" :class="{ on: activePreset === preset.id }"
                :aria-pressed="activePreset === preset.id" :title="$t(`message.micQuick.preset.${preset.id}.hint`)"
                @click="applyPreset(preset)">
          {{ $t(`message.micQuick.preset.${preset.id}.name`) }}
        </button>
      </div>
    </div>

    <!-- Row 2: plain-language sliders; the detailed faders stay below -->
    <div class="tune">
      <RangeRow v-for="control in controls" :key="control.id" class="tune-row"
                :label="$t(`message.micQuick.control.${control.id}`)" suffix="%" :min="0" :max="100"
                :model-value="values[control.id]" @update:model-value="v => preview(control, v)"
                @change="v => commit(control, v)"/>
    </div>
    <p class="hint">{{ $t('message.micQuick.hint') }}</p>
  </section>
</template>

<script>
import RangeRow from "@/components/design/RangeRow.vue";
import {store} from "@/store";
import {websocket} from "@/util/sockets";
import {applyTuning, currentTuning, matchesPreset, MIC_PRESETS, QUICK_CONTROLS} from "@/util/micTuning";

export default {
  name: "MicQuick",
  components: {RangeRow},

  data() {
    return {
      presets: MIC_PRESETS,
      controls: QUICK_CONTROLS,
      dragging: {},   // control id -> value while the user is dragging
      timers: {},
    };
  },

  computed: {
    device() {
      return store.getActiveDevice();
    },
    profiles() {
      return store.getMicProfileFiles() || [];
    },
    activeProfile() {
      return this.device.mic_profile_name;
    },
    tuning() {
      return currentTuning();
    },
    activePreset() {
      return this.presets.find(p => matchesPreset(p, this.tuning))?.id;
    },
    values() {
      const out = {};
      for (const control of this.controls) {
        out[control.id] = this.dragging[control.id] ?? control.from(this.tuning);
      }
      return out;
    },
  },

  methods: {
    loadProfile(name) {
      websocket.send_command(store.getActiveSerial(), {LoadMicProfile: [name, true]});
    },

    applyPreset(preset) {
      applyTuning(preset);
    },

    // Live while dragging (throttled), final value on release
    preview(control, value) {
      this.dragging = {...this.dragging, [control.id]: value};
      if (this.timers[control.id]) return;
      this.timers[control.id] = setTimeout(() => {
        this.timers[control.id] = null;
        const latest = this.dragging[control.id];
        if (latest !== undefined) applyTuning(control.to(latest));
      }, 80);
    },

    commit(control, value) {
      applyTuning(control.to(value));
      const next = {...this.dragging};
      delete next[control.id];
      this.dragging = next;
    },
  },
};
</script>

<style scoped>
.mic-quick {
  width: min(100%, 980px);
  margin: 0 auto 16px;
  padding: 14px 16px 10px;
  border: 1px solid var(--ag-divider);
  border-radius: 12px;
  background: linear-gradient(170deg, var(--ag-surface) 0%, var(--ag-surface-2) 100%);
  box-sizing: border-box;
}

.top {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}

.profile {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  color: var(--ag-text-dim);
}

.profile select {
  height: 32px;
  padding: 0 10px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  background: var(--ag-bg);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  font-weight: 600;
  outline: none;
}

.profile select:focus {
  border-color: var(--ag-accent);
}

.sr {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip: rect(0 0 0 0);
}

.presets {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-left: auto;
}

.preset {
  height: 30px;
  padding: 0 14px;
  border: 1px solid var(--ag-divider);
  border-radius: 999px;
  background: var(--ag-bg);
  color: var(--ag-text-dim);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  cursor: pointer;
  transition: all var(--ag-speed) ease;
}

.preset:hover {
  color: var(--ag-text);
  border-color: var(--ag-text-dim);
}

.preset.on {
  border-color: var(--ag-accent);
  background: var(--ag-accent);
  color: #fff;
}

.tune {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
  gap: 6px 22px;
  margin-top: 14px;
}

.hint {
  margin: 8px 0 0;
  color: var(--ag-text-dim);
  font-size: 11.5px;
}
</style>
