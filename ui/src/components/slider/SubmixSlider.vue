<template>
  <div class="sliderBox" role="group" :aria-label="title">
    <Label v-bind:title="title" :text-colour="getLabelColour()" role="heading" aria-level="3"/>

    <div class="ranges">
      <Range id="A" :current-field-value=fieldAValue :min-value="getSliderMinValue()" :max-value="getSliderMaxValue()"
             :store-path="storePath" @value-updated="sliderValueUpdated" @mouse-down="setMouseDown"
             @mouse-up="setMouseUp" :height=115 :transform=-70 :title="getTitle('A')"
             :colour="getColour('A')" :reported-value="getTextValue('A')"/>

      <Range id="B" :current-field-value=fieldBValue :min-value="getSliderMinValue()" :max-value="getSliderMaxValue()"
             :store-path="storePath" @value-updated="sliderValueUpdated" @mouse-down="setMouseDown"
             @mouse-up="setMouseUp" :height=115 :transform=-70 :title="getTitle('B')"
             :colour="getColour('B')" :reported-value="getTextValue('B')"/>
    </div>

    <button type="button" class="link" :class="{ linked: submixLinked, dimmed }" @click="toggleSubmixLinked"
            role="checkbox" :aria-label="`Link ${title} Channels`" :aria-checked="submixLinked"
            :title="`Link ${title} Channels`">
      <font-awesome-icon :icon="submixLinked ? 'fa-solid fa-link' : 'fa-solid fa-link-slash'"/>
    </button>
    <div class="inputs">
      <Input id="A" :current-text-value="textAValue" :min-value="minimumTextValue" :max-value="maximumTextValue"
             :textSuffix="textSuffix"
             :override-value="displayValue()" :editable="isEditable()" @value-updated="inputValueUpdated"
             style="width: 52px;" :colour="getColour('A')" :title="getTitle('A')"
      />

      <Input id="B" :current-text-value="textBValue" :min-value="minimumTextValue" :max-value="maximumTextValue"
             :textSuffix="textSuffix"
             :override-value="displayValue()" :editable="isEditable()" @value-updated="inputValueUpdated"
             :colour="getColour('B')" style="width: 52px" :title="getTitle('B')"/>

    </div>
  </div>
</template>

<script>
import Input from "@/components/slider/components/Input.vue";
import Range from "@/components/slider/components/Range.vue";
import Label from "@/components/slider/components/Label.vue";

