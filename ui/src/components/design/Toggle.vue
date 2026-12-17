<script>
// On/off switch. Usage: <Toggle :model-value="on" @update:model-value="set" label="..." />
export default {
  name: "Toggle",
  emits: ["update:modelValue"],
  props: {
    modelValue: { type: Boolean, default: false },
    label: { type: String, default: "" },
    // Screen-reader name when there's no visible label
    ariaLabel: { type: String, default: "" },
    disabled: { type: Boolean, default: false },
  },
  methods: {
    flip() {
      if (!this.disabled) this.$emit("update:modelValue", !this.modelValue);
    },
  },
};
</script>

<template>
  <button type="button" role="switch" class="ag-toggle" :class="{ on: modelValue }"
          :aria-checked="modelValue" :aria-label="label || ariaLabel || undefined" :disabled="disabled" @click="flip">
    <span class="track"><span class="thumb"></span></span>
    <span v-if="label" class="label">{{ label }}</span>
  </button>
</template>

<style scoped>
.ag-toggle {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 0;
  border: none;
  background: none;
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  cursor: pointer;
}

.ag-toggle:disabled {
  cursor: default;
  opacity: 0.5;
}

.track {
  position: relative;
  width: 34px;
  height: 20px;
  flex-shrink: 0;
  border-radius: 10px;
  background: var(--ag-bg);
  border: 1px solid var(--ag-divider);
  box-sizing: border-box;
  transition: background-color var(--ag-speed) ease, border-color var(--ag-speed) ease;
}

.thumb {
  position: absolute;
  top: 2px;
  left: 2px;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: var(--ag-text-dim);
  transition: transform var(--ag-speed) ease, background-color var(--ag-speed) ease;
}

.ag-toggle.on .track {
  background: var(--ag-accent);
  border-color: var(--ag-accent);
}

.ag-toggle.on .thumb {
  transform: translateX(14px);
  background: #fff;
}

.ag-toggle:focus-visible .track {
  outline: 2px solid var(--ag-accent-hover);
  outline-offset: 2px;
}
</style>
