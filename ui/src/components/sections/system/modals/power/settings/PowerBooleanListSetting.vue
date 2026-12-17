<script>
import Dropdown from "@/components/design/Dropdown.vue";

export default {
  components: {Dropdown},
  emits: ['check-change', 'select-change'],

  name: "PowerBooleanListSetting",
  props: {
    label: {type: String, required: true},
    description: {type: String, required: true},
    enabled: {type: Boolean, required: true},
    options: {type: Array, required: true},
    value: {required: true},
  },

  data() {
    return {
      checked: false,
      selected: undefined,
    }
  },

  methods: {
    selectedValue() {
      return this.selected;
    },

    onCheckChange() {
      this.checked = !this.checked;
      this.$emit('check-change', !this.enabled);
    },

    onSelectChange(value) {
      this.selected = value;
      this.$emit('select-change', value);
    },
  },

  mounted() {
    this.checked = this.enabled;
    this.selected = this.value;
  },

  watch: {
    enabled(newValue) {
      this.checked = newValue;
    },

    value(newValue) {
      if (newValue !== undefined) {
        this.selected = newValue;
      }
    }
  }
}
</script>

<template>
  <div class="setting">
    <div class="input" @click="onCheckChange" role="checkbox" :aria-valuenow="checked" :aria-label="label"
         :aria-description="description" :aria-checked="checked" @keydown.space="onCheckChange"
         tabindex="0">
      <font-awesome-icon v-if="checked" icon="fa-solid fa-square-check"/>
      <font-awesome-icon v-else icon="fa-solid fa-square"/>
    </div>
    <div class="label" @click="onCheckChange">{{ label }}</div>

    <div class="input">
      <Dropdown :model-value="selected" :aria-label="label" @change="onSelectChange"
                :options="options.map(o => ({ id: o.key, label: o.value }))"/>
    </div>
  </div>
</template>

<style scoped>
.setting {
  cursor: pointer;
  display: flex;
  gap: 5px;
  height: 18px;
  padding: 5px;
  color: var(--ag-text-dim);
}

.setting:focus-within {
  color: var(--ag-text);
}

.setting:hover {
  cursor: pointer;
  color: var(--ag-text);
}

.label {
  margin: auto;
  width: 100%;
}

.input {
  max-width: fit-content;
  font-size: 16px;
  margin: auto;
}

.input .dd {
  min-width: 170px;
}
</style>