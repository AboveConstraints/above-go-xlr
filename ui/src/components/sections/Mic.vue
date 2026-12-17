<template>
  <div class="mic-tab">
    <!-- One view switch for the whole tab; outside the scroller so it stays put -->
    <div class="mic-bar">
      <Segmented :options="viewOptions" :model-value="view" @update:model-value="setView"
                 :label="$t('message.navigation.microphone')"/>
    </div>

    <ContentContainer>
      <div class="mic-wrap">
        <MicQuick v-if="view === 'quick'"/>
        <CenteredContainer v-else>
          <Gate ref="gate" />
          <Equaliser/>
          <Compressor/>
          <MicExtra />
        </CenteredContainer>
      </div>
    </ContentContainer>
  </div>
</template>

<script>
import Gate from "./mic/Gate.vue";
import Equaliser from "./mic/Equalizer.vue";
import Compressor from "./mic/Compressor.vue";
import MicExtra from "./mic/MicExtra.vue";
import ContentContainer from "@/components/containers/ContentContainer.vue";
import CenteredContainer from "@/components/containers/CenteredContainer.vue";
import Segmented from "@/components/design/Segmented.vue";
import MicQuick from "@/components/sections/mic/MicQuick.vue";
import {store} from "@/store";
import {websocket} from "@/util/sockets";

const VIEW_KEY = "above.micView";

// display key in the status -> element name for SetElementDisplayMode
const ELEMENTS = {gate: "NoiseGate", equaliser: "Equaliser", compressor: "Compressor"};

export default {
  name: "MicSections",
  components: {
    Segmented,
    MicQuick,
    ContentContainer,
    CenteredContainer,
    MicExtra, Compressor, Equaliser, Gate},

  data() {
    return {quick: localStorage.getItem(VIEW_KEY) === "quick"};
  },

  computed: {
    viewOptions() {
      return [
        {id: "quick", label: this.$t('message.micQuick.view')},
        {id: "simple", label: this.$t('message.common.simple')},
        {id: "advanced", label: this.$t('message.common.advanced')},
      ];
    },
    // Advanced only when every section is advanced
    advanced() {
      const display = store.getActiveDevice()?.settings?.display;
      if (!display) return false;
      return Object.keys(ELEMENTS).every(key => display[key] === "Advanced");
    },
    view() {
      if (this.quick) return "quick";
      return this.advanced ? "advanced" : "simple";
    },
  },

  methods: {
    setView(view) {
      this.quick = view === "quick";
      localStorage.setItem(VIEW_KEY, view === "quick" ? "quick" : "detailed");
      if (view !== "quick") this.setAdvanced(view === "advanced");
    },

    setAdvanced(advanced) {
      if (advanced === this.advanced) return;
      const display = store.getActiveDevice().settings.display;
      const mode = advanced ? "Advanced" : "Simple";
      for (const [key, element] of Object.entries(ELEMENTS)) {
        display[key] = mode;
        websocket.send_command(store.getActiveSerial(), {"SetElementDisplayMode": [element, mode]});
      }
    },
  },
}
</script>

<style scoped>
.mic-wrap {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
}

.mic-tab {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.mic-bar {
  position: sticky;
  top: 8px;
  z-index: 20;
  display: flex;
  justify-content: center;
  margin-bottom: 15px;
}

/* The switch floats over the sections while scrolling: give it a solid backing */
.mic-bar > :deep(*) {
  background: color-mix(in srgb, var(--ag-surface) 92%, transparent);
  backdrop-filter: blur(10px);
  box-shadow: 0 6px 18px rgba(0, 0, 0, 0.35);
}
</style>
