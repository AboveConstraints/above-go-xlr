<template>
  <details class="accordion" :open="open" @toggle="onToggle">
    <summary>
      <font-awesome-icon class="chevron" icon="fa-solid fa-angle-right"/>
      <span class="title">
        <slot name="title">{{ title }}</slot>
      </span>
      <span v-if="$slots.summary || summary" class="summary">
        <slot name="summary">{{ summary }}</slot>
      </span>
    </summary>
    <div class="content">
      <slot></slot>
    </div>
  </details>
</template>

<script>
// Collapsible section. Uses native <details>, so keyboard and screen readers work as-is.
export default {
  name: "Accordion",
  emits: ["update:open"],

  props: {
    title: {type: String, default: ""},
    // Short text on the right of the header, e.g. the current value
    summary: {type: String, default: ""},
    open: {type: Boolean, default: false},
  },

  methods: {
    onToggle(event) {
      const opened = event.target.open;
      this.$emit("update:open", opened);
      if (!opened) return;

      // Only one open at a time: close the other accordions in the same window
      const scope = this.$el.closest('[role="dialog"]') || document;
      scope.querySelectorAll("details.accordion[open]").forEach(other => {
        if (other !== this.$el) other.open = false;
      });
      // Keep the opened one in view once the others collapse
      this.$nextTick(() => this.$el.scrollIntoView({block: "nearest", behavior: "smooth"}));
    },
  },
};
</script>

<style scoped>
.accordion {
  background: var(--ag-surface);
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius);
}

summary {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  cursor: pointer;
  list-style: none;
  user-select: none;
  border-radius: var(--ag-radius);
  transition: background-color var(--ag-speed) ease;
}

summary::-webkit-details-marker {
  display: none;
}

summary:hover {
  background: var(--ag-surface-2);
}

summary:focus-visible {
  outline: 2px solid var(--ag-accent-hover);
  outline-offset: -2px;
}

.chevron {
  width: 10px;
  color: var(--ag-text-dim);
  transition: transform var(--ag-speed) ease;
}

.accordion[open] > summary .chevron {
  transform: rotate(90deg);
}

.accordion[open] > summary {
  border-bottom: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius) var(--ag-radius) 0 0;
}

.title {
  flex: 1;
  min-width: 0;
  color: var(--ag-text);
  font-size: var(--ag-fs-md);
  font-weight: 600;
}

.summary {
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 55%;
}

.content {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 12px;
}
</style>
