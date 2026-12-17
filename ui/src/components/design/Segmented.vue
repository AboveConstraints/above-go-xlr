<script>
// Segmented control: one of a few options.
// options: [{ id, label?, icon?, ariaLabel? }]
// Usage: <Segmented :options="opts" :model-value="current" @update:model-value="set" />
export default {
  name: "Segmented",
  emits: ["update:modelValue"],
  props: {
    options: { type: Array, required: true },
    modelValue: { type: [String, Number, Boolean], default: null },
    disabled: { type: Boolean, default: false },
    label: { type: String, default: "" },
    block: { type: Boolean, default: false }, // stretch to full width
  },
};
</script>

<template>
  <div class="ag-seg" :class="{ disabled, block }" role="radiogroup" :aria-label="label || undefined">
    <button v-for="opt in options" :key="String(opt.id)" type="button" role="radio"
            class="ag-seg-opt" :class="{ active: opt.id === modelValue }"
            :aria-checked="opt.id === modelValue" :aria-label="opt.ariaLabel || undefined"
            :disabled="disabled" @click="opt.id !== modelValue && $emit('update:modelValue', opt.id)">
      <font-awesome-icon v-if="opt.icon" :icon="opt.icon"/>
      <span v-if="opt.label">{{ opt.label }}</span>
    </button>
  </div>
</template>

<style scoped>
.ag-seg {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 3px;
  background: var(--ag-bg);
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius);
  flex-shrink: 0;
}

.ag-seg.block {
  display: flex;
}

.ag-seg.block .ag-seg-opt {
  flex: 1;
}

.ag-seg-opt {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 3px 10px;
  border: none;
  border-radius: var(--ag-radius-sm);
  background: transparent;
  color: var(--ag-text-dim);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  white-space: nowrap;
  cursor: pointer;
  transition: background-color var(--ag-speed) ease, color var(--ag-speed) ease;
}

.ag-seg-opt:hover:not(:disabled):not(.active) {
  color: var(--ag-text);
}

.ag-seg-opt.active {
  background: var(--ag-accent);
  color: #fff;
}

.ag-seg.disabled {
  opacity: 0.5;
}

.ag-seg-opt:disabled {
  cursor: default;
}

.ag-seg-opt:focus-visible {
  outline: 2px solid var(--ag-accent-hover);
  outline-offset: 1px;
}
</style>
