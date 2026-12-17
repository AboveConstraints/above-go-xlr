<template>
  <div class="assignment">
    <div style="flex-grow: 1">
      <div role="radio" class="button" @click="setMixMonitor" :class="{ highlight: isMixMonitored() }"
           :aria-label="`Monitor ${display}`" :aria-description="`Listen to ${display} in Headphones`"
           :aria-checked="isMixMonitored()">
        <div class="icon" :class="{ faded: !isMixMonitored() }">
          <font-awesome-icon icon="fa-solid fa-headphones"/>
        </div>
        <div class="text">{{ display }}</div>
      </div>
    </div>
    <div role="radiogroup">
      <div class="box">
        <div>
          <label :for="getRadioId('A')" class="label MixA"
                 :class="{ selected: isDeviceMix('A') }">{{ $t('message.mixer.channelA') }}</label>
          <input class="screenreader-only" type="radio" :id="getRadioId('A')" @change="setDeviceMix"
                 :checked="isDeviceMix('A')" :name="name" value="A" :aria-label="$t('message.mixer.channelA')"/>
        </div>
        <div>
          <label :for="getRadioId('B')" class="label MixB"
                 :class="{ selected: isDeviceMix('B') }">{{ $t('message.mixer.channelB') }}</label>
          <input class="screenreader-only" type="radio" :id="getRadioId('B')" @change="setDeviceMix"
                 :checked="isDeviceMix('B')" :name="name" value="B" :aria-label="$t('message.mixer.channelB')"/>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import {store} from "@/store";
import {websocket} from "@/util/sockets";

export default {
  name: "AssignmentEntry",
  props: {
    display: String,
    name: String,
  },

  methods: {
    isMixMonitored() {
      return store.getActiveDevice().levels.output_monitor === this.name;
    },

    setMixMonitor() {
      let command = {
        "SetMonitorMix": this.name
      };
      websocket.send_command(store.getActiveSerial(), command);
    },

    getRadioId(type) {
      return type + this.name;
    },

    setDeviceMix(e) {
      let command = {
        "SetSubMixOutputMix": [this.name, e.target.value]
      };
      websocket.send_command(store.getActiveSerial(), command);
    },

    isDeviceMix(mix) {
      return this.getOutputMix(this.name) === mix;
    },
    getOutputMix() {
      return store.getActiveDevice().levels.submix.outputs[this.name];
    },
  }
}
</script>

<style scoped>
.assignment {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: 6px;
  width: 100%;
}

.button {
  display: flex;
  flex-direction: row;
  align-items: center;
  padding: 0 10px;
  min-width: 150px;
  height: 30px;
  box-sizing: border-box;
  border: 1px solid transparent;
  border-radius: var(--ag-radius);
  background-color: var(--ag-surface-2);
  color: var(--ag-text-dim);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  white-space: nowrap;
  cursor: pointer;
  transition: border-color var(--ag-speed) ease, color var(--ag-speed) ease;
}

.button:hover {
  color: var(--ag-text);
}

.button.highlight {
  border-color: var(--ag-accent);
  color: var(--ag-text);
}

.button .icon {
  font-size: var(--ag-fs-md);
}

.button .icon.faded {
  opacity: 0.5;
}

.button .text {
  flex-grow: 1;
  padding: 0 10px;
  text-align: center;
}

/* A / B picker: same look as the shared Segmented control, coloured per mix */
.box {
  display: flex;
  flex-direction: row;
  gap: 2px;
  padding: 3px;
  background-color: var(--ag-bg);
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius);
}

.label {
  display: block;
  padding: 3px 12px;
  border-radius: var(--ag-radius-sm);
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  cursor: pointer;
  transition: background-color var(--ag-speed) ease, color var(--ag-speed) ease;
}

.label:not(.selected):hover {
  color: var(--ag-text);
}

.selected {
  color: #fff;
}

.selected.MixA {
  background-color: var(--ag-mix-a);
}

.selected.MixB {
  background-color: var(--ag-mix-b);
  color: var(--ag-bg);
}
</style>
