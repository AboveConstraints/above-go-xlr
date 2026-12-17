<template>
  <div class="dd" :class="[variant, { open, disabled }]">
    <button ref="trigger" type="button" class="dd-trigger" :disabled="disabled" :aria-label="ariaLabel"
            aria-haspopup="listbox" :aria-expanded="open" @click="toggle" @keydown="onTriggerKey">
      <font-awesome-icon v-if="icon" class="dd-icon" :icon="icon"/>
      <span class="dd-value" :class="{ placeholder: !selected }">{{ selected ? selected.label : placeholder }}</span>
      <font-awesome-icon class="dd-caret" icon="fa-solid fa-angle-down"/>
    </button>

    <Teleport to="body">
      <ul v-if="open" ref="list" class="dd-list" role="listbox" :aria-label="ariaLabel" :style="listStyle"
          tabindex="-1" @keydown="onListKey">
        <li v-for="(option, index) in items" :key="String(option.id)" role="option" class="dd-option"
            :class="{ active: index === cursor, chosen: option.id === modelValue, off: option.disabled }"
            :aria-selected="option.id === modelValue" :aria-disabled="option.disabled || undefined"
            @mouseenter="cursor = index" @mousedown.prevent @click="choose(option)">
          <span class="dd-label">{{ option.label }}</span>
          <font-awesome-icon v-if="option.id === modelValue" class="dd-check" icon="fa-solid fa-check"/>
        </li>
      </ul>
    </Teleport>
  </div>
</template>

<script>
// Themed replacement for <select>. Options: strings, or {id, label, disabled}.
// The list is teleported to <body> so modals and cards can't clip it.
export default {
  name: "Dropdown",
  emits: ["update:modelValue", "change"],

  props: {
    modelValue: {type: [String, Number, Boolean], default: null},
    options: {type: Array, required: true},
    placeholder: {type: String, default: ""},
    icon: {type: String, default: null},
    ariaLabel: {type: String, default: undefined},
    // 'field' (form control) or 'pill' (compact, toolbar)
    variant: {type: String, default: "field"},
    disabled: {type: Boolean, default: false},
  },

  data() {
    return {open: false, cursor: -1, listStyle: {}, typed: "", typedTimer: null};
  },

  computed: {
    items() {
      return this.options.map(o => (typeof o === "object" && o !== null ? o : {id: o, label: String(o)}));
    },
    selected() {
      return this.items.find(o => o.id === this.modelValue);
    },
  },

  methods: {
    toggle() {
      this.open ? this.close() : this.show();
    },

    show() {
      if (this.disabled) return;
      this.open = true;
      this.cursor = Math.max(0, this.items.findIndex(o => o.id === this.modelValue));
      this.place();
      this.$nextTick(() => {
        this.place();
        this.$refs.list?.focus({preventScroll: true});
        this.scrollToCursor();
      });
      document.addEventListener("mousedown", this.onOutside, true);
      window.addEventListener("resize", this.close);
      window.addEventListener("scroll", this.onScroll, true);
    },

    close(refocus = false) {
      if (!this.open) return;
      this.open = false;
      document.removeEventListener("mousedown", this.onOutside, true);
      window.removeEventListener("resize", this.close);
      window.removeEventListener("scroll", this.onScroll, true);
      if (refocus === true) this.$refs.trigger?.focus();
    },

    // Below the trigger, or above it when there's no room; never off-screen
    place() {
      const rect = this.$refs.trigger?.getBoundingClientRect();
      if (!rect) return;
      const listHeight = Math.min(this.$refs.list?.scrollHeight ?? 280, 280);
      const below = window.innerHeight - rect.bottom - 8;
      const up = below < listHeight && rect.top > below;
      const width = Math.max(rect.width, 170);
      const left = Math.min(rect.left, window.innerWidth - width - 8);
      this.listStyle = {
        left: `${Math.max(8, left)}px`,
        minWidth: `${width}px`,
        maxHeight: `${Math.max(120, (up ? rect.top : below) - 8)}px`,
        ...(up ? {bottom: `${window.innerHeight - rect.top + 4}px`} : {top: `${rect.bottom + 4}px`}),
      };
    },

    onScroll(e) {
      // Scrolling inside the list is fine; scrolling the page closes it
      if (this.$refs.list && this.$refs.list.contains(e.target)) return;
      this.close();
    },

    onOutside(e) {
      if (this.$el.contains(e.target) || this.$refs.list?.contains(e.target)) return;
      this.close();
    },

    choose(option) {
      if (!option || option.disabled) return;
      this.close(true);
      if (option.id !== this.modelValue) {
        this.$emit("update:modelValue", option.id);
        this.$emit("change", option.id);
      }
    },

    move(step) {
      const n = this.items.length;
      if (!n) return;
      let i = this.cursor;
      for (let tries = 0; tries < n; tries++) {
        i = (i + step + n) % n;
        if (!this.items[i].disabled) break;
      }
      this.cursor = i;
      this.scrollToCursor();
    },

    scrollToCursor() {
      this.$nextTick(() => {
        this.$refs.list?.children[this.cursor]?.scrollIntoView({block: "nearest"});
      });
    },

    typeAhead(key) {
      clearTimeout(this.typedTimer);
      this.typed += key.toLowerCase();
      this.typedTimer = setTimeout(() => { this.typed = ""; }, 600);
      const i = this.items.findIndex(o => !o.disabled && o.label.toLowerCase().startsWith(this.typed));
      if (i >= 0) {
        this.cursor = i;
        this.scrollToCursor();
      }
    },

    onTriggerKey(e) {
      // Modal focus traps may keep focus on the trigger: drive the open list from here
      if (this.open) {
        this.onListKey(e);
        return;
      }
      if (["ArrowDown", "ArrowUp", "Enter", " "].includes(e.key)) {
        e.preventDefault();
        this.show();
      }
    },

    onListKey(e) {
      switch (e.key) {
        case "ArrowDown": e.preventDefault(); this.move(1); break;
        case "ArrowUp": e.preventDefault(); this.move(-1); break;
        case "Home": e.preventDefault(); this.cursor = 0; this.scrollToCursor(); break;
        case "End": e.preventDefault(); this.cursor = this.items.length - 1; this.scrollToCursor(); break;
        case "Enter":
        case " ": e.preventDefault(); this.choose(this.items[this.cursor]); break;
        case "Escape": e.preventDefault(); e.stopPropagation(); this.close(true); break;
        case "Tab": this.close(); break;
        default:
          if (e.key.length === 1) this.typeAhead(e.key);
      }
    },
  },

  beforeUnmount() {
    this.close();
  },
};
</script>

