<template>
  <ContentContainer>
    <div class="mic-wrap">
      <MicQuick/>
      <!-- One Simple / Advanced switch for every mic section -->
      <Segmented class="mode" :options="modeOptions" :model-value="advanced" @update:model-value="setAdvanced"
                 :label="$t('message.common.advanced')"/>
      <CenteredContainer>
        <Gate ref="gate" />
        <Equaliser/>
        <Compressor/>
        <MicExtra />
      </CenteredContainer>
    </div>
  </ContentContainer>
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

  computed: {
    modeOptions() {
      return [
        {id: false, label: this.$t('message.common.simple')},
        {id: true, label: this.$t('message.common.advanced')},
      ];
    },
    // Advanced only when every section is advanced
    advanced() {
      const display = store.getActiveDevice()?.settings?.display;
      if (!display) return false;
      return Object.keys(ELEMENTS).every(key => display[key] === "Advanced");
    },
  },

  methods: {
    setAdvanced(advanced) {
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

.mode {
  margin-bottom: 15px;
}
</style>
