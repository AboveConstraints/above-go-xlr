<template>
  <div class="rail-wrap">
    <nav class="profile-rail" @mouseleave="supportOpen = false" :aria-label="$t('message.navigation.accessibilityProfileSection')">
      <!-- Brand -->
      <div class="rail-head">
        <img class="rail-logo" src="@/assets/above-logo.png" alt="Above" />
        <span class="rail-brand">Above<span class="rail-brand-accent">GoXLR</span></span>
      </div>

      <div class="rail-scroll">
        <!-- Profiles (open in a shared modal) -->
        <div class="rail-section">{{ $t('message.system.rail.profiles') }}</div>
        <div class="rail-group">
          <button v-for="entry in entries" :key="entry.key" class="rail-item"
                  @click="openEntry(entry)" :title="entry.label" :aria-label="entry.label">
            <span class="rail-icon">
              <font-awesome-layers v-if="entry.key === 'mic'" class="mic-profile-icon" fixed-width>
                <font-awesome-icon icon="fa-solid fa-microphone-lines" />
                <font-awesome-icon icon="fa-solid fa-user" transform="shrink-9 down-7 right-7" class="mic-user-badge" />
              </font-awesome-layers>
              <font-awesome-icon v-else :icon="entry.icon" />
            </span>
            <span class="rail-label">{{ entry.label }}</span>
          </button>
        </div>

        <!-- Things you use while live -->
        <div class="rail-section">{{ $t('message.system.rail.controls') }}</div>
        <div class="rail-group rail-system">
          <SoundboardButton />
          <LightingStudio />
          <ButtonActionsButton />
        </div>

        <!-- Hardware setup -->
        <div class="rail-section">{{ $t('message.system.rail.device') }}</div>
        <div class="rail-group rail-system">
          <MicSetupButton />
          <SwitchDeviceButton v-if="store.getDeviceCount() > 1" />
          <FirmwareUpdateButton />
          <PowerButton />
        </div>
      </div>

      <!-- Footer: utility Settings (gear) pinned at the bottom -->
      <div class="rail-foot">
        <!-- Help and info sit with Settings, apart from the actions above -->
        <button class="rail-item support-toggle" :aria-expanded="supportOpen" @click="supportOpen = !supportOpen">
          <span class="rail-icon"><font-awesome-icon icon="fa-solid fa-headset"/></span>
          <span class="rail-label">{{ $t('message.system.rail.support') }}</span>
          <span class="rail-label chevron" :class="{ open: supportOpen }">
            <font-awesome-icon icon="fa-solid fa-angle-right"/>
          </span>
        </button>
        <div v-show="supportOpen" class="rail-group rail-system support-items">
          <HelpButton />
          <AboutButton />
          <LicenseButton />
        </div>
        <div class="rail-settings">
          <SettingsButton />
        </div>
      </div>
    </nav>

    <AccessibleModal ref="modal" :width="'620px'" :show_footer="false">
      <template v-slot:title>
        <span class="modal-heading"><font-awesome-icon :icon="activeIcon" /> {{ activeLabel }}</span>
      </template>
      <div class="modal-handler">
        <component :is="activeComponent" v-if="activeComponent" />
      </div>
    </AccessibleModal>
  </div>
</template>

<script>
import { markRaw } from "vue";
import { FontAwesomeLayers } from "@fortawesome/vue-fontawesome";
import { store } from "@/store";
import AccessibleModal from "@/components/design/modal/AccessibleModal.vue";
import ProfileHandler from "@/components/profiles/handlers/ProfileHandler.vue";
import MicProfileHandler from "@/components/profiles/handlers/MicProfileHandler.vue";
import PresetHandler from "@/components/sections/files/PresetHandler.vue";
import SampleHandler from "@/components/sections/files/SampleHandler.vue";
import { isDeviceMini } from "@/util/util";

