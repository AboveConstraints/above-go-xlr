<template>
  <div>
    <BigButton id="soundboard" ref="sb_button" :title="$t('message.system.soundboard.title')" @click="openModal">
      <font-awesome-icon icon="fa-solid fa-music"/>
    </BigButton>

    <AccessibleModal width="860px" ref="modal" id="soundboard" :show_footer="false">
      <template v-slot:title>{{ $t('message.system.soundboard.title') }}</template>

      <div class="soundboard" @dragenter.prevent="onDragEnter" @dragover.prevent @dragleave="onDragLeave"
           @drop.prevent="onDrop">
        <!-- Toolbar -->
        <div class="toolbar">
          <label class="search">
            <font-awesome-icon icon="fa-solid fa-magnifying-glass"/>
            <input v-model="query" type="search" :placeholder="$t('message.system.soundboard.search')"
                   :aria-label="$t('message.system.soundboard.search')"/>
          </label>

          <span class="status" :class="{ live: anyPlaying }">
            <span class="status-dot"></span>
            {{ anyPlaying
              ? $t('message.system.soundboard.playing', { count: playing.length })
              : $t('message.system.soundboard.idle') }}
          </span>

          <div class="actions">
            <button class="tool" :disabled="!anyPlaying" @click="stopAll">
              <font-awesome-icon icon="fa-solid fa-stop"/> {{ $t('message.system.soundboard.stopAll') }}
            </button>
            <button class="tool" @click="$refs.file.click()">
              <font-awesome-icon icon="fa-solid fa-plus"/> {{ $t('message.system.soundboard.add') }}
            </button>
            <button class="tool" :class="{ on: editing }" :aria-pressed="editing" @click="toggleEditing">
              <font-awesome-icon icon="fa-solid fa-pen"/>
              {{ editing ? $t('message.system.soundboard.done') : $t('message.system.soundboard.edit') }}
            </button>
          </div>
          <input ref="file" type="file" multiple accept=".wav,.mp3,.ogg,.flac,audio/*" hidden @change="onPick"/>
        </div>

        <p v-if="uploadMessage" class="notice" :class="{ error: uploadError }">{{ uploadMessage }}</p>

        <div v-if="pads.length === 0" class="empty">
          {{ $t('message.system.soundboard.empty') }}
        </div>

        <!-- Pads -->
        <div v-else class="grid">
          <button v-for="pad in shownPads" :key="pad.file" class="pad"
                  :class="{ playing: isPlaying(pad.file), hidden: pad.hidden, selected: editing && selected === pad.file,
                            dragover: dragOver === pad.file }"
                  :style="{ '--pc': padColour(pad) }" :title="pad.file" :aria-pressed="isPlaying(pad.file)"
                  :draggable="editing" @dragstart="e => onPadDragStart(e, pad)" @dragover.prevent="dragOver = pad.file"
                  @drop.stop.prevent="onPadDrop(pad)" @dragend="dragOver = null"
                  @click="editing ? select(pad.file) : play(pad.file)">
            <span class="pad-icon">
              <template v-if="padIcon(pad)">{{ padIcon(pad) }}</template>
              <font-awesome-icon v-else icon="fa-solid fa-music"/>
            </span>
            <span class="pad-name">{{ padLabel(pad) }}</span>
            <span v-if="pad.volume < 100" class="pad-volume">{{ pad.volume }}%</span>
            <span v-if="pad.hidden" class="pad-hidden"><font-awesome-icon icon="fa-solid fa-eye-slash"/></span>
            <span v-if="isPlaying(pad.file)" class="pad-wave" aria-hidden="true"><i></i><i></i><i></i></span>
          </button>

          <button v-if="!query" class="pad add" @click="$refs.file.click()">
            <span class="pad-icon"><font-awesome-icon icon="fa-solid fa-plus"/></span>
            <span class="pad-name">{{ $t('message.system.soundboard.add') }}</span>
          </button>
        </div>

        <!-- Editor -->
        <div v-if="editing && selectedPad" class="editor">
          <div class="editor-row">
            <label class="field grow">
              <span>{{ $t('message.system.soundboard.name') }}</span>
              <input :value="padLabel(selectedPad)" maxlength="40" @input="e => update({ label: e.target.value || null })"/>
            </label>
            <label class="field icon-field">
              <span>{{ $t('message.system.soundboard.icon') }}</span>
              <input :value="selectedPad.icon ?? defaultIcon(selectedPad.file)" maxlength="4"
                     @input="e => update({ icon: e.target.value || null })"/>
            </label>
          </div>

          <div class="emoji-row" role="group" :aria-label="$t('message.system.soundboard.icon')">
            <button v-for="emoji in emojis" :key="emoji" class="emoji" @click="update({ icon: emoji })">{{ emoji }}</button>
          </div>

          <div class="swatches" role="group" :aria-label="$t('message.system.soundboard.colour')">
            <button v-for="colour in palette" :key="colour" class="swatch"
                    :class="{ on: (selectedPad.colour ?? defaultColour(selectedPad.file)) === colour }"
                    :style="{ background: '#' + colour }" :aria-label="'#' + colour"
                    @click="update({ colour })"></button>
          </div>

          <div class="editor-row">
            <RangeRow class="grow" :label="$t('message.system.soundboard.volume')" suffix="%" :min="0" :max="100"
                      :model-value="selectedPad.volume" @update:model-value="v => update({ volume: v })"/>
            <button class="tool" @click="play(selectedPad.file)">
              <font-awesome-icon icon="fa-solid fa-play"/> {{ $t('message.system.soundboard.test') }}
            </button>
          </div>

          <div class="editor-row foot">
            <div class="move">
              <button class="tool" :aria-label="$t('message.system.soundboard.moveLeft')" @click="move(-1)">
                <font-awesome-icon icon="fa-solid fa-arrow-left"/>
              </button>
              <button class="tool" :aria-label="$t('message.system.soundboard.moveRight')" @click="move(1)">
                <font-awesome-icon icon="fa-solid fa-arrow-right"/>
              </button>
            </div>
            <label class="hide">
              <Toggle :model-value="selectedPad.hidden" @update:model-value="v => update({ hidden: v })"
                      :aria-label="$t('message.system.soundboard.hide')"/>
              {{ $t('message.system.soundboard.hide') }}
            </label>
            <button class="tool danger" :class="{ confirm: confirmDelete }" @click="remove">
              <font-awesome-icon icon="fa-solid fa-trash"/>
              {{ confirmDelete ? $t('message.system.soundboard.deleteConfirm') : $t('message.system.soundboard.delete') }}
            </button>
          </div>
        </div>
        <p v-else-if="editing" class="hint">{{ $t('message.system.soundboard.editHint') }}</p>

        <div v-if="dropping" class="drop">
          <font-awesome-icon icon="fa-solid fa-plus"/>
          {{ $t('message.system.soundboard.drop') }}
        </div>
      </div>
    </AccessibleModal>
  </div>
