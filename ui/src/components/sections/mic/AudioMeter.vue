<script>
import {websocket} from "@/util/sockets";
import {store} from "@/store";

const MIN_DB = -60;
const WINDOW_MS = 4000;
const SCALE_W = 34;

// Live microphone level graph: dB scale, target zones, a filled waveform in the
// accent colour, the current level and peak, and (optionally) the gate threshold.
export default {
  name: "AudioMeter",

  props: {
    active: {type: Boolean, required: true},
    fade_below: {type: Number, required: false},
    show_estimated: {type: Boolean, required: false, default: false},
    width: {type: Number, default: 420},
    height: {type: Number, default: 215},
  },

  data() {
    return {
      polling: false,
      points: [],          // {t, db}
      level: null,         // latest dB
      peak: null,          // {db, t}
      poll_rate: 60,
      frame: null,
      ctx: null,
      dpr: 1,
    };
  },

  methods: {
    start() {
      if (this.polling) return;
      this.polling = true;
      this.poll();
    },

    stop() {
      this.polling = false;
      this.points = [];
      this.level = null;
      this.peak = null;
    },

    poll() {
      if (!this.polling) return;
      websocket.get_mic_level(store.getActiveSerial()).then(data => {
        let db = data?.MicLevel;
        if (typeof db !== "number" || Number.isNaN(db)) db = MIN_DB;
        db = Math.max(MIN_DB, Math.min(0, db));

        const now = performance.now();
        this.points.push({t: now, db});
        while (this.points.length && now - this.points[0].t > WINDOW_MS + 500) this.points.shift();

        this.level = db;
        if (!this.peak || db >= this.peak.db || now - this.peak.t > 1500) this.peak = {db, t: now};
      }).catch(() => {}).finally(() => {
        if (this.polling) setTimeout(this.poll, this.poll_rate);
      });
    },

    colours() {
      const css = getComputedStyle(document.documentElement);
      const get = (name, fallback) => css.getPropertyValue(name).trim() || fallback;
      return {
        accent: get("--ag-accent", "#c12350"),
        text: get("--ag-text", "#e6e6e6"),
        dim: get("--ag-text-dim", "#8a8f98"),
        divider: get("--ag-divider", "#2a2d34"),
        font: get("--ag-font", "Inter, sans-serif"),
      };
    },

    y(db, h) {
      return (db / MIN_DB) * h;
    },

    draw() {
      const ctx = this.ctx;
      const W = this.width;
      const H = this.height;
      const c = this.colours();
      const plotX = SCALE_W;
      const plotW = W - SCALE_W;

      ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
      ctx.clearRect(0, 0, W, H);

      // Target zones
      const band = (from, to, colour) => {
        ctx.fillStyle = colour;
        ctx.fillRect(plotX, this.y(from, H), plotW, this.y(to, H) - this.y(from, H));
      };
      band(0, -10, "rgba(239, 68, 68, 0.13)");
      band(-10, -20, "rgba(34, 197, 94, 0.11)");

      // Grid + scale
      ctx.font = `600 10px ${c.font}`;
      ctx.textBaseline = "middle";
      ctx.textAlign = "right";
      for (let db = 0; db >= MIN_DB; db -= 10) {
        const y = Math.round(this.y(db, H)) + 0.5;
        ctx.strokeStyle = c.divider;
        ctx.lineWidth = 1;
        ctx.setLineDash(db === 0 ? [] : [2, 4]);
        ctx.beginPath();
        ctx.moveTo(plotX, y);
        ctx.lineTo(W, y);
        ctx.stroke();
        ctx.setLineDash([]);
        ctx.fillStyle = c.dim;
        ctx.fillText(`${db}`, SCALE_W - 8, Math.min(Math.max(y, 7), H - 7));
      }

      // Zone labels
      ctx.textAlign = "left";
      ctx.font = `700 10px ${c.font}`;
      ctx.fillStyle = "rgba(248, 113, 113, 0.85)";
      ctx.fillText(this.$t('message.microphone.waveform.loud').toUpperCase(), plotX + 8, this.y(-5, H));
      ctx.fillStyle = "rgba(74, 222, 128, 0.85)";
      ctx.fillText(this.$t('message.microphone.waveform.good').toUpperCase(), plotX + 8, this.y(-15, H));

      // Waveform
      const now = performance.now();
      const pts = this.points.map(p => ({
        x: plotX + plotW - ((now - p.t) / WINDOW_MS) * plotW,
        y: this.y(p.db, H),
      })).filter(p => p.x > plotX - 40);

      if (pts.length > 1) {
        const path = new Path2D();
        path.moveTo(pts[0].x, pts[0].y);
        for (let i = 1; i < pts.length; i++) {
          const prev = pts[i - 1];
          const cur = pts[i];
          const mx = (prev.x + cur.x) / 2;
          path.bezierCurveTo(mx, prev.y, mx, cur.y, cur.x, cur.y);
        }

        ctx.save();
        ctx.beginPath();
        ctx.rect(plotX, 0, plotW, H);
        ctx.clip();

        // Filled area
        const area = new Path2D(path);
        area.lineTo(pts[pts.length - 1].x, H);
        area.lineTo(pts[0].x, H);
        area.closePath();
        const grad = ctx.createLinearGradient(0, 0, 0, H);
        grad.addColorStop(0, this.withAlpha(c.accent, 0.55));
        grad.addColorStop(1, this.withAlpha(c.accent, 0.04));
        ctx.fillStyle = grad;
        ctx.fill(area);

        // Line
        ctx.strokeStyle = c.accent;
        ctx.lineWidth = 2;
        ctx.lineJoin = "round";
        ctx.shadowColor = c.accent;
        ctx.shadowBlur = 8;
        ctx.stroke(path);
        ctx.shadowBlur = 0;

        // Head dot
        const head = pts[pts.length - 1];
        ctx.fillStyle = c.text;
        ctx.beginPath();
        ctx.arc(Math.min(head.x, W - 3), head.y, 3, 0, Math.PI * 2);
        ctx.fill();
        ctx.restore();
      }

      // Gate threshold: dim what gets cut, mark the line
      if (this.fade_below !== undefined) {
        const gy = this.y(this.fade_below, H);
        ctx.fillStyle = "rgba(8, 9, 12, 0.6)";
        ctx.fillRect(plotX, gy, plotW, H - gy);

        ctx.strokeStyle = c.text;
        ctx.lineWidth = 1.5;
        ctx.setLineDash([6, 4]);
        ctx.beginPath();
        ctx.moveTo(plotX, gy);
        ctx.lineTo(W, gy);
        ctx.stroke();
        ctx.setLineDash([]);

        const label = `GATE ${Math.round(this.fade_below)} dB`;
        ctx.font = `700 10px ${c.font}`;
        const tw = ctx.measureText(label).width + 12;
        const ly = Math.min(Math.max(gy, 10), H - 10);
        const lx = W - tw - 10;
        ctx.fillStyle = c.text;
        this.roundRect(ctx, lx, ly - 9, tw, 18, 9);
        ctx.fill();
        ctx.fillStyle = "#111";
        ctx.textAlign = "left";
        ctx.fillText(label, lx + 6, ly + 0.5);
      }

      // Peak marker on the right edge
      if (this.peak) {
        const py = this.y(this.peak.db, H);
        ctx.fillStyle = c.text;
        ctx.fillRect(W - 4, py - 1, 4, 2);
      }

      this.frame = requestAnimationFrame(this.draw);
    },

    withAlpha(colour, alpha) {
      // Accepts hex or hsl()/rgb() from the theme
      if (colour.startsWith("#")) {
        const n = parseInt(colour.slice(1, 7), 16);
        return `rgba(${n >> 16 & 255}, ${n >> 8 & 255}, ${n & 255}, ${alpha})`;
      }
      if (colour.startsWith("hsl(")) return colour.replace("hsl(", "hsla(").replace(")", `, ${alpha})`);
      if (colour.startsWith("rgb(")) return colour.replace("rgb(", "rgba(").replace(")", `, ${alpha})`);
      return colour;
    },

    roundRect(ctx, x, y, w, h, r) {
      ctx.beginPath();
      ctx.moveTo(x + r, y);
      ctx.arcTo(x + w, y, x + w, y + h, r);
      ctx.arcTo(x + w, y + h, x, y + h, r);
      ctx.arcTo(x, y + h, x, y, r);
      ctx.arcTo(x, y, x + w, y, r);
      ctx.closePath();
    },
  },

  computed: {
    levelText() {
      return this.level === null ? "—" : `${Math.round(this.level)} dB`;
    },
    levelState() {
      if (this.level === null) return "";
      if (this.level > -10) return "loud";
      if (this.level > -20) return "good";
      return "";
    },
  },

  mounted() {
    const canvas = this.$refs.canvas;
    this.dpr = window.devicePixelRatio || 1;
    canvas.width = this.width * this.dpr;
    canvas.height = this.height * this.dpr;
    this.ctx = canvas.getContext("2d");
    this.draw();
    if (this.active) this.start();
  },

  unmounted() {
    this.stop();
    cancelAnimationFrame(this.frame);
  },

  watch: {
    active(value) {
      if (value) this.start(); else this.stop();
    },
  },
};
</script>

