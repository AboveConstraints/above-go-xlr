<template>
  <div>
    <BigButton id="help" :title="$t('message.system.help')" @button-clicked="openHelp">
      <font-awesome-icon icon="fa-solid fa-circle-question"/>
    </BigButton>
  </div>
</template>

<script>
import BigButton from "@/components/buttons/BigButton.vue";

// Above community Discord
const HELP_URL = "https://discord.gg/fFmB6MpkQh";

export default {
  name: "HelpButton",
  components: {BigButton},

  methods: {
    openHelp() {
      window.open(HELP_URL, "_blank", "noopener");
    }
  }
}
</script>
