<template>
  <div v-if="device" class="quick-profiles">
    <!-- Mic profile -->
    <Dropdown variant="pill" icon="fa-solid fa-microphone-lines" :options="micProfiles" :model-value="activeMic"
              :aria-label="$t('message.micQuick.profile')" :title="$t('message.micQuick.profile')"
              @change="name => send({ LoadMicProfile: [name, true] })"/>

    <!-- Lighting from any saved profile -->
    <Dropdown variant="pill" icon="fa-solid fa-palette" :options="profiles" :model-value="null"
              :placeholder="$t('message.quickProfiles.colours')" :aria-label="$t('message.quickProfiles.coloursHint')"
              :title="$t('message.quickProfiles.coloursHint')"
              @change="name => send({ LoadProfileColours: name })"/>
  </div>
</template>

<script>
import Dropdown from "@/components/design/Dropdown.vue";
import {store} from "@/store";
import {websocket} from "@/util/sockets";

// Top-right shortcuts, reachable from every tab: switch mic profile, or apply
// the lighting from any saved profile.
export default {
  name: "QuickProfiles",
  components: {Dropdown},

  computed: {
    device() {
      return store.getActiveDevice();
    },
    micProfiles() {
      return store.getMicProfileFiles() || [];
    },
    activeMic() {
      return this.device.mic_profile_name;
    },
    profiles() {
      return store.getProfileFiles() || [];
    },
  },

  methods: {
    send(command) {
      return websocket.send_command(store.getActiveSerial(), command);
    },
  },
};
</script>

<style scoped>
.quick-profiles {
  display: flex;
  gap: 8px;
}

.quick-profiles .dd {
  max-width: 190px;
}
</style>
