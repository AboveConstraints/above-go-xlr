<template>
  <label class="range-row" :class="{ disabled }">
    <span class="head">
      <span class="label">{{ label }}</span>
      <span class="value">{{ modelValue }}{{ suffix }}</span>
    </span>
    <input type="range" :min="min" :max="max" :step="step" :value="modelValue" :disabled="disabled"
           :style="{ '--fill': fill + '%' }"
           @input="e => $emit('update:modelValue', parseInt(e.target.value))"
           @change="e => $emit('change', parseInt(e.target.value))"/>
  </label>
</template>

<script>
// Horizontal slider with a label and live value.
// update:modelValue fires while dragging, change fires on release.
export default {
  name: "RangeRow",
  emits: ["update:modelValue", "change"],

  props: {
    label: {type: String, required: true},
    modelValue: {type: Number, required: true},
    min: {type: Number, default: 0},
    max: {type: Number, default: 100},
    step: {type: Number, default: 1},
    suffix: {type: String, default: ""},
    disabled: {type: Boolean, default: false},
  },

  computed: {
    fill() {
      const span = this.max - this.min || 1;
      return Math.round(((this.modelValue - this.min) / span) * 100);
    },
  },
};
</script>

<style scoped>
.range-row {
  display: flex;
  flex-direction: column;
  gap: 6px;
  width: 100%;
  padding: 4px 2px;
  box-sizing: border-box;
}

.head {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 8px;
  font-size: var(--ag-fs-sm);
}

.label {
  color: var(--ag-text-dim);
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}

.value {
  color: var(--ag-text);
  font-variant-numeric: tabular-nums;
}

input[type="range"] {
  -webkit-appearance: none;
  appearance: none;
  width: 100%;
  height: 4px;
  margin: 6px 0;
  border-radius: 2px;
  background: linear-gradient(to right, var(--ag-accent) var(--fill), var(--ag-divider) var(--fill));
  outline: none;
  cursor: pointer;
}

input[type="range"]::-webkit-slider-thumb {
  -webkit-appearance: none;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: #fff;
  border: 2px solid var(--ag-accent);
  box-shadow: 0 0 6px var(--ag-accent-glow);
  transition: transform var(--ag-speed) ease;
}

input[type="range"]::-moz-range-thumb {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: #fff;
  border: 2px solid var(--ag-accent);
}

input[type="range"]:hover::-webkit-slider-thumb {
  transform: scale(1.15);
}

input[type="range"]:focus-visible::-webkit-slider-thumb {
  outline: 2px solid var(--ag-accent-hover);
  outline-offset: 2px;
}

.disabled {
  opacity: 0.4;
}

.disabled input[type="range"] {
  cursor: default;
}
</style>
