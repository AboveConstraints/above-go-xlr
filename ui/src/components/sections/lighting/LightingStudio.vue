<template>
  <div>
    <BigButton id="lighting_studio" ref="ls_button" :title="$t('message.lighting.studio.title')" @button-clicked="open()">
      <font-awesome-icon icon="fa-solid fa-wand-magic-sparkles"/>
    </BigButton>

    <AccessibleModal width="1020px" ref="modal" id="lighting_studio_modal" :show_footer="false" body-padding="0">
      <template v-slot:title>
        <span class="heading">
          <font-awesome-icon icon="fa-solid fa-wand-magic-sparkles"/>
          {{ $t('message.lighting.studio.title') }}
        </span>
      </template>

      <div v-if="device" class="studio">
        <!-- ===== Themes ===== -->
        <div class="themes" role="group" :aria-label="$t('message.lighting.studio.themes')">
          <span class="themes-label">{{ $t('message.lighting.studio.themes') }}</span>
          <div class="theme-list">
            <button v-for="theme in themes" :key="theme.id" class="theme" :title="theme.name"
                    @click="applyTheme(theme)">
              <span class="theme-swatch"
                    :style="{ background: `linear-gradient(135deg, #${theme.top}, #${theme.bottom})`, boxShadow: `0 0 14px #${theme.bottom}66` }"></span>
              <span class="theme-name">{{ theme.name }}</span>
            </button>
            <button class="theme" :title="$t('message.lighting.studio.random')" @click="applyRandom">
              <span class="theme-swatch dice"><font-awesome-icon icon="fa-solid fa-dice"/></span>
              <span class="theme-name">{{ $t('message.lighting.studio.random') }}</span>
            </button>
          </div>
        </div>

        <div v-if="view === 'studio'" class="workspace">
          <!-- ===== Stage: a live, clickable GoXLR ===== -->
          <section class="stage" :style="stageStyle">
            <div class="stage-bar">
              <span class="hint">{{ $t('message.lighting.studio.clickHint') }}</span>
            </div>

            <!-- The same GoXLR drawing as the home screen, in pick mode -->
            <div class="device-view" :class="deviceClasses">
              <GoXLRVisualiser :highlighted-areas="[]" pick-mode :selected-parts="selection"
                               @part-click="e => pickPart(e.part, e.additive)"/>
            </div>

            <div class="quick">
              <button class="chip" :class="{ on: isGroupSelected('fader') }" @click="selectGroup('fader')">
                {{ $t('message.lighting.studio.allFaders') }}
              </button>
              <button class="chip" :class="{ on: isGroupSelected('mute') }" @click="selectGroup('mute')">
                {{ $t('message.lighting.studio.allMutes') }}
              </button>
              <button class="chip" :class="{ on: isGroupSelected('button') }" @click="selectGroup('button')">
                {{ $t('message.lighting.studio.allButtons') }}
              </button>
              <button class="chip" :class="{ on: selection[0] === 'Accent' }" @click="pickPart('Accent', false)">
                {{ $t('message.lighting.studio.parts.accent') }}
              </button>
              <button class="chip" :class="{ on: selection[0] === 'Global' }" @click="selection = ['Global']">
                {{ $t('message.lighting.studio.everything') }}
              </button>
            </div>
          </section>

          <!-- ===== Inspector ===== -->
          <section class="inspector">
            <Segmented block :options="panelOptions" v-model="panel" :label="$t('message.lighting.studio.title')"/>

            <!-- Colours for the selection -->
            <template v-if="panel === 'colour'">
              <div v-if="selection.length === 0" class="empty">
                <font-awesome-icon icon="fa-solid fa-hand-pointer" class="empty-icon"/>
                <p>{{ $t('message.lighting.studio.nothingSelected') }}</p>
              </div>

              <template v-else>
                <div class="sel-title">
                  <span>{{ selectionTitle }}</span>
                  <button v-if="slots.length === 2" class="ghost" :title="$t('message.lighting.studio.swap')"
                          @click="swapSlots">
                    <font-awesome-icon icon="fa-solid fa-right-left"/> {{ $t('message.lighting.studio.swap') }}
                  </button>
                </div>

                <div class="slots">
                  <button v-for="(slot, i) in slots" :key="slot.label" class="slot" :class="{ active: activeSlot === i }"
                          @click="activeSlot = i">
                    <span class="slot-swatch" :style="{ background: '#' + slot.value, boxShadow: `0 0 12px #${slot.value}88` }"></span>
                    <span class="slot-text">
                      <span class="slot-label">{{ slot.label }}</span>
                      <span class="slot-hex">#{{ slot.value }}</span>
                    </span>
                  </button>
                </div>

                <div class="palette" role="group" :aria-label="$t('message.lighting.studio.palette')">
                  <button v-for="c in palette" :key="c" class="swatch" :style="{ background: '#' + c }"
                          :class="{ current: currentSlotValue === c }" :aria-label="'#' + c"
                          @click="setColour(c)"></button>
                  <label class="swatch custom" :title="$t('message.lighting.studio.custom')">
                    <font-awesome-icon icon="fa-solid fa-eye-dropper"/>
                    <input type="color" :value="'#' + currentSlotValue" @input="e => liveColour(e.target.value)"
                           @change="e => setColour(e.target.value.substring(1).toUpperCase())"/>
                  </label>
                </div>

                <label class="hex">
                  <span>HEX</span>
                  <input type="text" maxlength="7" :value="'#' + currentSlotValue" spellcheck="false"
                         @change="e => setHex(e.target.value)"/>
                </label>

                <!-- Fader style -->
                <div v-if="selectionKind === 'fader'" class="field">
                  <span class="field-label">{{ $t('message.lighting.studio.style') }}</span>
                  <Segmented block :options="faderStyleOptions" :model-value="faderStyle"
                             @update:model-value="setFaderStyle"/>
                </div>

                <!-- Button off style -->
                <div v-if="selectionKind === 'button'" class="field">
                  <span class="field-label">{{ $t('message.lighting.studio.whenOff') }}</span>
                  <Segmented block :options="offStyleOptions" :model-value="offStyle"
                             @update:model-value="setOffStyle"/>
                </div>
              </template>
            </template>

            <!-- Effects -->
            <template v-else>
              <div v-if="animationSupported" class="field">
                <span class="field-label">{{ $t('message.lighting.studio.animation') }}</span>
                <div class="fx-grid">
                  <button v-for="mode in animationModes" :key="mode.id" class="fx" :class="{ on: animationMode === mode.id }"
                          @click="send({ SetAnimationMode: mode.id })">
                    <span class="fx-preview" :class="'fx-' + mode.id"></span>
                    {{ mode.label }}
                  </button>
                </div>
                <RangeRow v-if="animationMode !== 'None'" :label="$t('message.lighting.global.animations.mod1')"
                          :min="0" :max="255" :model-value="anim.mod1"
                          @update:model-value="v => anim.mod1 = v" @change="v => send({ SetAnimationMod1: v })"/>
                <RangeRow v-if="animationMode === 'RainbowBright' || animationMode === 'RainbowDark'"
                          :label="$t('message.lighting.global.animations.mod2')" :min="0" :max="255"
                          :model-value="anim.mod2" @update:model-value="v => anim.mod2 = v"
                          @change="v => send({ SetAnimationMod2: v })"/>
                <Segmented v-if="animationMode !== 'None' && animationMode !== 'RetroRainbow'" block
                           :options="waterfallOptions" :model-value="anim.waterfall_direction"
                           @update:model-value="v => send({ SetAnimationWaterfall: v })"/>
              </div>

              <div class="field reactive">
                <div class="row">
                  <span class="field-label">{{ $t('message.lighting.global.reactive.title') }}</span>
                  <Toggle :model-value="reactive.enabled" :aria-label="$t('message.lighting.global.reactive.title')"
                          @update:model-value="v => send({ SetReactiveLighting: v })"/>
                </div>
                <p class="hint">{{ $t('message.lighting.global.reactive.description') }}</p>
                <template v-if="reactive.enabled">
                  <Segmented block :options="reactiveModes" :model-value="reactive.mode"
                             @update:model-value="v => send({ SetReactiveMode: v })"/>
                  <label class="select-row">
                    <span>{{ $t('message.lighting.global.reactive.source') }}</span>
                    <select :value="reactiveSettings.source" @change="e => setReactive({ source: e.target.value })">
                      <option v-for="s in reactiveSources" :key="s.id" :value="s.id">{{ s.label }}</option>
                    </select>
                  </label>
                  <label class="select-row">
                    <span>{{ $t('message.lighting.global.reactive.colour') }}</span>
                    <input type="color" class="mini-colour" :value="'#' + reactiveSettings.colour"
                           @change="e => setReactive({ colour: e.target.value.substring(1).toUpperCase() })"/>
                  </label>
                  <RangeRow :label="$t('message.lighting.global.reactive.brightness')" suffix="%"
                            :model-value="reactiveSettings.brightness"
                            @change="v => setReactive({ brightness: v })"/>
                  <RangeRow :label="$t('message.lighting.global.reactive.speed')"
                            :model-value="reactiveSettings.speed" @change="v => setReactive({ speed: v })"/>
                </template>
              </div>
            </template>

            <button class="ghost advanced-link" @click="view = 'advanced'">
              <font-awesome-icon icon="fa-solid fa-sliders"/> {{ $t('message.lighting.studio.advanced') }}
            </button>
          </section>
        </div>

        <!-- ===== Classic editor (every option, incl. full-size GoXLR areas) ===== -->
        <div v-else class="advanced">
          <button class="ghost" @click="view = 'studio'">
            <font-awesome-icon icon="fa-solid fa-arrow-left"/> {{ $t('message.lighting.studio.back') }}
          </button>
          <LightingTab/>
        </div>
      </div>
    </AccessibleModal>
  </div>
