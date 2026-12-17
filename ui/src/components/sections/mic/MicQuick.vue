<template>
  <section v-if="device" class="mic-quick" :aria-label="$t('message.micQuick.title')">
    <!-- Starting points -->
    <div class="presets" role="group" :aria-label="$t('message.micQuick.presets')">
      <button class="preset" :class="{ on: !activePreset }" :aria-pressed="!activePreset"
              :disabled="!activePreset && !customSaved" @click="applyCustom">
        <span class="preset-head">
          <span class="preset-name">{{ $t('message.micQuick.custom') }}</span>
          <font-awesome-icon v-if="!activePreset" class="check" icon="fa-solid fa-check"/>
        </span>
      </button>
      <button v-for="preset in presets" :key="preset.id" class="preset" :class="{ on: activePreset === preset.id }"
              :aria-pressed="activePreset === preset.id" @click="applyPreset(preset)">
        <span class="preset-head">
          <span class="preset-name">{{ $t(`message.micQuick.preset.${preset.id}.name`) }}</span>
          <font-awesome-icon v-if="activePreset === preset.id" class="check" icon="fa-solid fa-check"/>
        </span>
      </button>
    </div>

    <!-- Plain-language controls -->
    <div class="controls">
      <div v-for="control in controls" :key="control.id" class="control">
        <div class="control-text">
          <span class="control-name">{{ $t(`message.micQuick.control.${control.id}.name`) }}</span>
          <span class="control-desc">{{ $t(`message.micQuick.control.${control.id}.desc`) }}</span>
        </div>
        <div class="control-slider">
          <span class="end">{{ $t(`message.micQuick.control.${control.id}.low`) }}</span>
          <input type="range" min="0" max="100" :value="values[control.id]"
                 :style="{ '--fill': values[control.id] + '%' }"
                 :aria-label="$t(`message.micQuick.control.${control.id}.name`)"
                 @input="e => preview(control, +e.target.value)" @change="e => commit(control, +e.target.value)"/>
          <span class="end">{{ $t(`message.micQuick.control.${control.id}.high`) }}</span>
        </div>
      </div>
    </div>

    <p class="hint">{{ $t('message.micQuick.hint') }}</p>
  </section>
</template>

<script>
import {store} from "@/store";
import {
  applyTuning, currentTuning, loadCustomTuning, matchesPreset, MIC_PRESETS, QUICK_CONTROLS, saveCustomTuning,
} from "@/util/micTuning";

export default {
  name: "MicQuick",

  data() {
    return {
      presets: MIC_PRESETS,
      controls: QUICK_CONTROLS,
      dragging: {},   // control id -> value while the user is dragging
      customSaved: Boolean(loadCustomTuning()),
      timers: {},
    };
  },

  computed: {
    device() {
      return store.getActiveDevice();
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
    applyPreset(preset) {
      // Leaving your own settings: remember them so "Custom" can bring them back
      if (!this.activePreset) {
        saveCustomTuning(this.tuning);
        this.customSaved = true;
      }
      applyTuning(preset);
    },

    applyCustom() {
      if (!this.activePreset) return;
      const custom = loadCustomTuning();
      if (custom) applyTuning(custom);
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
      // Moving a slider makes these your own settings again
      this.customSaved = true;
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
  display: flex;
  flex-direction: column;
  gap: 18px;
  width: min(100%, 860px);
}

/* ---- presets */
.presets {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 10px;
}

.preset {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 6px;
  padding: 12px 16px;
  border: 1px solid var(--ag-divider);
  border-radius: 12px;
  background: var(--ag-surface);
  color: var(--ag-text);
  font-family: var(--ag-font);
  text-align: left;
  cursor: pointer;
  transition: border-color var(--ag-speed) ease, background-color var(--ag-speed) ease;
}

.preset:disabled {
  cursor: default;
}

.preset:hover:not(:disabled) {
  border-color: var(--ag-text-dim);
}

.preset.on {
  border-color: var(--ag-accent);
  background: color-mix(in srgb, var(--ag-accent) 10%, var(--ag-surface));
}

.preset-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
}

.preset-name {
  font-size: var(--ag-fs-md);
  font-weight: 700;
}

.check {
  color: var(--ag-accent);
  font-size: 12px;
}


/* ---- controls */
.controls {
  display: flex;
  flex-direction: column;
  border: 1px solid var(--ag-divider);
  border-radius: 12px;
  background: var(--ag-surface);
  overflow: hidden;
}

.control {
  display: grid;
  grid-template-columns: minmax(200px, 1fr) minmax(260px, 1.3fr);
  align-items: center;
  gap: 24px;
  padding: 14px 18px;
}

.control + .control {
  border-top: 1px solid var(--ag-divider);
}

.control-text {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.control-name {
  color: var(--ag-text);
  font-size: var(--ag-fs-md);
  font-weight: 700;
}

.control-desc {
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  line-height: 1.35;
}

.control-slider {
  display: flex;
  align-items: center;
  gap: 12px;
}

.end {
  flex: 0 0 64px;
  color: var(--ag-text-dim);
  font-size: 11px;
  font-weight: 600;
}

.end:last-child {
  text-align: right;
}

input[type=range] {
  flex: 1;
  height: 6px;
  border-radius: 999px;
  background: linear-gradient(90deg, var(--ag-accent) var(--fill), var(--ag-bg) var(--fill));
  -webkit-appearance: none;
  appearance: none;
  outline: none;
  cursor: pointer;
}

input[type=range]::-webkit-slider-thumb {
  -webkit-appearance: none;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: #fff;
  border: 3px solid var(--ag-accent);
  box-shadow: 0 0 0 4px color-mix(in srgb, var(--ag-accent) 18%, transparent);
}

input[type=range]:focus-visible::-webkit-slider-thumb {
  box-shadow: 0 0 0 5px color-mix(in srgb, var(--ag-accent) 40%, transparent);
}

.hint {
  margin: -6px 0 0;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  text-align: center;
}

@media (max-width: 720px) {
  .control {
    grid-template-columns: 1fr;
    gap: 10px;
  }
}
</style>