</template>

<script>
import BigButton from "@/components/buttons/BigButton.vue";
import AccessibleModal from "@/components/design/modal/AccessibleModal.vue";
import RangeRow from "@/components/design/RangeRow.vue";
import Toggle from "@/components/design/Toggle.vue";
import {store} from "@/store";
import {getBaseHTTPAddress, websocket} from "@/util/sockets";

const AUDIO = /\.(wav|mp3|ogg|flac)$/i;

// Icons for the bundled sounds
const DEFAULT_ICONS = {
  "Airhorn": "📯", "Rimshot": "🥁", "Sad Trombone": "🎺", "Applause": "👏", "Drumroll": "🥁",
  "Ding": "🔔", "Buzzer": "❌", "Boom": "💥", "Record Scratch": "💿", "Ta-Da": "🎉",
  "Countdown": "⏱️", "Laser": "⚡", "Crickets": "🦗", "Bonk": "🔨", "Whoosh": "💨",
};

const PALETTE = ["E5484D", "F76B15", "FFC53D", "46A758", "12A594", "0090FF", "3E63DD", "8E4EC6", "D6409F", "8B8D98"];

export default {
  name: "SoundboardButton",
  components: {AccessibleModal, BigButton, RangeRow, Toggle},

  data() {
    return {
      query: "",
      editing: false,
      selected: null,
      confirmDelete: false,
      dragFile: null,
      dragOver: null,
      dropping: false,
      dropDepth: 0,
      uploadMessage: "",
      uploadError: false,
      saveTimer: null,
      local: null,    // pending edits, shown before the daemon echoes them back
      emojis: ["🎵", "🔊", "😂", "🤣", "😱", "🔥", "💀", "👀", "🎉", "👏", "💥", "🚨", "❤️", "⭐", "🤖", "🐐"],
      palette: PALETTE,
    };
  },

  computed: {
    files() {
      const samples = store.getSampleFiles();
      return samples ? Object.keys(samples).filter(f => AUDIO.test(f)) : [];
    },

    settings() {
      return this.local ?? store.getActiveDevice()?.soundboard ?? {pads: []};
    },

    // Saved order first, then any other sound files (bundled sounds before the rest)
    pads() {
      const files = new Set(this.files);
      const known = this.settings.pads.filter(p => files.has(p.file));
      const seen = new Set(known.map(p => p.file));
      const rest = this.files.filter(f => !seen.has(f))
        .sort((a, b) => Number(!a.startsWith("Soundboard")) - Number(!b.startsWith("Soundboard")) || a.localeCompare(b))
        .map(file => ({file, label: null, icon: null, colour: null, volume: 100, hidden: false}));
      return [...known, ...rest];
    },

    shownPads() {
      const q = this.query.trim().toLowerCase();
      return this.pads.filter(p => (this.editing || !p.hidden) && (!q || this.padLabel(p).toLowerCase().includes(q)));
    },

    selectedPad() {
      return this.pads.find(p => p.file === this.selected);
    },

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

    send(command) {
      return websocket.send_command(store.getActiveSerial(), command);
    },

    isPlaying(name) {
      return this.playing.includes(name);
    },

    play(name) {
      this.send({"SoundboardPlay": name});
    },

    stopAll() {
      this.send("SoundboardStop");
    },

    baseName(file) {
      return file.split(/[\\/]/).pop().replace(/\.[^/.]+$/, "");
    },

    padLabel(pad) {
      return pad.label || this.baseName(pad.file);
    },

    defaultIcon(file) {
      return /^Soundboard[\\/]/.test(file) ? DEFAULT_ICONS[this.baseName(file)] ?? null : null;
    },

    padIcon(pad) {
      return pad.icon ?? this.defaultIcon(pad.file);
    },

    defaultColour(file) {
      let hash = 0;
      for (const c of file) hash = (hash * 31 + c.charCodeAt(0)) >>> 0;
      return PALETTE[hash % PALETTE.length];
    },

    padColour(pad) {
      return '#' + (pad.colour ?? this.defaultColour(pad.file));
    },

    toggleEditing() {
      this.editing = !this.editing;
      this.confirmDelete = false;
      if (!this.editing) this.selected = null;
    },

    select(file) {
      this.selected = file;
      this.confirmDelete = false;
    },

    // ---- saving: the full ordered list is stored, debounced
    save(pads) {
      this.local = {pads};
      clearTimeout(this.saveTimer);
      this.saveTimer = setTimeout(() => {
        this.send({"SetSoundboard": this.local}).finally(() => {
          // Let the daemon's copy take over once it has caught up
          setTimeout(() => { this.local = null; }, 400);
        });
      }, 300);
    },

    update(changes) {
      const pads = this.pads.map(p => p.file === this.selected ? {...p, ...changes} : p);
      this.save(pads);
    },

    move(step) {
      const pads = [...this.pads];
      const i = pads.findIndex(p => p.file === this.selected);
      const j = i + step;
      if (i < 0 || j < 0 || j >= pads.length) return;
      [pads[i], pads[j]] = [pads[j], pads[i]];
      this.save(pads);
    },

    onPadDragStart(e, pad) {
      this.dragFile = pad.file;
      e.dataTransfer.effectAllowed = "move";
    },

    onPadDrop(target) {
      this.dragOver = null;
      if (!this.dragFile || this.dragFile === target.file) return;
      const pads = [...this.pads];
      const from = pads.findIndex(p => p.file === this.dragFile);
      const [moved] = pads.splice(from, 1);
      pads.splice(pads.findIndex(p => p.file === target.file), 0, moved);
      this.dragFile = null;
      this.save(pads);
    },

    remove() {
      if (!this.confirmDelete) {
        this.confirmDelete = true;
        return;
      }
      const file = this.selected;
      this.confirmDelete = false;
      this.selected = null;
      this.send({"SoundboardDelete": file});
    },

    // ---- adding sounds
    onPick(e) {
      this.upload([...e.target.files]);
      e.target.value = "";
    },

    onDragEnter(e) {
      if (!e.dataTransfer?.types?.includes("Files")) return;
      this.dropDepth++;
      this.dropping = true;
    },

    onDragLeave() {
      this.dropDepth = Math.max(0, this.dropDepth - 1);
      if (this.dropDepth === 0) this.dropping = false;
    },

    onDrop(e) {
      this.dropDepth = 0;
      this.dropping = false;
      const files = [...(e.dataTransfer?.files || [])];
      if (files.length) this.upload(files);
    },

    async upload(files) {
      const accepted = files.filter(f => AUDIO.test(f.name));
      const skipped = files.length - accepted.length;
      let added = 0;
      let failed = "";
      this.uploadError = false;
      this.uploadMessage = this.$t('message.system.soundboard.uploading', {count: accepted.length});

      for (const file of accepted) {
        const form = new FormData();
        form.append("file", file, file.name);
        try {
          const response = await fetch(`${getBaseHTTPAddress()}soundboard-upload`, {method: "POST", body: form});
          if (!response.ok) throw new Error(await response.text());
          added++;
        } catch (error) {
          failed = String(error.message || error);
        }
      }

      this.uploadError = Boolean(failed) || skipped > 0;
      this.uploadMessage = failed
        ? this.$t('message.system.soundboard.uploadFailed', {error: failed})
        : this.$t('message.system.soundboard.uploaded', {count: added})
          + (skipped ? ' ' + this.$t('message.system.soundboard.skipped', {count: skipped}) : '');
      setTimeout(() => { this.uploadMessage = ""; }, 5000);
    },
  },
};
</script>

