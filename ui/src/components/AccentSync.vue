<template>
  <span hidden></span>
</template>

<script>
import {store} from "@/store";

const STORAGE_KEY = "above.accentFollowsLighting";
const VARS = ["--ag-accent", "--ag-accent-dim", "--ag-accent-hover", "--ag-accent-glow"];

export function accentFollowsLighting() {
  return localStorage.getItem(STORAGE_KEY) !== "false";
}

export function setAccentFollowsLighting(enabled) {
  localStorage.setItem(STORAGE_KEY, enabled ? "true" : "false");
  window.dispatchEvent(new Event("ag-accent-setting"));
}

function hexToHsl(hex) {
  const r = parseInt(hex.substr(0, 2), 16) / 255;
  const g = parseInt(hex.substr(2, 2), 16) / 255;
  const b = parseInt(hex.substr(4, 2), 16) / 255;
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l = (max + min) / 2;
  let h = 0;
  let s = 0;
  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    if (max === r) h = (g - b) / d + (g < b ? 6 : 0);
    else if (max === g) h = (b - r) / d + 2;
    else h = (r - g) / d + 4;
    h *= 60;
  }
  return [Math.round(h), Math.round(s * 100), Math.round(l * 100)];
}

// Keeps the app's accent colour in step with the GoXLR's logo/accent lighting.
export default {
  name: "AccentSync",

  data() {
    return {enabled: accentFollowsLighting()};
  },

  computed: {
    colour() {
      return store.getActiveDevice()?.lighting?.simple?.Accent?.colour_one;
    },
  },

  watch: {
    colour: {immediate: true, handler() { this.apply(); }},
    enabled() { this.apply(); },
  },

  mounted() {
    window.addEventListener("ag-accent-setting", this.onSetting);
  },

  beforeUnmount() {
    window.removeEventListener("ag-accent-setting", this.onSetting);
  },

  methods: {
    onSetting() {
      this.enabled = accentFollowsLighting();
    },

    apply() {
      const root = document.documentElement.style;
      if (!this.enabled || !this.colour || !/^[0-9A-Fa-f]{6}$/.test(this.colour)) {
        VARS.forEach(v => root.removeProperty(v));
        return;
      }
      let [h, s, l] = hexToHsl(this.colour);
      // Stay readable: white text sits on the accent, and it glows on a dark background
      s = s < 12 ? s : Math.max(s, 55);
      l = Math.min(Math.max(l, 38), 52);
      root.setProperty("--ag-accent", `hsl(${h}, ${s}%, ${l}%)`);
      root.setProperty("--ag-accent-dim", `hsl(${h}, ${s}%, ${Math.max(l - 14, 20)}%)`);
      root.setProperty("--ag-accent-hover", `hsl(${h}, ${Math.min(s + 10, 100)}%, ${Math.min(l + 10, 62)}%)`);
      root.setProperty("--ag-accent-glow", `hsla(${h}, ${s}%, ${l + 8}%, 0.55)`);
    },
  },
};
</script>