</template>

<script>
import BigButton from "@/components/buttons/BigButton.vue";
import AccessibleModal from "@/components/design/modal/AccessibleModal.vue";
import Segmented from "@/components/design/Segmented.vue";
import Toggle from "@/components/design/Toggle.vue";
import RangeRow from "@/components/design/RangeRow.vue";
import LightingTab from "@/components/sections/lighting/LightingTab.vue";
import GoXLRVisualiser from "@/components/visualisation/GoXLRVisualiser.vue";
import {store} from "@/store";
import {websocket} from "@/util/sockets";

const FADERS = ["A", "B", "C", "D"];
const MUTE_NAMES = {A: "Fader1Mute", B: "Fader2Mute", C: "Fader3Mute", D: "Fader4Mute"};

// One click themes: fader top/bottom, button on/off, accent
const THEMES = [
  {id: "above", name: "Above", top: "0E1015", bottom: "C12350", on: "C12350", off: "FFFFFF", accent: "C12350"},
  {id: "synthwave", name: "Synthwave", top: "FF2BD6", bottom: "5B2BFF", on: "FF2BD6", off: "5B2BFF", accent: "FF2BD6"},
  {id: "ocean", name: "Ocean", top: "00E5FF", bottom: "0040FF", on: "00B4FF", off: "FFFFFF", accent: "00E5FF"},
  {id: "toxic", name: "Toxic", top: "C6FF00", bottom: "00FF6A", on: "39FF14", off: "0B4D20", accent: "39FF14"},
  {id: "sunset", name: "Sunset", top: "FFD000", bottom: "FF2D55", on: "FF6A00", off: "FFD000", accent: "FF3D00"},
  {id: "ice", name: "Ice", top: "FFFFFF", bottom: "3FB8FF", on: "7FDBFF", off: "FFFFFF", accent: "FFFFFF"},
  {id: "gold", name: "Gold", top: "FFE08A", bottom: "B8860B", on: "FFC400", off: "FFFFFF", accent: "FFC400"},
  {id: "blood", name: "Blood", top: "FF1A1A", bottom: "3D0000", on: "FF0000", off: "3D0000", accent: "FF0000"},
  {id: "stealth", name: "Stealth", top: "2A2A2A", bottom: "FFFFFF", on: "FFFFFF", off: "2A2A2A", accent: "FFFFFF"},
];