<style scoped>
.soundboard {
  position: relative;
  padding: 4px 2px 2px;
}

.toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 14px;
  flex-wrap: wrap;
}

.search {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  flex: 1 1 200px;
  height: 34px;
  padding: 0 12px;
  border: 1px solid var(--ag-divider);
  border-radius: 999px;
  background: var(--ag-bg);
  color: var(--ag-text-dim);
}

.search:focus-within {
  border-color: var(--ag-accent);
}

.search input {
  flex: 1;
  min-width: 0;
  border: none;
  background: transparent;
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  outline: none;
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
  animation: pulse 1s ease-in-out infinite;
}

.actions {
  display: flex;
  gap: 6px;
  margin-left: auto;
}

.tool {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 32px;
  padding: 0 12px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  background: var(--ag-bg);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
  cursor: pointer;
  transition: all var(--ag-speed) ease;
}

.tool:hover:not(:disabled) {
  border-color: var(--ag-text-dim);
}

.tool:disabled {
  opacity: 0.45;
  cursor: default;
}

.tool.on {
  border-color: var(--ag-accent);
  background: var(--ag-accent);
  color: #fff;
}

.tool.danger:hover,
.tool.danger.confirm {
  border-color: #e5484d;
  color: #ff8589;
}

.tool.danger.confirm {
  background: rgba(229, 72, 77, 0.15);
}

