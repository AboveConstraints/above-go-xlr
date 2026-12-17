<template>
  <div v-if="device" class="save-status" :class="state" role="status" aria-live="polite">
    <template v-if="state === 'saved'">
      <font-awesome-icon icon="fa-solid fa-check"/>
      <span>{{ $t('message.saveStatus.saved') }}</span>
    </template>
    <template v-else-if="state === 'waiting'">
      <font-awesome-icon icon="fa-solid fa-layer-group"/>
      <span>{{ $t('message.saveStatus.waiting') }}</span>
    </template>
    <template v-else-if="state === 'saving'">
      <span class="spinner" aria-hidden="true"></span>
      <span>{{ $t('message.saveStatus.saving') }}</span>
    </template>
    <template v-else>
      <span class="dot" aria-hidden="true"></span>
      <span>{{ $t('message.saveStatus.unsaved') }}</span>
      <button class="save" @click="save">{{ $t('message.saveStatus.save') }}</button>
    </template>
  </div>
</template>

<script>
import {store} from "@/store";
import {websocket} from "@/util/sockets";

// Shows whether the current profile is saved. With autosave (the default) the
// daemon saves a couple of seconds after the last change.
export default {
  name: "SaveStatus",

  computed: {
    device() {
      return store.getActiveDevice();
    },
    state() {
      if (!this.device.profile_dirty) return "saved";
      if (!this.device.autosave) return "unsaved";
      // Autosave holds off while the second fader layer is on the device
      return this.device.fader_layer_active ? "waiting" : "saving";
    },
  },

  methods: {
    save() {
      const serial = store.getActiveSerial();
      websocket.send_command(serial, {"SaveProfile": []});
      websocket.send_command(serial, {"SaveMicProfile": []});
    },
  },
};
</script>

<style scoped>
.save-status {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  height: 30px;
  padding: 0 12px;
  border: 1px solid var(--ag-divider);
  border-radius: 999px;
  background: color-mix(in srgb, var(--ag-surface) 85%, transparent);
  backdrop-filter: blur(8px);
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  transition: all var(--ag-speed) ease;
}

.save-status.saved {
  opacity: 0.7;
}

.save-status.saved:hover {
  opacity: 1;
}

.save-status.unsaved {
  border-color: color-mix(in srgb, var(--ag-accent) 60%, transparent);
  color: var(--ag-text);
  padding-right: 4px;
}

.dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--ag-accent);
  box-shadow: 0 0 6px var(--ag-accent-glow);
}

.spinner {
  width: 10px;
  height: 10px;
  border: 2px solid var(--ag-divider);
  border-top-color: var(--ag-accent);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

.save {
  height: 22px;
  padding: 0 10px;
  border: none;
  border-radius: 999px;
  background: var(--ag-accent);
  color: #fff;
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 700;
  cursor: pointer;
}

.save:hover {
  background: var(--ag-accent-hover);
}

@keyframes spin {
  to { transform: rotate(360deg); }
}
</style>