const PALETTE = [
  "FF0000", "FF3D00", "FF8A00", "FFC400", "FFF200", "C6FF00", "39FF14", "00FF6A", "00FFC8",
  "00E5FF", "00A2FF", "0040FF", "5B2BFF", "9D00FF", "FF2BD6", "FF2D55", "C12350", "FFFFFF",
];

function hslToHex(h, s, l) {
  s /= 100;
  l /= 100;
  const k = n => (n + h / 30) % 12;
  const a = s * Math.min(l, 1 - l);
  const f = n => l - a * Math.max(-1, Math.min(k(n) - 3, Math.min(9 - k(n), 1)));
  return [f(0), f(8), f(4)].map(x => Math.round(x * 255).toString(16).padStart(2, "0")).join("").toUpperCase();
}


export default {
  name: "LightingStudio",
  components: {BigButton, AccessibleModal, Segmented, Toggle, RangeRow, LightingTab, GoXLRVisualiser},

  data() {
    return {
      faders: FADERS,
      themes: THEMES,
      palette: PALETTE,
      selection: [],
      activeSlot: 0,
      panel: "colour",
      view: "studio",
      // Local copy for smooth slider dragging
      anim: {mod1: 0, mod2: 0, waterfall_direction: "Down"},
    };
  },

  mounted() {
    // Right-clicking the device picture opens the studio on that part
    window.addEventListener("ag-open-lighting", this.onOpenRequest);
  },

  beforeUnmount() {
    window.removeEventListener("ag-open-lighting", this.onOpenRequest);
  },

  watch: {
    "device.lighting.animation": {
      deep: true,
      immediate: true,
      handler(a) {
        if (a) this.anim = {mod1: a.mod1, mod2: a.mod2, waterfall_direction: a.waterfall_direction};
      },
    },
    selectionKind() {
      this.activeSlot = 0;
    },
  },

  computed: {
    device() {
      return store.getActiveDevice();
    },
    lighting() {
      return this.device.lighting;
    },
    accent() {
      return this.lighting.simple?.Accent?.colour_one || "C12350";
    },
    globalColour() {
      return this.lighting.simple?.Global?.colour_one || this.accent;
    },
    animationSupported() {
      return this.lighting.animation?.supported;
    },
    animationMode() {
      return this.lighting.animation?.mode || "None";
    },
    reactive() {
      return this.device.reactive_lighting || {enabled: false, mode: "Spectrum", settings: {}};
    },
    reactiveSettings() {
      const s = this.reactive.settings || {};
      return {
        source: s.source || "Default",
        colour: s.colour || this.accent,
        brightness: s.brightness ?? 100,
        speed: s.speed ?? 50,
      };
    },

    stageStyle() {
      return {"--ambient": "#" + this.accent};
    },
    deviceClasses() {
      return {
        rainbow: ["RetroRainbow", "RainbowBright", "RainbowDark"].includes(this.animationMode),
        dark: this.animationMode === "RainbowDark",
        ripple: this.animationMode === "Ripple" || this.animationMode === "Simple",
        reactive: this.reactive.enabled,
      };
    },

    panelOptions() {
      return [
        {id: "colour", label: this.$t('message.lighting.studio.colours')},
        {id: "effects", label: this.$t('message.lighting.studio.effects')},
      ];
    },
    faderStyleOptions() {
      return [
        {id: "Gradient", label: this.$t('message.lighting.studio.styles.gradient')},
        {id: "Meter", label: this.$t('message.lighting.studio.styles.meter')},
        {id: "GradientMeter", label: this.$t('message.lighting.studio.styles.gradientMeter')},
        {id: "TwoColour", label: this.$t('message.lighting.studio.styles.twoColour')},
      ];
    },
    offStyleOptions() {
      return [
        {id: "Dimmed", label: this.$t('message.lighting.studio.off.dimmed')},
        {id: "Colour2", label: this.$t('message.lighting.studio.off.colour2')},
        {id: "DimmedColour2", label: this.$t('message.lighting.studio.off.dimmedColour2')},
      ];
    },
    animationModes() {
      const t = k => this.$t(`message.lighting.global.animations.modes.${k}`);
      return [
        {id: "None", label: t("none")},
        {id: "RetroRainbow", label: t("rainbowRetro")},
        {id: "RainbowBright", label: t("rainbowBright")},
        {id: "RainbowDark", label: t("rainbowDark")},
        {id: "Simple", label: t("simple")},
      ];
    },
    waterfallOptions() {
      return [
        {id: "Down", label: this.$t('message.lighting.global.animations.waterfallDown')},
        {id: "Up", label: this.$t('message.lighting.global.animations.waterfallUp')},
        {id: "Off", label: this.$t('message.lighting.global.animations.waterfallOff')},
      ];
    },
    reactiveModes() {
      const t = k => this.$t(`message.lighting.global.reactive.modes.${k}`);
      return [{id: "Spectrum", label: t("spectrum")}, {id: "Pulse", label: t("pulse")}, {id: "Level", label: t("level")}];
    },
    reactiveSources() {
      const t = k => this.$t(`message.lighting.global.reactive.sources.${k}`);
      return ["System", "Game", "Music", "Chat", "Broadcast", "Default"].map(id => ({id, label: t(id.toLowerCase())}));
    },

    // ---- selection ----
    selectionKind() {
      const first = this.selection[0];
      if (!first) return null;
      if (first.startsWith("fader:")) return "fader";
      if (first.startsWith("mute:") || first === "Bleep" || first === "Cough") return "button";
      if (first === "Accent") return "accent";
      return "global";
    },
    selectedFaders() {
      return this.selection.filter(s => s.startsWith("fader:")).map(s => s.substring(6));
    },
    selectedButtons() {
      return this.selection
        .map(s => s.startsWith("mute:") ? MUTE_NAMES[s.substring(5)] : s)
        .filter(s => s === "Bleep" || s === "Cough" || s.endsWith("Mute"));
    },
    selectionTitle() {
      const t = (k, p) => this.$t(`message.lighting.studio.parts.${k}`, p);
      if (this.selection.length > 1) {
        return this.$t('message.lighting.studio.multiple', {n: this.selection.length});
      }
      const s = this.selection[0];
      if (s.startsWith("fader:")) return t("fader", {n: this.faderNumber(s.substring(6))});
      if (s.startsWith("mute:")) return t("mute", {n: this.faderNumber(s.substring(5))});
      if (s === "Bleep") return t("bleep");
      if (s === "Cough") return t("cough");
      if (s === "Accent") return t("accent");
      return this.$t('message.lighting.studio.everything');
    },
    slots() {
      const t = k => this.$t(`message.lighting.studio.slots.${k}`);
      switch (this.selectionKind) {
        case "fader": {
          const c = this.lighting.faders[this.selectedFaders[0]].colours;
          return [{label: t("top"), value: c.colour_one}, {label: t("bottom"), value: c.colour_two}];
        }
        case "button": {
          const c = this.lighting.buttons[this.selectedButtons[0]].colours;
          return [{label: t("on"), value: c.colour_one}, {label: t("off"), value: c.colour_two}];
        }
        case "accent":
          return [{label: t("colour"), value: this.accent}];
        case "global":
          return [{label: t("colour"), value: this.globalColour}];
      }
      return [];
    },
    currentSlotValue() {
      return (this.slots[this.activeSlot] || this.slots[0])?.value || "FFFFFF";
    },
    faderStyle() {
      return this.lighting.faders[this.selectedFaders[0]]?.style;
    },
    offStyle() {
      return this.lighting.buttons[this.selectedButtons[0]]?.off_style;
    },
  },

  methods: {
    open(part) {
      this.view = "studio";
      if (part) this.selection = [part];
      this.$refs.modal.openModal(undefined, this.$refs.ls_button);
    },

    onOpenRequest(event) {
      const area = event.detail;
      const fader = typeof area === "string" && area.match(/^CHANNEL_([ABCD])$/);
      if (fader) {
        this.open("fader:" + fader[1]);
      } else if (area === "COUGH") {
        this.open("Cough");
      } else {
        this.open();
        this.view = "advanced";
      }
    },

    send(command) {
      return websocket.send_command(store.getActiveSerial(), command);
    },

    // ---- stage ----
    faderNumber(fader) {
      return FADERS.indexOf(fader) + 1;
    },

    // ---- selection ----
    sel(id) {
      return {selected: this.selection.includes(id)};
    },
    kindOf(id) {
      if (id.startsWith("fader:")) return "fader";
      if (id.startsWith("mute:") || id === "Bleep" || id === "Cough") return "button";
      return id === "Accent" ? "accent" : "global";
    },
    pickPart(id, additive) {
      this.panel = "colour";
      if (additive && this.selection.length && this.kindOf(id) === this.selectionKind && this.selectionKind !== "accent") {
        this.selection = this.selection.includes(id)
          ? this.selection.filter(s => s !== id)
          : [...this.selection, id];
        return;
      }
      this.selection = [id];
    },
    groupIds(group) {
      if (group === "fader") return FADERS.map(f => "fader:" + f);
      if (group === "mute") return FADERS.map(f => "mute:" + f);
      return [...FADERS.map(f => "mute:" + f), "Bleep", "Cough"];
    },
    selectGroup(group) {
      this.panel = "colour";
      this.selection = this.groupIds(group);
    },
    isGroupSelected(group) {
      const ids = this.groupIds(group);
      return ids.length === this.selection.length && ids.every(id => this.selection.includes(id));
    },

    // ---- colours ----
    liveColour(hex) {
      // Instant preview while dragging the system picker; the device updates on release
      this.applyLocal(hex.substring(1).toUpperCase());
    },
    setHex(value) {
      const hex = value.replace("#", "").trim().toUpperCase();
      if (/^[0-9A-F]{6}$/.test(hex)) this.setColour(hex);
    },
    applyLocal(hex) {
      const slot = this.slots.length === 2 ? this.activeSlot : 0;
      const key = slot === 0 ? "colour_one" : "colour_two";
      if (this.selectionKind === "fader") {
        this.selectedFaders.forEach(f => this.lighting.faders[f].colours[key] = hex);
      } else if (this.selectionKind === "button") {
        this.selectedButtons.forEach(b => this.lighting.buttons[b].colours[key] = hex);
      } else if (this.selectionKind === "accent") {
        this.lighting.simple.Accent.colour_one = hex;
      }
    },
    setColour(hex) {
      const slot = this.slots.length === 2 ? this.activeSlot : 0;
      switch (this.selectionKind) {
        case "fader":
          for (const f of this.selectedFaders) {
            const c = this.lighting.faders[f].colours;
            const top = slot === 0 ? hex : c.colour_one;
            const bottom = slot === 1 ? hex : c.colour_two;
            this.send({SetFaderColours: [f, top, bottom]});
          }
          break;
        case "button":
          for (const b of this.selectedButtons) {
            const c = this.lighting.buttons[b].colours;
            this.send({SetButtonColours: [b, slot === 0 ? hex : c.colour_one, slot === 1 ? hex : c.colour_two]});
          }
          break;
        case "accent":
          this.send({SetSimpleColour: ["Accent", hex]});
          break;
        case "global":
          this.send({SetGlobalColour: hex});
          break;
      }
      this.applyLocal(hex);
    },
    swapSlots() {
      if (this.selectionKind === "fader") {
        for (const f of this.selectedFaders) {
          const c = this.lighting.faders[f].colours;
          this.send({SetFaderColours: [f, c.colour_two, c.colour_one]});
        }
      } else if (this.selectionKind === "button") {
        for (const b of this.selectedButtons) {
          const c = this.lighting.buttons[b].colours;
          this.send({SetButtonColours: [b, c.colour_two, c.colour_one]});
        }
      }
    },
    setFaderStyle(style) {
      this.selectedFaders.forEach(f => this.send({SetFaderDisplayStyle: [f, style]}));
    },
    setOffStyle(style) {
      this.selectedButtons.forEach(b => this.send({SetButtonOffStyle: [b, style]}));
    },
    setReactive(change) {
      this.send({SetReactiveConfig: {...this.reactiveSettings, ...change}});
    },

    // ---- themes ----
    applyTheme(theme) {
      this.send({SetAllFaderColours: [theme.top, theme.bottom]});
      this.send({SetButtonGroupColours: ["FaderMute", theme.on, theme.off]});
      this.send({SetButtonColours: ["Bleep", theme.on, theme.off]});
      this.send({SetButtonColours: ["Cough", theme.on, theme.off]});
      this.send({SetSimpleColour: ["Accent", theme.accent]});
    },
    applyRandom() {
      const h = Math.floor(Math.random() * 360);
      const shift = 30 + Math.floor(Math.random() * 120);
      this.applyTheme({
        top: hslToHex((h + shift) % 360, 100, 55),
        bottom: hslToHex(h, 100, 50),
        on: hslToHex(h, 100, 55),
        off: hslToHex((h + shift) % 360, 90, 60),
        accent: hslToHex((h + shift) % 360, 100, 60),
      });
    },
  },
};
</script>