.notice {
  margin: -4px 0 12px;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
}

.notice.error {
  color: #ff8589;
}

.empty,
.hint {
  color: var(--ag-text-dim);
  text-align: center;
  padding: 18px 12px 6px;
  font-size: var(--ag-fs-md);
}

/* ---- pads */
.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(124px, 1fr));
  gap: 10px;
  max-height: 46vh;
  overflow-y: auto;
  padding: 2px;
}

.pad {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  height: 96px;
  padding: 10px 8px;
  border: 1px solid color-mix(in srgb, var(--pc) 35%, var(--ag-divider));
  border-radius: 12px;
  background: linear-gradient(160deg, color-mix(in srgb, var(--pc) 22%, var(--ag-surface)) 0%, var(--ag-surface-2) 100%);
  color: var(--ag-text);
  font-family: var(--ag-font);
  cursor: pointer;
  overflow: hidden;
  transition: transform 120ms ease, border-color var(--ag-speed) ease, box-shadow var(--ag-speed) ease;
}

.pad::before {
  content: "";
  position: absolute;
  left: 0;
  right: 0;
  top: 0;
  height: 3px;
  background: var(--pc);
  opacity: 0.8;
}

.pad:hover {
  border-color: var(--pc);
  transform: translateY(-1px);
}

.pad:active {
  transform: scale(0.97);
}