<style scoped>
.dd {
  position: relative;
  display: inline-flex;
  min-width: 0;
}

.dd-trigger {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  min-width: 0;
  height: 32px;
  padding: 0 10px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  background: var(--ag-bg);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  font-weight: 600;
  text-align: left;
  cursor: pointer;
  transition: border-color var(--ag-speed) ease, background-color var(--ag-speed) ease;
}

.dd-trigger:hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--ag-accent) 55%, var(--ag-divider));
  background: color-mix(in srgb, var(--ag-accent) 8%, var(--ag-bg));
}

.dd-trigger:hover:not(:disabled) .dd-caret,
.dd-trigger:hover:not(:disabled) .dd-icon {
  color: var(--ag-text);
}

.dd-trigger:focus-visible,
.dd.open .dd-trigger {
  outline: none;
  border-color: var(--ag-accent);
}

.dd-trigger:disabled {
  opacity: 0.5;
  cursor: default;
}

.dd-icon {
  color: var(--ag-text-dim);
  font-size: 12px;
}

.dd-value {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dd-value.placeholder {
  color: var(--ag-text-dim);
}

.dd-caret {
  color: var(--ag-text-dim);
  font-size: 11px;
  transition: transform var(--ag-speed) ease;
}

.dd.open .dd-caret {
  transform: rotate(180deg);
}

/* Compact toolbar look */
.pill .dd-trigger:hover:not(:disabled) {
  background: color-mix(in srgb, var(--ag-accent) 12%, var(--ag-surface));
}

.pill .dd-trigger {
  height: 30px;
  padding: 0 12px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--ag-surface) 85%, transparent);
  backdrop-filter: blur(8px);
  font-size: var(--ag-fs-sm);
}
</style>

<style>
/* The list lives in <body>, so it can't use scoped styles */
.dd-list {
  position: fixed;
  /* Above modals (their mask is 9998), same level as the other pop-up menus */
  z-index: 1000000;
  margin: 0;
  padding: 5px;
  list-style: none;
  overflow-y: auto;
  border: 1px solid var(--ag-divider);
  border-radius: 10px;
  background: var(--ag-surface);
  box-shadow: 0 14px 40px rgba(0, 0, 0, 0.5);
  outline: none;
  animation: dd-in 110ms ease-out;
}

.dd-option {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 8px 10px;
  border-radius: 6px;
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  white-space: nowrap;
  cursor: pointer;
  transition: background-color 80ms ease;
}

.dd-option.active {
  background: color-mix(in srgb, var(--ag-accent) 18%, var(--ag-surface));
}

.dd-option.chosen:not(.active) {
  background: color-mix(in srgb, var(--ag-accent) 8%, var(--ag-surface));
}

.dd-option.chosen {
  color: var(--ag-text);
  font-weight: 700;
}

.dd-option.off {
  opacity: 0.4;
  cursor: default;
}

.dd-check {
  color: var(--ag-accent);
  font-size: 11px;
}

@keyframes dd-in {
  from { opacity: 0; transform: translateY(-4px); }
  to { opacity: 1; transform: none; }
}
</style>