<style scoped>
.heading {
  display: inline-flex;
  align-items: center;
  gap: 10px;
}

.studio {
  display: flex;
  flex-direction: column;
}

/* ---------- Themes ---------- */
.themes {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 12px 18px;
  border-bottom: 1px solid var(--ag-divider);
  background: var(--ag-surface);
}

.themes-label {
  flex-shrink: 0;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
}

.theme-list {
  display: flex;
  gap: 8px;
  overflow-x: auto;
  scrollbar-width: thin;
  padding: 2px;
}

.theme {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  flex-shrink: 0;
  width: 64px;
  padding: 6px 4px;
  border: 1px solid transparent;
  border-radius: var(--ag-radius);
  background: transparent;
  color: var(--ag-text-dim);
  font-family: var(--ag-font);
  font-size: 11px;
  cursor: pointer;
  transition: background-color var(--ag-speed) ease, color var(--ag-speed) ease, transform var(--ag-speed) ease;
}

.theme:hover {
  background: var(--ag-surface-2);
  color: var(--ag-text);
  transform: translateY(-1px);
}

.theme-swatch {
  width: 36px;
  height: 36px;
  border-radius: 50%;
}

.theme-swatch.dice {
  display: flex;
  align-items: center;
  justify-content: center;
  background: conic-gradient(#ff2d55, #ffc400, #39ff14, #00e5ff, #5b2bff, #ff2bd6, #ff2d55);
  color: #fff;
  font-size: 16px;
  text-shadow: 0 1px 3px rgba(0, 0, 0, 0.6);
}

.theme:hover .theme-swatch.dice {
  animation: spin 1.2s linear infinite;
}

/* ---------- Workspace ---------- */
.workspace {
  display: grid;
  grid-template-columns: 1fr 340px;
  min-height: 460px;
}

.stage {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  padding: 14px 18px 18px;
  overflow: hidden;
  background:
    radial-gradient(ellipse 70% 55% at 50% 55%, color-mix(in srgb, var(--ambient) 22%, transparent), transparent 70%),
    var(--ag-bg);
  transition: background 400ms ease;
}

.stage-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
}