// System option buttons (each wraps its own trigger + modal)
import MicSetupButton from "@/components/sections/system/modals/MicSetupButton.vue";
import SoundboardButton from "@/components/sections/system/modals/SoundboardButton.vue";
import SwitchDeviceButton from "@/components/sections/system/modals/SwitchDeviceButton.vue";
import FirmwareUpdateButton from "@/components/sections/system/modals/FirmwareUpdateButton.vue";
import PowerButton from "@/components/sections/system/modals/PowerButton.vue";
import LightingStudio from "@/components/sections/lighting/LightingStudio.vue";
import ButtonActionsButton from "@/components/sections/system/modals/ButtonActionsButton.vue";
import AboutButton from "@/components/sections/system/modals/AboutButton.vue";
import LicenseButton from "@/components/sections/system/modals/LicenseButton.vue";
import HelpButton from "@/components/sections/system/HelpButton.vue";
import SettingsButton from "@/components/sections/system/modals/SettingsButton.vue";

export default {
  name: "ProfileSidebar",
  components: {
    AccessibleModal, FontAwesomeLayers,
    SoundboardButton, MicSetupButton, SwitchDeviceButton, FirmwareUpdateButton, PowerButton,
    ButtonActionsButton, LightingStudio, AboutButton, LicenseButton, HelpButton, SettingsButton,
  },

  data() {
    return {
      supportOpen: false,
      activeComponent: null,
      activeLabel: "",
      activeIcon: "fa-solid fa-folder",
    };
  },

  computed: {
    store() {
      return store;
    },
    entries() {
      const all = [
        { key: "profiles", label: this.$t('message.navigation.profiles'), icon: "fa-solid fa-folder", component: ProfileHandler },
        { key: "mic", label: this.$t('message.microphone.profiles.title'), icon: "fa-solid fa-microphone-lines", component: MicProfileHandler },
        { key: "samples", label: this.$t('message.navigation.samples'), icon: "fa-solid fa-music", component: SampleHandler, fullOnly: true },
        { key: "presets", label: this.$t('message.navigation.presets'), icon: "fa-solid fa-book-open", component: PresetHandler, fullOnly: true },
      ];
      return all.filter(e => !(e.fullOnly && isDeviceMini()));
    },
  },

  methods: {
    openEntry(entry) {
      this.activeComponent = markRaw(entry.component);
      this.activeLabel = entry.label;
      this.activeIcon = entry.icon;
      this.$nextTick(() => this.$refs.modal.openModal());
    },
  },
};
</script>

<style scoped>
/* In-flow placeholder reserves the collapsed width; the nav is fixed full-height
   and expands over the content on hover.
   Rule: collapsed and expanded share the exact same item layout (fixed heights,
   left-aligned icons in a 36px column). Only the rail width and the label
   opacity change, so nothing moves under the cursor when it expands. */
.rail-wrap {
  --rail-collapsed: 48px;
  --rail-expanded: 212px;
  --rail-item-h: 36px;
  --rail-icon-w: 36px;
  width: var(--rail-collapsed);
  flex-shrink: 0;
}

.profile-rail {
  position: fixed;
  top: 0;
  left: 0;
  bottom: 0;
  z-index: 40;
  display: flex;
  flex-direction: column;
  width: var(--rail-collapsed);
  padding: 8px 6px;
  box-sizing: border-box;
  background-color: var(--ag-surface);
  border-right: 1px solid var(--ag-divider);
  overflow: hidden;
  /* collapse immediately */
  transition: width 160ms ease, box-shadow 160ms ease;
}

.profile-rail:hover {
  width: var(--rail-expanded);
  box-shadow: 6px 0 28px rgba(0, 0, 0, 0.45);
  /* small hover-intent delay so passing the mouse over the rail doesn't pop it open */
  transition-delay: 120ms;
}

/* Brand */
.rail-head {
  display: flex;
  align-items: center;
  gap: 8px;
  height: var(--rail-item-h);
  margin-bottom: 8px;
  flex-shrink: 0;
}

.rail-logo {
  width: 36px;
  height: 36px;
  margin-left: calc((var(--rail-icon-w) - 36px) / 2);
  flex-shrink: 0;
  border-radius: 7px;
  /* Logo art is transparent with red slashes + white mark, so use a dark
     surface (not the accent fill) so the red reads, with a subtle glow. */
  background-color: var(--ag-surface);
  object-fit: contain;
  padding: 1px;
  box-sizing: border-box;
}

.rail-brand {
  font-size: 15px;
  font-weight: 700;
  letter-spacing: 0.3px;
  color: var(--ag-text);
  white-space: nowrap;
}

.rail-brand-accent {
  color: var(--ag-accent);
  margin-left: 2px;
}

.rail-scroll {
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
  scrollbar-width: none;
}