export default {
  name: "SubmixSlider",
  components: {Input, Range, Label},

  data() {
    return {
      fieldAValue: 0,
      fieldBValue: 0,

      textAValue: 0,
      textBValue: 0,

      lastValue: 0,
      rangeSelected: undefined,
      timer: undefined,
    }
  },

  props: {
    id: {type: Number, default: -1},
    storePath: {type: String, required: true},

    title: {type: String, default: ""},

    sliderMinValue: Number,
    sliderMaxValue: Number,
    sliderAValue: Number,
    sliderBValue: Number,

    submixLinked: Boolean,

    textMinValue: Number,
    textMaxValue: Number,
    textSuffix: String,

    dimmed: {type: Boolean, required: false, default: false},

    valueMap: Array,
  },

  methods: {
    getTitle(id) {
      return this.title + " '" + id + "'";
    },

    getColour(id) {
      // Mix colours come from the theme; dimmed = channel not routed to the monitored mix
      const colour = (id === 'A') ? "var(--ag-mix-a)" : "var(--ag-mix-b)";
      return (this.dimmed) ? `color-mix(in srgb, ${colour} 45%, var(--ag-surface))` : colour;
    },

    getLabelColour() {
      return (this.dimmed) ? "var(--ag-text-dim)" : "var(--ag-text)";
    },

    getTextValue(id) {
      if (id === 'A') {
        return this.textAValue + "" + this.textSuffix;
      }
      return this.textBValue + "" + this.textSuffix;
    },

    sliderValueUpdated(newValue, id) {
      if (id === "A") {
        this.fieldAValue = parseInt(newValue);
      } else {
        this.fieldBValue = parseInt(newValue);
      }

      this.calculateTextValue(id);
    },

    inputValueUpdated(newValue, id) {
      // Webkit / Blink are interesting in that they wont prevent a user from entering an invalid
      // number, so we use this code to force any entry into our boundries.

      if (newValue > this.textMaxValue) {
        this.setCurrentTextValue(id, this.textMaxValue);
      } else if (newValue < this.textMinValue) {
        this.setCurrentTextValue(id, this.textMinValue);
      } else {
        this.setCurrentTextValue(id, newValue);
      }
      this.calculateFieldValue(id);
    },

    setCurrentTextValue(id, value) {
      if (id === 'A') {
        this.textAValue = value;
      } else {
        this.textBValue = value;
      }
    },

    calculateTextValue(id) {
      let maxTextValue = this.maximumTextValue;
      let minTextValue = this.minimumTextValue;

      if (minTextValue === undefined) {
        minTextValue = this.sliderMinValue;
      }

      if (maxTextValue === undefined) {
        maxTextValue = this.sliderMaxValue;
      }

      // Get the distances between the slider, and text numbers..
      let sliderDistance = this.sliderMaxValue - this.sliderMinValue;
      let textDistance = maxTextValue - minTextValue;

      // Get the position of the slider in the range..
      let current = (id === "A") ? parseInt(this.fieldAValue) : parseInt(this.fieldBValue);
      let position = this.getPosition(current, this.sliderMinValue, this.sliderMaxValue);

      // With the position known, we should be able to calculate the 'position' on the text range..
      let input = Math.round((position / sliderDistance) * textDistance);

      // Now set it..
      let value = minTextValue + input;

      if (id === "A") {
        this.textAValue = value;
      } else {
        this.textBValue = value;
      }
    },

    calculateFieldValue(id) {
      let maxTextValue = this.maximumTextValue;
      let minTextValue = this.minimumTextValue;

      if (minTextValue === undefined) {
        minTextValue = this.sliderMinValue;
      }

      if (maxTextValue === undefined) {
        maxTextValue = this.sliderMaxValue;
      }

      // Same as above, although this can probably be abstracted..
      let sliderDistance = this.sliderMaxValue - this.sliderMinValue;
      let textDistance = maxTextValue - minTextValue;

      let value = (id === 'A') ? parseInt(this.textAValue) : parseInt(this.textBValue);
      let position = this.getPosition(value, minTextValue, maxTextValue);

      // With the position known, we should be able to calculate the 'position' on the text range..
      let input = Math.round((position / textDistance) * sliderDistance);

      if (id === 'A') {
        this.fieldAValue = this.sliderMinValue + input;
        this.$emit('value-changed', this.id, this.fieldAValue, id);
      } else {
        this.fieldBValue = this.sliderMinValue + input;
        this.$emit('value-changed', this.id, this.fieldBValue, id);
      }
    },

    getPosition(find, start, end) {
      // This really shouldn't exist, but I could find a way to get the position of a value between two numbers
      // without some quick iteration..
      for (let i = start, position = 0; i <= end; i++, position++) {
        if (i === find) {
          return position;
        }
      }
    },

    getSliderMinValue() {
      if (this.valueMap === undefined) {
        return this.sliderMinValue;
      }
      return 0;
    },

    getSliderMaxValue() {
      if (this.valueMap === undefined) {
        return this.sliderMaxValue;
      }
      return this.valueMap.length - 1;
    },

    isEditable() {
      return this.valueMap === undefined;
    },

    displayValue() {
      if (this.valueMap === undefined) {
        return undefined;
      }
      return this.valueMap[this.fieldValue];
    },

    setMouseDown(id) {
      let self = this;
      this.lastValue = (id === 'A') ? this.fieldAValue : this.fieldBValue;
      this.rangeSelected = id;

      this.timer = setInterval(() => {
        let value = (self.rangeSelected === 'A') ? self.fieldAValue : self.fieldBValue;
        if (self.lastValue !== value) {
          this.$emit('value-changed', self.id, value, self.rangeSelected, false);
          self.lastValue = value;
        }
      }, 5);
    },

    setMouseUp() {
      clearInterval(this.timer);

      // Emit the latest value..
      let value = (this.rangeSelected === 'A') ? this.fieldAValue : this.fieldBValue;
      this.$emit('value-changed', this.id, value, this.rangeSelected, true);
    },

    toggleSubmixLinked() {
      this.$emit('submix-linked', this.id, !this.submixLinked);
    },

    setSubmixLinked(e) {
      this.$emit('submix-linked', this.id, e.target.checked);
    },
  },

  computed: {
    minimumTextValue: function () {
      if (this.textMinValue === undefined) {
        return this.sliderMinValue;
      }
      return this.textMinValue;
    },

    maximumTextValue: function () {
      if (this.textMaxValue === undefined) {
        return this.sliderMaxValue;
      }
      return this.textMaxValue;
    },
  },

  mounted() {
    this.fieldAValue = this.sliderAValue;
    this.fieldBValue = this.sliderBValue;
    this.calculateTextValue("A");
    this.calculateTextValue("B");
  },

  watch: {
    sliderAValue: function () {
      this.fieldAValue = this.sliderAValue;
      this.calculateTextValue("A");
    },
    sliderBValue: function () {
      this.fieldBValue = this.sliderBValue;
      this.calculateTextValue("B");
    }
  }

}
</script>

<style scoped>
/* Same card look as Slider.vue */
.sliderBox {
  display: flex;
  flex-direction: column;
  align-items: center;
  min-width: 104px;
  padding: 12px 8px 14px;
  background: var(--ag-surface-2);
  border: 1px solid var(--ag-divider);
  border-radius: 8px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.3),
              inset 0 1px 0 rgba(255, 255, 255, 0.03);
  box-sizing: border-box;
}

.ranges {
  display: flex;
  flex-direction: row;
  justify-content: center;
}

/* Each rotated Range sits in a ~90px wrapper around a 6px track: overlap the
   wrappers so the two tracks end up ~30px apart, centred under the title. */
.ranges > * {
  margin: 0 -30px;
}

.link {
  margin-top: 8px;
  width: 28px;
  height: 22px;
  padding: 0;
  border: none;
  border-radius: var(--ag-radius-sm);
  background: transparent;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-md);
  cursor: pointer;
  transition: color var(--ag-speed) ease, background-color var(--ag-speed) ease;
}

.link:hover {
  background: var(--ag-surface);
  color: var(--ag-text);
}

.link.linked {
  color: var(--ag-text);
}

.link.dimmed {
  opacity: 0.5;
}

.link:focus-visible {
  outline: 2px solid var(--ag-accent-hover);
  outline-offset: 1px;
}

.inputs {
  display: flex;
  flex-direction: row;
  gap: 4px;
  margin-top: 6px;
}
</style>