.hint {
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
}

/* The real GoXLR drawing */
.device-view {
  width: 100%;
  max-width: 330px;
  margin: auto 0;
  filter: drop-shadow(0 24px 40px rgba(0, 0, 0, 0.55));
}

.device-view :deep(#goxlr-visualiser) {
  width: 100%;
}

.device-view :deep(svg) {
  display: block;
  width: 100%;
  height: auto;
}

/* Effect previews on the drawing */
.device-view.rainbow :deep(.level),
.device-view.rainbow :deep(#Mute),
.device-view.rainbow :deep(#Bleep) {
  animation: hue 4s linear infinite;
}

.device-view.ripple :deep(.level) {
  animation: ripple 2.2s ease-in-out infinite;
}

.device-view.reactive :deep(.level) {
  animation: beat 0.5s ease-in-out infinite alternate;
}

/* Quick-select chips */
.quick {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 6px;
}

.chip {
  padding: 5px 12px;
  border: 1px solid var(--ag-divider);
  border-radius: 999px;
  background: var(--ag-surface);
  color: var(--ag-text-dim);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  cursor: pointer;
  transition: all var(--ag-speed) ease;
}

.chip:hover {
  color: var(--ag-text);
  border-color: var(--ag-text-dim);
}

.chip.on {
  border-color: var(--ag-accent);
  background: var(--ag-accent);
  color: #fff;
}

/* ---------- Inspector ---------- */
.inspector {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 14px 16px;
  border-left: 1px solid var(--ag-divider);
  background: var(--ag-surface);
}

.empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 40px 10px;
  color: var(--ag-text-dim);
  text-align: center;
}

