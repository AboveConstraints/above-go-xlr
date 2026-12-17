<script>
import Toggle from "@/components/design/Toggle.vue";

export default {
  emits: ['change'],
  name: "BooleanSetting",
  components: {Toggle},

  props: {
    label: {type: String, required: true},
    description: {type: String, required: true},
    enabled: {type: Boolean, required: true},
  },
}
</script>

<template>
  <div class="setting" @click.self="$emit('change', !enabled)">
    <span class="label" @click="$emit('change', !enabled)">{{ label }}</span>
    <Toggle :model-value="enabled" :aria-label="label" :aria-description="description"
            @update:model-value="v => $emit('change', v)"/>
  </div>
</template>

<style scoped>
@import "./setting-row.css";

.setting {
  cursor: pointer;
}
</style>
