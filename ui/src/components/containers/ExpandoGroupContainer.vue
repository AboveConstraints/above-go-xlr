<script>
import ExpandoBox from "@/components/design/ExpandoBox.vue";
import GroupContainer from "@/components/containers/GroupContainer.vue";
import Segmented from "@/components/design/Segmented.vue";

export default {
  name: "ExpandoGroupContainer",
  components: { GroupContainer, ExpandoBox, Segmented },
  emits: ['expando-clicked'],
  props: {
    title: String,
    expanded: Boolean,
    // 'expand'  → chevron button on the side (default, used by Mixer outputs)
    // 'toggle'  → Simple / Advanced pill in the card header (used by mic sections)
    variant: { type: String, default: 'expand' },
    // Above: the Mic tab has one Simple/Advanced switch for all its cards
    showToggle: { type: Boolean, default: true },
  }
}
</script>

<template>
  <!-- ── Toggle variant: Simple / Advanced segmented pill in the header ── -->
  <div v-if="variant === 'toggle'" class="toggle-card">
    <div class="toggle-header">
      <span class="toggle-title">
        {{ title }}
      </span>

      <div class="toggle-right"><slot name="right"></slot></div>

      <Segmented v-if="showToggle" :options="[{ id: false, label: $t('message.common.simple') }, { id: true, label: $t('message.common.advanced') }]"
                 :model-value="expanded" :label="`${title} mode`"
                 @update:model-value="$emit('expando-clicked')"/>
    </div>

    <div class="toggle-body">
      <slot></slot>
    </div>
  </div>

  <!-- ── Expand variant: chevron on the right (Mixer outputs etc.) ── -->
  <div v-else class="expando">
    <GroupContainer :title="title">
      <template #right><slot name="right"></slot></template>
      <slot></slot>
    </GroupContainer>
    <ExpandoBox @expando-clicked="$emit('expando-clicked')" :expanded="expanded"/>
  </div>
</template>

<style scoped>
/* ── Toggle card ── */
.toggle-card {
  display: flex;
  flex-direction: column;
  background: linear-gradient(170deg, var(--ag-surface) 0%, var(--ag-surface-2) 100%);
  border: 1px solid var(--ag-divider);
  border-radius: 12px;
  overflow: hidden;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.35),
              inset 0 1px 0 rgba(255, 255, 255, 0.03);
}

.toggle-header {
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: 44px;
  box-sizing: border-box;
  padding: 9px 14px;
  background: rgba(14, 16, 21, 0.5);
  border-bottom: 1px solid var(--ag-divider);
}

.toggle-title {
  font-size: var(--ag-fs-sm);
  font-weight: 700;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  color: var(--ag-text-dim);
  flex: 1;
}

.toggle-title-accent {
  color: var(--ag-accent);
  margin-right: 6px;
  font-size: var(--ag-fs-sm);
  opacity: 0.8;
}

.toggle-right {
  display: flex;
  align-items: center;
}

.toggle-body {
  display: flex;
  flex-direction: row;
  gap: 8px;
  padding: 18px 20px;
  align-self: center;
  width: fit-content;
}

/* ── Expand variant ── */
.expando {
  display: flex;
  flex-direction: row;
}
</style>
