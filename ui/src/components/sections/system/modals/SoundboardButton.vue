<template>
  <div>
    <BigButton id="soundboard" ref="sb_button" :title="$t('message.system.soundboard.title')" @click="openModal">
      <font-awesome-icon icon="fa-solid fa-music"/>
    </BigButton>
    <AccessibleModal width="660px" ref="modal" id="soundboard" :show_footer="false">
      <template v-slot:title>{{ $t('message.system.soundboard.title') }}</template>
      <div class="soundboard">
        <div v-if="pads.length === 0" class="empty">
          {{ $t('message.system.soundboard.empty') }}
        </div>
        <template v-else>
          <div class="toolbar">
            <span class="status" :class="{ live: anyPlaying }">
              <span class="status-dot"></span>
              {{ anyPlaying
                ? $t('message.system.soundboard.playing', { count: playing.length })
                : $t('message.system.soundboard.idle') }}
            </span>
            <button class="stop" :disabled="!anyPlaying" @click="stopAll">
              <font-awesome-icon icon="fa-solid fa-stop"/>
              {{ $t('message.system.soundboard.stopAll') }}
            </button>
          </div>
          <div class="grid">
            <button v-for="name in pads" :key="name" class="pad" :class="{ playing: isPlaying(name) }"
                    :title="name" :aria-pressed="isPlaying(name)" @click="play(name)">
              <font-awesome-icon class="pad-icon" :icon="isPlaying(name) ? 'fa-solid fa-wave-square' : 'fa-solid fa-play'"/>
              <span class="pad-name">{{ displayName(name) }}</span>
            </button>
          </div>
        </template>
      </div>
    </AccessibleModal>
  </div>
</template>

<script>
import BigButton from "@/components/buttons/BigButton.vue";
import AccessibleModal from "@/components/design/modal/AccessibleModal.vue";
import {FontAwesomeIcon} from "@fortawesome/vue-fontawesome";
import {store} from "@/store";
import {websocket} from "@/util/sockets";

export default {
  name: "SoundboardButton",
  components: {FontAwesomeIcon, AccessibleModal, BigButton},

  computed: {
    pads() {
      let samples = store.getSampleFiles();
      return samples ? Object.keys(samples) : [];
    },

    // Reported by the daemon (empty on older daemons without soundboard status)
    playing() {
      return store.getActiveDevice()?.soundboard_playing || [];
    },

    anyPlaying() {
      return this.playing.length > 0;
    },
  },

  methods: {
    openModal() {
      this.$refs.modal.openModal(undefined, this.$refs.sb_button);
    },

    isPlaying(name) {
      return this.playing.includes(name);
    },

    play(name) {
      websocket.send_command(store.getActiveSerial(), {"SoundboardPlay": name});
    },

    stopAll() {
      websocket.send_command(store.getActiveSerial(), "SoundboardStop");
    },

    displayName(name) {
      return name.replace(/\.[^/.]+$/, "");
    }
  }
}
</script>

<style scoped>
.soundboard {
  padding: 12px;
}

.empty {
  color: var(--ag-text-dim);
  text-align: center;
  padding: 24px 12px;
  font-size: var(--ag-fs-md);
}

.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 12px;
}

.status {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
}

.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--ag-divider);
}

.status.live {
  color: var(--ag-text);
}

.status.live .status-dot {
  background: var(--ag-accent);
  box-shadow: 0 0 8px var(--ag-accent-glow);
}

.stop {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 12px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius);
  background: var(--ag-surface);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  cursor: pointer;
  transition: border-color var(--ag-speed) ease, background-color var(--ag-speed) ease;
}

.stop:hover:not(:disabled) {
  border-color: var(--ag-accent);
  background: var(--ag-accent-dim);
}

.stop:disabled {
  opacity: 0.4;
  cursor: default;
}

.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
  gap: 8px;
}

.pad {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  padding: 14px 12px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius);
  background-color: var(--ag-surface);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  cursor: pointer;
  transition: border-color var(--ag-speed) ease, background-color var(--ag-speed) ease;
}

.pad:hover {
  border-color: var(--ag-accent-dim);
  background-color: var(--ag-surface-2);
}

.pad.playing {
  border-color: var(--ag-accent);
  background-color: color-mix(in srgb, var(--ag-accent) 18%, var(--ag-surface));
}

.pad-icon {
  flex-shrink: 0;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
}

.pad.playing .pad-icon {
  color: var(--ag-accent-hover);
}

.pad-name {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.pad:active {
  transform: translateY(1px);
}
</style>