<template>
  <div class="meter" :style="{ width: `${width}px` }" aria-hidden="true">
    <canvas ref="canvas" :style="{ width: `${width}px`, height: `${height}px` }"></canvas>
    <div class="readout" :class="levelState">{{ levelText }}</div>
    <div v-if="show_estimated" class="note">{{ $t('message.microphone.waveform.gate_estimated') }}</div>
  </div>
</template>

<style scoped>
.meter {
  position: relative;
  padding: 10px 10px 10px 0;
  border: 1px solid var(--ag-divider);
  border-radius: 10px;
  background: radial-gradient(120% 90% at 100% 0%, color-mix(in srgb, var(--ag-accent) 7%, transparent), transparent 60%),
              var(--ag-bg);
  box-sizing: content-box;
  overflow: hidden;
}

canvas {
  display: block;
}

.readout {
  position: absolute;
  top: 10px;
  left: 50%;
  transform: translateX(-50%);
  padding: 2px 10px;
  border-radius: 999px;
  background: rgba(0, 0, 0, 0.45);
  border: 1px solid var(--ag-divider);
  color: var(--ag-text);
  font-size: 12px;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  transition: color var(--ag-speed) ease, border-color var(--ag-speed) ease;
}

.readout.good {
  color: #4ade80;
  border-color: rgba(74, 222, 128, 0.4);
}

.readout.loud {
  color: #f87171;
  border-color: rgba(248, 113, 113, 0.5);
}

.note {
  position: absolute;
  bottom: 8px;
  right: 12px;
  color: var(--ag-text-dim);
  font-size: 10.5px;
  opacity: 0.8;
}
</style>