.pad.playing {
  border-color: var(--pc);
  box-shadow: 0 0 0 1px var(--pc), 0 0 22px color-mix(in srgb, var(--pc) 45%, transparent);
}

.pad.hidden {
  opacity: 0.45;
}

.pad.selected {
  border-color: var(--ag-text);
  box-shadow: 0 0 0 2px var(--ag-text);
}

.pad.dragover {
  transform: scale(1.04);
  border-style: dashed;
}

.pad-icon {
  font-size: 26px;
  line-height: 1;
}

.pad-name {
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--ag-fs-sm);
  font-weight: 700;
}

.pad-volume,
.pad-hidden {
  position: absolute;
  top: 8px;
  right: 8px;
  color: var(--ag-text-dim);
  font-size: 10.5px;
  font-weight: 700;
}

.pad-hidden {
  left: 8px;
  right: auto;
}

.pad-wave {
  position: absolute;
  bottom: 7px;
  display: flex;
  gap: 2px;
  height: 10px;
  align-items: flex-end;
}

.pad-wave i {
  width: 3px;
  height: 100%;
  border-radius: 2px;
  background: var(--pc);
  animation: wave 0.7s ease-in-out infinite;
}

.pad-wave i:nth-child(2) { animation-delay: 0.15s; }
.pad-wave i:nth-child(3) { animation-delay: 0.3s; }

.pad.add {
  border: 1px dashed var(--ag-divider);
  background: transparent;
  color: var(--ag-text-dim);
}

.pad.add::before {
  display: none;
}

.pad.add:hover {
  border-color: var(--ag-accent);
  color: var(--ag-text);
}

/* ---- editor */
.editor {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-top: 14px;
  padding: 14px;
  border: 1px solid var(--ag-divider);
  border-radius: 12px;
  background: var(--ag-bg);
}

.editor-row {
  display: flex;
  align-items: flex-end;
  gap: 12px;
}

.editor-row.foot {
  align-items: center;
  justify-content: space-between;
}

.grow {
  flex: 1;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  color: var(--ag-text-dim);
  font-size: var(--ag-fs-sm);
  font-weight: 600;
}

.field input {
  height: 32px;
  padding: 0 10px;
  border: 1px solid var(--ag-divider);
  border-radius: var(--ag-radius-sm);
  background: var(--ag-surface);
  color: var(--ag-text);
  font-family: var(--ag-font);
  font-size: var(--ag-fs-md);
  outline: none;
}

.field input:focus {
  border-color: var(--ag-accent);
}

.icon-field input {
  width: 64px;
  text-align: center;
  font-size: 18px;
}

.emoji-row {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.emoji {
  width: 32px;
  height: 32px;
  border: 1px solid transparent;
  border-radius: var(--ag-radius-sm);
  background: transparent;
  font-size: 18px;
  cursor: pointer;
}

.emoji:hover {
  border-color: var(--ag-divider);
  background: var(--ag-surface);
}

.swatches {
  display: flex;
  gap: 8px;
}

.swatch {
  width: 24px;
  height: 24px;
  border: 2px solid transparent;
  border-radius: 50%;
  cursor: pointer;
}

.swatch.on {
  border-color: var(--ag-text);
  box-shadow: 0 0 0 2px var(--ag-bg) inset;
}

.move {
  display: flex;
  gap: 6px;
}

.hide {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  color: var(--ag-text);
  font-size: var(--ag-fs-sm);
}

/* ---- drop overlay */
.drop {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  border: 2px dashed var(--ag-accent);
  border-radius: 12px;
  background: color-mix(in srgb, var(--ag-bg) 85%, transparent);
  color: var(--ag-text);
  font-size: var(--ag-fs-lg);
  font-weight: 700;
  pointer-events: none;
}

@keyframes pulse {
  50% { opacity: 0.4; }
}

@keyframes wave {
  0%, 100% { transform: scaleY(0.35); }
  50% { transform: scaleY(1); }
}
</style>