.empty-icon {
  font-size: 28px;
  animation: nudge 1.6s ease-in-out infinite;
}

.sel-title {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  color: var(--ag-text);
  font-size: var(--ag-fs-lg);
  font-weight: 700;
}

.ghost {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 10px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  background: transparent;
  color: var(--ag-text-dim);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  cursor: pointer;
  transition: color var(--ag-speed) ease, border-color var(--ag-speed) ease;
}

.ghost:hover {
  color: var(--ag-text);
  border-color: var(--ag-text-dim);
}

.slots {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
  gap: 8px;
}

.slot {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius);
  background: var(--ag-bg);
  color: var(--ag-text);
  font-family: var(--ag-font);
  text-align: left;
  cursor: pointer;
  transition: border-color var(--ag-speed) ease;
}

.slot.active {
  border-color: var(--ag-accent);
  box-shadow: 0 0 0 1px var(--ag-accent);
}

.slot-swatch {
  flex-shrink: 0;
  width: 30px;
  height: 30px;
  border-radius: 7px;
  border: 1px solid rgba(255, 255, 255, 0.12);
}

.slot-text {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.slot-label {
  color: var(--ag-text-dim);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.slot-hex {
  font-size: var(--ag-fs-md);
  font-variant-numeric: tabular-nums;
}

.palette {
  display: grid;
  grid-template-columns: repeat(10, 1fr);
  gap: 6px;
}

.swatch {
  position: relative;
  aspect-ratio: 1;
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 50%;
  cursor: pointer;
  transition: transform var(--ag-speed) ease, box-shadow var(--ag-speed) ease;
}

.swatch:hover {
  transform: scale(1.18);
  box-shadow: 0 0 10px rgba(255, 255, 255, 0.25);
}

.swatch.current {
  box-shadow: 0 0 0 2px var(--ag-surface), 0 0 0 4px #fff;
}

.swatch.custom {
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  background: conic-gradient(#ff0000, #ffff00, #00ff00, #00ffff, #0000ff, #ff00ff, #ff0000);
  color: #fff;
  font-size: 11px;
  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.8);
}

.swatch.custom input {
  position: absolute;
  inset: 0;
  opacity: 0;
  cursor: pointer;
}

.hex {
  display: flex;
  align-items: center;
  gap: 10px;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  font-weight: 700;
}

.hex input,
.select-row select {
  flex: 1;
  height: 30px;
  padding: 0 10px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  background: var(--ag-bg);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  text-transform: uppercase;
  outline: none;
}

.select-row select {
  text-transform: none;
}

.hex input:focus,
.select-row select:focus {
  border-color: var(--ag-accent);
}

.field {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.field-label {
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  font-weight: 700;
  letter-spacing: 0.1em;
  text-transform: uppercase;
}

.row,
.select-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.select-row {
  color: var(--ag-text);
  font-size: var(--ag-fs-md);
}

.select-row select {
  flex: 0 1 170px;
}

.mini-colour {
  width: 44px;
  height: 26px;
  padding: 0 2px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  background: var(--ag-bg);
  cursor: pointer;
}

.reactive {
  padding-top: 12px;
  border-top: 1px solid var(--ag-divider);
}

.fx-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 6px;
}

.fx {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius);
  background: var(--ag-bg);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  text-align: left;
  cursor: pointer;
}

.fx.on {
  border-color: var(--ag-accent);
  box-shadow: 0 0 0 1px var(--ag-accent);
}

.fx-preview {
  flex-shrink: 0;
  width: 22px;
  height: 22px;
  border-radius: 5px;
  background: var(--ag-divider);
}

.fx-RetroRainbow,
.fx-RainbowBright,
.fx-RainbowDark {
  background: linear-gradient(135deg, #ff2d55, #ffc400, #39ff14, #00e5ff, #5b2bff);
  animation: hue 3s linear infinite;
}

.fx-RainbowDark {
  filter: brightness(0.55);
}

.fx-Simple {
  background: var(--ag-accent);
  animation: ripple 2s ease-in-out infinite;
}

.advanced-link {
  align-self: flex-start;
  margin-top: auto;
}

.advanced {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 8px;
  padding: 14px 16px;
}

.advanced > :last-child {
  width: 100%;
}

/* ---------- Animations ---------- */
@keyframes hue {
  from { filter: hue-rotate(0deg); }
  to { filter: hue-rotate(360deg); }
}

@keyframes ripple {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.35; }
}

@keyframes beat {
  from { filter: brightness(0.85); }
  to { filter: brightness(1.35); }
}

@keyframes ring {
  0%, 100% { outline-offset: 3px; }
  50% { outline-offset: 5px; }
}

@keyframes nudge {
  0%, 100% { transform: translateX(0); }
  50% { transform: translateX(-6px); }
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

@media (prefers-reduced-motion: reduce) {
  .device-view :deep(*), .fx-preview, .empty-icon, .theme-swatch {
    animation: none !important;
  }
}
</style>
