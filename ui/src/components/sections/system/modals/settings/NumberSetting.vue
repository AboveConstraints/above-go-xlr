<script>
export default {
  emits: ['change'],
  name: "NumberSetting",

  props: {
    label: {type: String, required: true},
    description: {type: String, required: true},
    value: {type: Number, required: true},

    suffix: {type: String, required: false, default: ""},

    min: {type: Number, required: true},
    max: {type: Number, required: true},
    // How much the − / + buttons and arrow keys change the value
    step: {type: Number, required: false, default: undefined},
  },

  data() {
    return {
      text: String(this.value),
    };
  },

  computed: {
    stepSize() {
      if (this.step !== undefined) return this.step;
      // Sensible default: milliseconds move in 50s, everything else in 1s
      return this.suffix === "ms" ? 50 : 1;
    },
  },

  watch: {
    value(next) {
      this.text = String(next);
    },
  },

  methods: {
    clamp(value) {
      return Math.min(this.max, Math.max(this.min, value));
    },

    commit(value) {
      const next = this.clamp(value);
      this.text = String(next);
      if (next !== this.value) {
        this.$emit('change', next);
      }
    },

    // Typed value: apply on Enter or when leaving the field; bad input reverts.
    commitText() {
      const parsed = parseInt(this.text, 10);
      if (isNaN(parsed)) {
        this.text = String(this.value);
        return;
      }
      this.commit(parsed);
    },

    nudge(direction) {
      const base = parseInt(this.text, 10);
      this.commit((isNaN(base) ? this.value : base) + direction * this.stepSize);
    },

    onKeydown(e) {
      if (e.key === "ArrowUp" || e.key === "ArrowDown") {
        e.preventDefault();
        this.nudge(e.key === "ArrowUp" ? 1 : -1);
      } else if (e.key === "Enter") {
        this.commitText();
      } else if (e.key === "Escape") {
        this.text = String(this.value);
      }
    },

    onInput(e) {
      // Digits only
      this.text = e.target.value.replace(/[^0-9]/g, "");
      e.target.value = this.text;
    },
  },
}
</script>

<template>
  <div class="setting">
    <span class="label">{{ label }}</span>
    <div class="field number">
      <button type="button" class="step" :disabled="value <= min" :aria-label="`${label} −`" tabindex="-1"
              @click="nudge(-1)">−</button>
      <input type="text" inputmode="numeric" :value="text" :aria-label="label" :aria-description="description"
             role="spinbutton" :aria-valuemin="min" :aria-valuemax="max" :aria-valuenow="value"
             @input="onInput" @keydown="onKeydown" @blur="commitText"/>
      <span v-if="suffix" class="unit">{{ suffix }}</span>
      <button type="button" class="step" :disabled="value >= max" :aria-label="`${label} +`" tabindex="-1"
              @click="nudge(1)">+</button>
    </div>
  </div>
</template>

<style scoped>
@import "./setting-row.css";

.number {
  flex-shrink: 0;
}

.number input {
  width: 52px;
  padding: 0 2px;
  border: none;
  outline: none;
  background: transparent;
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  font-variant-numeric: tabular-nums;
  text-align: right;
}

.unit {
  padding-right: 6px;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
}

.step {
  width: 26px;
  height: 100%;
  border: none;
  background: transparent;
  color: var(--ag-text-dim);
  font-family: var(--ag-font);
  font-size: 15px;
  line-height: 1;
  cursor: pointer;
  transition: color var(--ag-speed) ease, background-color var(--ag-speed) ease;
}

.step:first-child {
  border-right: 1px solid var(--ag-divider);
}

.step:last-child {
  border-left: 1px solid var(--ag-divider);
}

.step:hover:not(:disabled) {
  color: var(--ag-text);
  background: var(--ag-surface-2);
}

.step:disabled {
  opacity: 0.35;
  cursor: default;
}
</style>