.rail-scroll::-webkit-scrollbar {
  display: none;
}

.rail-group {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

/* Group heading: a thin line when collapsed, a small label when expanded.
   Same height in both states, so items never move. */
.rail-section {
  position: relative;
  height: 22px;
  margin-top: 6px;
  padding-left: 10px;
  line-height: 22px;
  font-size: 10.5px;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  white-space: nowrap;
  color: transparent;
  transition: color 120ms ease;
}

.rail-section:first-child {
  margin-top: 0;
}

.rail-section::before {
  content: "";
  position: absolute;
  left: 6px;
  right: 6px;
  top: 50%;
  height: 1px;
  background-color: var(--ag-divider);
  transition: opacity 120ms ease;
}

.profile-rail:hover .rail-section {
  color: var(--ag-text-dim);
  transition-delay: 160ms;
}

.profile-rail:hover .rail-section::before {
  opacity: 0;
  transition-delay: 160ms;
}

.rail-foot {
  flex-shrink: 0;
  margin-top: 8px;
  padding-top: 8px;
  border-top: 1px solid var(--ag-divider);
}

.rail-settings {
  margin-top: 6px;
  padding-top: 6px;
  border-top: 1px solid var(--ag-divider);
}

.support-toggle .chevron {
  margin-left: auto;
  padding-right: 10px;
  font-size: 11px;
  transition: transform var(--ag-speed) ease, opacity 120ms ease;
}

.support-toggle .chevron.open {
  transform: rotate(90deg);
}

.support-items :deep(.img-section) {
  font-size: 15px;
}

/* ---- Items: own entries and the System BigButtons share one layout ---- */
.rail-item,
.rail-system :deep(button.content),
.rail-foot :deep(button.content) {
  display: flex;
  flex-direction: row;
  align-items: center;
  justify-content: flex-start;
  gap: 8px;
  width: 100%;
  height: var(--rail-item-h);
  min-width: 0;
  max-width: none;
  margin: 0;
  padding: 0;
  border: none;
  border-radius: var(--ag-radius);
  background: transparent;
  box-shadow: none;
  color: var(--ag-text-dim);
  font-family: var(--ag-font);
  white-space: nowrap;
  cursor: pointer;
  transition: background-color var(--ag-speed) ease, color var(--ag-speed) ease;
}

.rail-item:hover,
.rail-system :deep(button.content:hover),
.rail-foot :deep(button.content:hover) {
  background-color: var(--ag-surface-2);
  border-color: transparent;
  box-shadow: none;
  color: var(--ag-text);
}

.rail-icon,
.rail-system :deep(.img-section),
.rail-foot :deep(.img-section) {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: var(--rail-icon-w);
  height: var(--rail-item-h);
  flex-shrink: 0;
  font-size: 19px;
  color: inherit;
  background: transparent;
}

.rail-label,
.rail-system :deep(.iconTitle),
.rail-foot :deep(.iconTitle) {
  height: auto;
  line-height: 1.2;
  padding: 0;
  border: none;
  background: transparent;
  color: inherit;
  font-size: 13.5px;
  text-align: left;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* Labels fade with the rail instead of being removed, so item sizes never change */
.rail-label,
.rail-brand,
.rail-system :deep(.iconTitle),
.rail-foot :deep(.iconTitle) {
  opacity: 0;
  transition: opacity 120ms ease;
}

.profile-rail:hover .rail-label,
.profile-rail:hover .rail-brand,
.profile-rail:hover .rail-system :deep(.iconTitle),
.profile-rail:hover .rail-foot :deep(.iconTitle) {
  opacity: 1;
  transition-delay: 160ms;
}

/* Mic Profiles: microphone with a small crimson "user" badge to differentiate
   it from the plain Mic Setup microphone. */
.mic-profile-icon {
  font-size: 19px;
}

.mic-profile-icon .mic-user-badge {
  color: var(--ag-accent);
  /* a thin surface-coloured outline so the badge separates from the mic */
  stroke: var(--ag-surface);
  stroke-width: 22px;
  paint-order: stroke;
}

.rail-item:hover .mic-profile-icon .mic-user-badge {
  stroke: var(--ag-surface-2);
}

.modal-heading {
  display: inline-flex;
  align-items: center;
  gap: 10px;
}

.modal-handler {
  padding-top: 4px;
}
</style>
